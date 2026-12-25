use crate::state::{GameSim, UiState};
use crate::updater::xdg_app_data_dir;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim_core::{ActorKind, FreewillIntent, NpcProfile, SimCommand, Simulation, UnitFaction};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NpcMindConfig {
    pub enabled: bool,
    pub endpoint_url: String,
    pub model: String,
    pub api_key: String,
    /// Minimum seconds between questions the game asks by itself, so the model is nearly idle.
    pub interval_secs: f32,
    /// Ask only when the player clicks a villager or presses the button on their card.
    pub on_demand_only: bool,
    /// Per-NPC minimum sim-seconds before re-querying if their complaints/needs have not changed.
    pub per_npc_cooldown_secs: f32,
}

impl Default for NpcMindConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint_url: "http://127.0.0.1:11434/v1/chat/completions".to_string(),
            model: "gemma3:1b".to_string(),
            api_key: String::new(),
            interval_secs: 24.0,
            on_demand_only: false,
            per_npc_cooldown_secs: 90.0,
        }
    }
}

impl NpcMindConfig {
    fn path() -> PathBuf {
        xdg_app_data_dir().join("villager_minds.json")
    }

    pub fn load() -> Self {
        fs::read_to_string(Self::path()).map(|s| Self::read(&s)).unwrap_or_default()
    }

    /// Anything missing or out of range falls back to what the game starts with.
    fn read(text: &str) -> Self {
        let mut c: Self = serde_json::from_str(text).unwrap_or_default();
        c.interval_secs = c.interval_secs.clamp(5.0, 120.0);
        c.per_npc_cooldown_secs = c.per_npc_cooldown_secs.clamp(30.0, 300.0);
        c
    }

    /// The file can hold a key, so only its owner may read it.
    pub fn save(&self) {
        let path = Self::path();
        if let Some(folder) = path.parent() {
            let _ = fs::create_dir_all(folder);
        }
        let Ok(json) = serde_json::to_string_pretty(self) else {
            return;
        };
        let mut file = fs::OpenOptions::new();
        file.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            file.mode(0o600);
            // `mode` counts only for a new file.
            if path.exists() {
                let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
            }
        }
        if let Err(err) = file.open(&path).and_then(|mut f| f.write_all(json.as_bytes())) {
            warn!("The Villager minds settings could not be kept: {err}");
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct QueryRecord {
    last_sim_time: f32,
    last_state_revision: u64,
}

#[derive(Clone)]
struct MindJob {
    is_unit: bool,
    entity_id: u32,
    state_revision: u64,
    endpoint_url: String,
    model: String,
    api_key: String,
    prompt_text: String,
}

#[derive(Debug, Clone)]
struct MindReply {
    is_unit: bool,
    entity_id: u32,
    state_revision: u64,
    latency_ms: u32,
    result: Result<(FreewillIntent, String, String), String>,
}

#[derive(Resource)]
pub struct NpcMindManager {
    pub config: NpcMindConfig,
    /// The settings as they stand in the file.
    pub kept: NpcMindConfig,
    pub timer: f32,
    pub in_flight: bool,
    pub last_error: Option<String>,
    pub total_queries: u32,
    pub last_latency_ms: Option<u32>,
    last_selected_target: Option<(bool, u32)>,
    history: HashMap<(bool, u32), QueryRecord>,
    job_tx: Sender<MindJob>,
    reply_rx: Arc<Mutex<Receiver<MindReply>>>,
}

impl Default for NpcMindManager {
    fn default() -> Self {
        let (job_tx, job_rx) = mpsc::channel::<MindJob>();
        let (reply_tx, reply_rx) = mpsc::channel::<MindReply>();

        std::thread::spawn(move || {
            let agent = ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(12))
                .build();
            while let Ok(job) = job_rx.recv() {
                let started = Instant::now();
                let res = query_mini_llm(&agent, &job);
                let latency_ms = started.elapsed().as_millis().min(u32::MAX as u128) as u32;
                let _ = reply_tx.send(MindReply {
                    is_unit: job.is_unit,
                    entity_id: job.entity_id,
                    state_revision: job.state_revision,
                    latency_ms,
                    result: res,
                });
            }
        });

        Self {
            config: NpcMindConfig::default(),
            kept: NpcMindConfig::default(),
            timer: 3.0,
            in_flight: false,
            last_error: None,
            total_queries: 0,
            last_latency_ms: None,
            last_selected_target: None,
            history: HashMap::new(),
            job_tx,
            reply_rx: Arc::new(Mutex::new(reply_rx)),
        }
    }
}

impl NpcMindManager {
    /// With the settings the player left last time.
    pub fn from_file() -> Self {
        let config = NpcMindConfig::load();
        Self { kept: config.clone(), config, ..Default::default() }
    }

