use crate::state::{GameSim, UiState};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim_core::{ActorKind, FreewillIntent, SimCommand, Simulation, UnitFaction};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct NpcMindConfig {
    pub enabled: bool,
    pub endpoint_url: String,
    pub model: String,
    pub api_key: String,
    pub interval_secs: f32,
}

impl Default for NpcMindConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint_url: "http://127.0.0.1:11434/v1/chat/completions".to_string(),
            model: "gemma3:4b".to_string(),
            api_key: String::new(),
            interval_secs: 6.0,
        }
    }
}

#[derive(Debug, Clone)]
struct MindJob {
    is_unit: bool,
    entity_id: u32,
    npc_name: String,
    endpoint_url: String,
    model: String,
    api_key: String,
    prompt_json: String,
}

#[derive(Debug, Clone)]
struct MindReply {
    is_unit: bool,
    entity_id: u32,
    npc_name: String,
    result: Result<(FreewillIntent, String, String), String>,
}

#[derive(Resource)]
pub struct NpcMindManager {
    pub config: NpcMindConfig,
    pub timer: f32,
    pub next_cursor: usize,
    pub in_flight: bool,
    pub last_status: String,
    pub last_error: Option<String>,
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
                let res = query_mini_llm(&agent, &job);
                let _ = reply_tx.send(MindReply {
                    is_unit: job.is_unit,
                    entity_id: job.entity_id,
                    npc_name: job.npc_name,
                    result: res,
                });
            }
        });

        Self {
            config: NpcMindConfig::default(),
            timer: 2.0,
            next_cursor: 0,
            in_flight: false,
            last_status: "Built-in deterministic Micro-Mind active (Mini-LLM off)".to_string(),
            last_error: None,
            job_tx,
            reply_rx: Arc::new(Mutex::new(reply_rx)),
        }
    }
}

impl NpcMindManager {
    pub fn request_npc_thought(&mut self, sim: &Simulation, is_unit: bool, entity_id: u32) -> bool {
        if self.in_flight {
            return false;
        }
        let Some((npc_name, prompt_json)) = build_npc_prompt_json(sim, is_unit, entity_id) else {
            return false;
        };
        self.in_flight = true;
        self.last_error = None;
        self.last_status = format!("Asking Mini-LLM for {}...", npc_name);
        let _ = self.job_tx.send(MindJob {
            is_unit,
            entity_id,
            npc_name,
            endpoint_url: self.config.endpoint_url.clone(),
            model: self.config.model.clone(),
            api_key: self.config.api_key.clone(),
            prompt_json,
        });
        true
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
        match rep.result {
            Ok((intent, mood, thought)) => {
                mind.last_error = None;
                mind.last_status = format!("{}: \"{}\" [{}]", rep.npc_name, thought, intent.label());
                let _ = game.sim.issue_command(SimCommand::ApplyNpcFreewill {
                    is_unit: rep.is_unit,
                    entity_id: rep.entity_id,
                    intent,
                    mood,
                    thought,
                });
            }
            Err(err) => {
                mind.last_error = Some(err.clone());
                mind.last_status = format!("Mini-LLM fallback for {}", rep.npc_name);
            }
        }
    }

    if !mind.config.enabled || mind.in_flight || game.sim.paused {
        return;
    }

    mind.timer -= time.delta_secs();
    if mind.timer > 0.0 {
        return;
    }
    mind.timer = mind.config.interval_secs.max(1.5);

    // Prefer currently selected NPC if any, otherwise round-robin across townsfolk & player units
    if let Some(aid) = ui.selected_actor_id {
        if mind.request_npc_thought(&game.sim, false, aid) {
            return;
        }
    }

    let mut targets: Vec<(bool, u32)> = game
        .sim
        .actors
        .iter()
        .filter(|a| a.kind != ActorKind::MarketCart && a.profile.is_some())
        .map(|a| (false, a.id))
        .collect();
    targets.extend(
        game.sim
            .units
            .iter()
            .filter(|u| !u.is_ship && u.faction == UnitFaction::Player && u.profile.is_some())
            .map(|u| (true, u.id)),
    );
    if targets.is_empty() {
        return;
    }
    let idx = mind.next_cursor % targets.len();
    mind.next_cursor = idx + 1;
    let (is_unit, id) = targets[idx];
    mind.request_npc_thought(&game.sim, is_unit, id);
}