    pub fn request_npc_thought(&mut self, sim: &Simulation, is_unit: bool, entity_id: u32) -> bool {
        if self.in_flight {
            return false;
        }
        let Some((_, state_revision, prompt_text)) =
            build_npc_prompt_text(sim, is_unit, entity_id)
        else {
            return false;
        };
        self.in_flight = true;
        self.last_error = None;
        self.history.insert(
            (is_unit, entity_id),
            QueryRecord {
                last_sim_time: sim.sim_time,
                last_state_revision: state_revision,
            },
        );
        let _ = self.job_tx.send(MindJob {
            is_unit,
            entity_id,
            state_revision,
            endpoint_url: self.config.endpoint_url.clone(),
            model: self.config.model.clone(),
            api_key: self.config.api_key.clone(),
            prompt_text,
        });
        true
    }

    fn should_skip_for_cooldown(
        &self,
        key: (bool, u32),
        sim_time: f32,
        state_revision: u64,
        has_urgency: bool,
        min_changed_cooldown: f32,
    ) -> bool {
        let Some(rec) = self.history.get(&key) else {
            return false;
        };
        let elapsed = (sim_time - rec.last_sim_time).max(0.0);
        if rec.last_state_revision != state_revision {
            // State changed (e.g. new complaint or loneliness spike), allow refresh after short guard
            elapsed < min_changed_cooldown
        } else {
            // Unchanged state: enforce full per-NPC cooldown (even longer for content NPCs)
            let wait = if has_urgency {
                self.config.per_npc_cooldown_secs.max(30.0)
            } else {
                (self.config.per_npc_cooldown_secs * 2.0).max(180.0)
            };
            elapsed < wait
        }
    }
}

pub fn tick_npc_minds(
    time: Res<Time>,
    mut game: ResMut<GameSim>,
    mut mind: ResMut<NpcMindManager>,
    ui: Res<UiState>,
) {
    // 1. Drain completed async Mini-LLM replies
    let mut replies = Vec::new();
    if let Ok(rx) = mind.reply_rx.lock() {
        while let Ok(rep) = rx.try_recv() {
            replies.push(rep);
        }
    }
    for rep in replies {
        mind.in_flight = false;
        mind.last_latency_ms = Some(rep.latency_ms);
        match rep.result {
            Ok((intent, mood, thought)) => {
                mind.total_queries = mind.total_queries.saturating_add(1);
                mind.last_error = None;
                mind.history.insert(
                    (rep.is_unit, rep.entity_id),
                    QueryRecord {
                        last_sim_time: game.sim.sim_time,
                        last_state_revision: rep.state_revision,
                    },
                );
                let _ = game.sim.issue_command(SimCommand::ApplyNpcFreewill {
                    is_unit: rep.is_unit,
                    entity_id: rep.entity_id,
                    intent,
                    mood,
                    thought,
                });
            }
            Err(err) => {
                mind.last_error = Some(err);
            }
        }
    }

    if !mind.config.enabled || mind.in_flight || game.sim.paused {
        return;
    }

    // 2. On-demand inspect trigger: clicking a newly selected NPC asks Ollama once (with cooldown guard)
    let current_selected = current_selected_npc(&game.sim, &ui);
    if current_selected != mind.last_selected_target {
        mind.last_selected_target = current_selected;
        if let Some((is_unit, id)) = current_selected {
            if let Some(prof) = find_npc_profile(&game.sim, is_unit, id) {
                let has_urgency = !prof.complaints.is_empty() || prof.is_lonely();
                if !mind.should_skip_for_cooldown(
                    (is_unit, id),
                    game.sim.sim_time,
                    prof.state_revision,
                    has_urgency,
                    15.0,
                ) {
                    if mind.request_npc_thought(&game.sim, is_unit, id) {
                        mind.timer = mind.config.interval_secs.max(5.0);
                        return;
                    }
                }
            }
        }
    }

    // 3. Respect "On-demand only" mode (zero background calls to Ollama)
    if mind.config.on_demand_only {
        return;
    }

    mind.timer -= time.delta_secs();
    if mind.timer > 0.0 {
        return;
    }
    mind.timer = mind.config.interval_secs.max(5.0);

    // 4. Spotlight priority pick: query the single highest-urgency NPC whose state changed or cooled down.
    //    If nobody needs attention, skip the call completely so Ollama stays idle.
    let mut best: Option<(f32, bool, u32)> = None;
    let sim_t = game.sim.sim_time;

    for a in &game.sim.actors {
        if a.kind == ActorKind::MarketCart {
            continue;
        }
        let Some(prof) = &a.profile else {
            continue;
        };
        let has_urgency = !prof.complaints.is_empty() || prof.is_lonely();
        if mind.should_skip_for_cooldown((false, a.id), sim_t, prof.state_revision, has_urgency, 20.0) {
            continue;
        }
        let mut score = prof.urgency_score();
        if current_selected == Some((false, a.id)) {
            score += 2.5;
        }
        if best.map_or(true, |(best_s, _, _)| score > best_s) {
            best = Some((score, false, a.id));
        }
    }

    for u in &game.sim.units {
        if u.is_ship || u.faction != UnitFaction::Player {
            continue;
        }
        let Some(prof) = &u.profile else {
            continue;
        };
        let has_urgency = !prof.complaints.is_empty() || prof.is_lonely();
        if mind.should_skip_for_cooldown((true, u.id), sim_t, prof.state_revision, has_urgency, 20.0) {
            continue;
        }
        let mut score = prof.urgency_score();
        if current_selected == Some((true, u.id)) {
            score += 2.5;
        }
        if best.map_or(true, |(best_s, _, _)| score > best_s) {
            best = Some((score, true, u.id));
        }
    }

    if let Some((_, is_unit, id)) = best {
        mind.request_npc_thought(&game.sim, is_unit, id);
    }
}

fn current_selected_npc(sim: &Simulation, ui: &UiState) -> Option<(bool, u32)> {
    if let Some(aid) = ui.selected_actor_id {
        return Some((false, aid));
    }
    if ui.selected_unit_ids.len() == 1 {
        let uid = *ui.selected_unit_ids.iter().next()?;
        let valid = sim
            .units
            .iter()
            .any(|u| u.id == uid && !u.is_ship && u.faction == UnitFaction::Player && u.profile.is_some());
        if valid {
            return Some((true, uid));
        }
    }
    None
}

fn find_npc_profile(sim: &Simulation, is_unit: bool, entity_id: u32) -> Option<&NpcProfile> {
    if is_unit {
        sim.units
            .iter()
            .find(|u| u.id == entity_id)
            .and_then(|u| u.profile.as_ref())
    } else {
        sim.actors
            .iter()
            .find(|a| a.id == entity_id)
            .and_then(|a| a.profile.as_ref())
    }
}

/// Builds a compact, positive-facts-only prompt tailored for tiny 0.5B–1B LLMs
/// (never mentions negative nouns like "raiders: no" or "loneliness: low", which tiny models latch onto).
pub fn build_npc_prompt_text(
    sim: &Simulation,
    is_unit: bool,
    entity_id: u32,
) -> Option<(String, u64, String)> {
    let profile = find_npc_profile(sim, is_unit, entity_id)?;
    let has_tavern = sim.buildings.iter().any(|b| b.def_id == "tavern");
    let has_chapel = sim.buildings.iter().any(|b| b.def_id == "chapel");

    let mut feelings: Vec<&str> = Vec::new();
    if profile.is_very_lonely() {
        feelings.push("very lonely");
    } else if profile.is_lonely() {
        feelings.push("lonely");
    }
    if profile.energy < 0.35 {
        feelings.push("exhausted");
    } else if profile.energy < 0.55 {
        feelings.push("tired");
    } else if profile.energy >= 0.78 && profile.complaints.is_empty() {
        feelings.push("energetic");
    }
    if !profile.complaints.is_empty() && !profile.is_lonely() {
        feelings.push("concerned");
    }
    if feelings.is_empty() {
        feelings.push("content");
    }

    let situation = if !profile.complaints.is_empty() {
        profile.complaints.join("; ")
    } else {
        let mut positives: Vec<&str> = vec!["town is well supplied"];
        if has_tavern {
            positives.push("Tavern is open");
        }
        if has_chapel {
            positives.push("Chapel is open");
        }
        if profile.nearby_people >= 1 {
            positives.push("friendly neighbors are nearby");
        }
        positives.join(", ")
    };

    let traits = profile.traits.join(", ");
    let prompt = format!(
        "Villager: {}, {} ({}). Feeling: {}. Situation: {}.",
        profile.name,
        profile.role_title,
        traits,
        feelings.join(", "),
        situation
    );
    Some((profile.name.clone(), profile.state_revision, prompt))
}

#[derive(Deserialize)]
struct ChatCompletionResp {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMsg,
}

#[derive(Deserialize)]
struct ChatMsg {
    content: String,
}

#[derive(Deserialize)]
struct LlmFreewillJson {
    #[serde(default)]
    intent: String,
    #[serde(default)]
    mood: String,
    #[serde(default)]
    thought: String,
}

fn npc_response_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "json_schema",
        "json_schema": {
            "name": "npc_freewill",
            "strict": true,
            "schema": {
                "type": "object",
                "properties": {
                    "intent": {
                        "type": "string",
                        "enum": [
                            "duty_first",
                            "browse_market",
                            "visit_tavern",
                            "visit_chapel",
                            "stroll_coast",
                            "socialize"
                        ]
                    },
                    "mood": {
                        "type": "string",
                        "enum": [
                            "content",
                            "cheerful",
                            "lonely",
                            "grumbling",
                            "worried",
                            "tired",
                            "peaceful",
                            "alert"
                        ]
                    },
                    "thought": { "type": "string" }
                },
                "required": ["intent", "mood", "thought"],
                "additionalProperties": false
            }
        }
    })
}

fn query_mini_llm(
    agent: &ureq::Agent,
    job: &MindJob,
) -> Result<(FreewillIntent, String, String), String> {
    let sys = "Write one plain English first-person sentence (no emojis, no quotes, max 14 words) \
as this late-medieval island villager reacting strictly to their Situation and Feeling. \
Match intent and mood to the Situation.";

    let body_schema = serde_json::json!({
        "model": job.model,
        "temperature": 0.4,
        "max_tokens": 56,
        "response_format": npc_response_schema(),
        "messages": [
            { "role": "system", "content": sys },
            { "role": "user", "content": job.prompt_text }
        ]
    });

    let resp = match send_chat_request(agent, job, &body_schema) {
        Ok(r) => r,
        Err(ureq::Error::Status(code, _)) if code == 400 || code == 422 => {
            // Graceful fallback for servers that only accept json_object (not strict json_schema)
            let fallback_sys = "Return JSON with 3 keys: intent (pick ONE: duty_first, browse_market, visit_tavern, visit_chapel, stroll_coast, socialize), mood (one word), thought (one plain English first-person sentence, max 14 words, no emojis). React only to the Situation.";
            let body_fallback = serde_json::json!({
                "model": job.model,
                "temperature": 0.4,
                "max_tokens": 56,
                "response_format": { "type": "json_object" },
                "messages": [
                    { "role": "system", "content": fallback_sys },
                    { "role": "user", "content": job.prompt_text }
                ]
            });
            send_chat_request(agent, job, &body_fallback)
                .map_err(|e| format!("Endpoint error: {}", e))?
        }
        Err(e) => return Err(format!("Endpoint error: {}", e)),
    };

    let parsed: ChatCompletionResp = resp
        .into_json()
        .map_err(|e| format!("Invalid LLM response JSON: {}", e))?;
    let raw = parsed
        .choices
        .first()
        .map(|c| c.message.content.as_str())
        .unwrap_or("");
    parse_freewill_json(raw)
}