#[derive(Serialize)]
struct TownSummaryJson<'a> {
    population: i32,
    gold: i32,
    tools: i32,
    charcoal: i32,
    wood: i32,
    has_tavern: bool,
    has_chapel: bool,
    raiders_present: bool,
    highest_tier: &'a str,
}

#[derive(Serialize)]
struct MicroPromptPayload<'a> {
    character: serde_json::Value,
    town: TownSummaryJson<'a>,
}

fn build_npc_prompt_json(sim: &Simulation, is_unit: bool, entity_id: u32) -> Option<(String, String)> {
    let profile = if is_unit {
        sim.units
            .iter()
            .find(|u| u.id == entity_id)
            .and_then(|u| u.profile.as_ref())?
    } else {
        sim.actors
            .iter()
            .find(|a| a.id == entity_id)
            .and_then(|a| a.profile.as_ref())?
    };

    let char_json = serde_json::json!({
        "id": entity_id,
        "name": profile.name,
        "role": profile.role_title,
        "traits": profile.traits,
        "mood": profile.mood,
        "energy": (profile.energy * 100.0).round() as i32,
        "current_intent": profile.intent,
        "memories": profile.memories,
    });
    let town = TownSummaryJson {
        population: sim.economy.total_population,
        gold: sim.economy.gold as i32,
        tools: *sim.stockpile.get("tools").unwrap_or(&0),
        charcoal: *sim.stockpile.get("charcoal").unwrap_or(&0),
        wood: *sim.stockpile.get("wood").unwrap_or(&0),
        has_tavern: sim.buildings.iter().any(|b| b.def_id == "tavern"),
        has_chapel: sim.buildings.iter().any(|b| b.def_id == "chapel"),
        raiders_present: sim
            .units
            .iter()
            .any(|u| u.faction == UnitFaction::Raider && u.hp > 0),
        highest_tier: &sim.economy.highest_tier_id,
    };
    let payload = serde_json::to_string(&MicroPromptPayload {
        character: char_json,
        town,
    })
    .ok()?;
    Some((profile.name.clone(), payload))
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

fn query_mini_llm(
    agent: &ureq::Agent,
    job: &MindJob,
) -> Result<(FreewillIntent, String, String), String> {
    let sys = "You control one 1503 island townsfolk NPC's partial freewill. \
Reply ONLY with compact JSON: {\"intent\":\"duty_first|browse_market|visit_tavern|visit_chapel|stroll_coast|socialize\",\"mood\":\"one-word\",\"thought\":\"short 1-sentence in-character line <=18 words\"}.";

    let body = serde_json::json!({
        "model": job.model,
        "temperature": 0.75,
        "max_tokens": 96,
        "messages": [
            { "role": "system", "content": sys },
            { "role": "user", "content": job.prompt_json }
        ]
    });

    let mut req = agent
        .post(&job.endpoint_url)
        .set("Content-Type", "application/json");
    if !job.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", job.api_key.trim()));
    }

    let resp = req
        .send_json(body)
        .map_err(|e| format!("Endpoint error: {}", e))?;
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

pub fn parse_freewill_json(raw: &str) -> Result<(FreewillIntent, String, String), String> {
    let start = raw.find('{').ok_or_else(|| "No JSON object in LLM reply".to_string())?;
    let end = raw.rfind('}').ok_or_else(|| "Unterminated JSON object".to_string())?;
    if end < start {
        return Err("Malformed JSON slice".into());
    }
    let slice = &raw[start..=end];
    let parsed: LlmFreewillJson =
        serde_json::from_str(slice).map_err(|e| format!("JSON parse error: {}", e))?;
    let intent = FreewillIntent::from_str_loose(&parsed.intent);
    let mood = if parsed.mood.trim().is_empty() {
        "content".to_string()
    } else {
        parsed.mood.trim().to_string()
    };
    let thought = if parsed.thought.trim().is_empty() {
        "Going about my day on the island.".to_string()
    } else {
        parsed.thought.trim().to_string()
    };
    Ok((intent, mood, thought))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_freewill_json_with_fences() {
        let raw = "```json\n{\"intent\":\"visit_tavern\",\"mood\":\"cheerful\",\"thought\":\"Time for a cold ale after chopping oak.\"}\n```";
        let (intent, mood, thought) = parse_freewill_json(raw).unwrap();
        assert_eq!(intent, FreewillIntent::VisitTavern);
        assert_eq!(mood, "cheerful");
        assert!(thought.contains("cold ale"));
    }
}