fn send_chat_request(
    agent: &ureq::Agent,
    job: &MindJob,
    body: &serde_json::Value,
) -> Result<ureq::Response, ureq::Error> {
    let mut req = agent
        .post(&job.endpoint_url)
        .set("Content-Type", "application/json");
    if !job.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", job.api_key.trim()));
    }
    req.send_json(body.clone())
}

fn sanitize_thought(raw: &str) -> String {
    // Strip stray emojis, smart quotes, newlines, and excess whitespace so tiny models stay crisp
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '’' | '‘' => '\'',
            '“' | '”' | '"' => ' ',
            '\n' | '\r' | '\t' => ' ',
            _ => c,
        })
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_matches(|c: char| c == '"' || c == '\'' || c.is_whitespace());
    if trimmed.is_empty() {
        "Going about my day on the island.".to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}

fn sanitize_mood(raw: &str) -> String {
    let word: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .take_while(|c| c.is_ascii_alphabetic() || *c == '-')
        .take(20)
        .collect();
    if word.is_empty() {
        "content".to_string()
    } else {
        word
    }
}

pub fn parse_freewill_json(raw: &str) -> Result<(FreewillIntent, String, String), String> {
    let start = raw
        .find('{')
        .ok_or_else(|| "No JSON object in LLM reply".to_string())?;
    let end = raw
        .rfind('}')
        .ok_or_else(|| "Unterminated JSON object".to_string())?;
    if end < start {
        return Err("Malformed JSON slice".into());
    }
    let slice = &raw[start..=end];
    let parsed: LlmFreewillJson =
        serde_json::from_str(slice).map_err(|e| format!("JSON parse error: {}", e))?;
    let intent = FreewillIntent::from_str_loose(&parsed.intent);
    let mood = sanitize_mood(&parsed.mood);
    let thought = sanitize_thought(&parsed.thought);
    Ok((intent, mood, thought))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setup_survives_a_file_and_old_or_broken_files_are_forgiven() {
        let mine = NpcMindConfig { enabled: true, model: "my-model".into(), api_key: "k".into(), ..Default::default() };
        assert!(NpcMindConfig::read(&serde_json::to_string(&mine).unwrap()) == mine);
        let partial = NpcMindConfig::read(r#"{"model":"other","interval_secs":0.0}"#);
        assert_eq!((partial.model.as_str(), partial.interval_secs, partial.enabled), ("other", 5.0, false));
        assert!(NpcMindConfig::read("not a file at all") == NpcMindConfig::default());
    }

    #[test]
    fn test_parse_freewill_json_with_fences() {
        let raw = "```json\n{\"intent\":\"visit_tavern\",\"mood\":\"cheerful\",\"thought\":\"Time for a cold ale after chopping oak.\"}\n```";
        let (intent, mood, thought) = parse_freewill_json(raw).unwrap();
        assert_eq!(intent, FreewillIntent::VisitTavern);
        assert_eq!(mood, "cheerful");
        assert!(thought.contains("cold ale"));
    }

    #[test]
    fn test_sanitize_thought_strips_emojis_and_smart_quotes() {
        let raw = "{\"intent\":\"socialize\",\"mood\":\"Lonely!\",\"thought\":\"“It’s quiet out here!” 🪵 💔\"}";
        let (intent, mood, thought) = parse_freewill_json(raw).unwrap();
        assert_eq!(intent, FreewillIntent::Socialize);
        assert_eq!(mood, "lonely");
        assert_eq!(thought, "It's quiet out here!");
    }
}
