//! The Chronicle: the realm's calendar, its milestone chain, and the letters that arrive with
//! choices. Everything here is driven by `milestones.toml`, `stories.toml` and the tiers'
//! `era_year` / `age_name` in each pack, so new ages bring their own story.

use crate::plugin::SimEvent;
use crate::registry::{MilestoneDef, MilestoneGoal, StoryDef, StoryTrigger};
use crate::sim::Simulation;
use crate::units::UnitFaction;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Seconds of play for one calendar year.
pub const SECONDS_PER_YEAR: f32 = 45.0;
/// The year a world is founded when no tier names one.
pub const DEFAULT_FOUNDING_YEAR: i32 = 1480;
/// Seconds between the realm's milestone checks.
const MILESTONE_CHECK_SECS: f32 = 1.0;
/// The first letter from the deck waits this long after a game begins.
const FIRST_STORY_DELAY: f32 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChronicleKind {
    Founding,
    Milestone,
    NewAge,
    Letter,
    War,
    Discovery,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleEntry {
    pub year: i32,
    /// 0 spring, 1 summer, 2 autumn, 3 winter
    pub season: u8,
    pub kind: ChronicleKind,
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Chronicle {
    /// The calendar year; 0 until the chronicle has begun (older saves start it on load).
    #[serde(default)]
    pub year: i32,
    #[serde(default)]
    pub year_progress: f32,
    #[serde(default)]
    pub entries: Vec<ChronicleEntry>,
    #[serde(default)]
    pub completed_milestones: BTreeSet<String>,
    #[serde(default)]
    pub seen_stories: BTreeSet<String>,
    /// The letter on the player's desk, awaiting a choice.
    #[serde(default)]
    pub open_letter: Option<String>,
    /// Letters waiting behind the open one.
    #[serde(default)]
    pub letter_queue: Vec<String>,
    #[serde(default)]
    pub story_timer: f32,
    #[serde(default)]
    pub milestone_timer: f32,
    /// Tiers the realm has housed at least once.
    #[serde(default)]
    pub tiers_reached: BTreeSet<String>,
    /// Temporary extra tax from a letter's choice, and how long it lasts.
    #[serde(default)]
    pub tax_bonus: f32,
    #[serde(default)]
    pub tax_bonus_left: f32,
}

impl Chronicle {
    pub fn season(&self) -> u8 {
        ((self.year_progress / SECONDS_PER_YEAR) * 4.0).floor().clamp(0.0, 3.0) as u8
    }

    pub fn season_name(season: u8) -> &'static str {
        match season {
            0 => "Spring",
            1 => "Summer",
            2 => "Autumn",
            _ => "Winter",
        }
    }

    /// The extra tax fraction in force right now.
    pub fn active_tax_bonus(&self) -> f32 {
        if self.tax_bonus_left > 0.0 { self.tax_bonus } else { 0.0 }
    }
}

/// How far a milestone has come: (current, target).
pub fn milestone_progress(sim: &Simulation, m: &MilestoneDef) -> (i64, i64) {
    match &m.goal {
        MilestoneGoal::Buildings { building, count } => {
            let n = sim
                .buildings
                .iter()
                .filter(|b| b.owner_culture_id.is_none() && &b.def_id == building)
                .count();
            (n as i64, *count as i64)
        }
        MilestoneGoal::Population { count } => {
            (sim.economy.total_population as i64, *count as i64)
        }
        MilestoneGoal::HousesAtTier { tier, count } => {
            let rank = sim.registry.tier_rank(tier);
            let n = sim
                .buildings
                .iter()
                .filter(|b| b.owner_culture_id.is_none())
                .filter_map(|b| b.house.as_ref())
                .filter(|h| sim.registry.tier_rank(&h.tier_id) >= rank)
                .count();
            (n as i64, *count as i64)
        }
        MilestoneGoal::Stock { resource, amount } => {
            (*sim.stockpile.get(resource).unwrap_or(&0) as i64, *amount as i64)
        }
        MilestoneGoal::Units { profession, count } => {
            let n = sim
                .units
                .iter()
                .filter(|u| u.faction == UnitFaction::Player && &u.profession_id == profession && u.hp > 0)
                .count();
            (n as i64, *count as i64)
        }
        MilestoneGoal::CulturesMet { count } => {
            let n = sim.cultures.iter().filter(|c| c.discovered).count();
            (n as i64, *count as i64)
        }
        MilestoneGoal::Techs { count } => (sim.economy.researched_techs.len() as i64, *count as i64),
    }
}

/// A milestone's goal can only count when the content it names is loaded.
fn milestone_applies(sim: &Simulation, m: &MilestoneDef) -> bool {
    match &m.goal {
        MilestoneGoal::Buildings { building, .. } => sim.registry.buildings.contains_key(building),
        MilestoneGoal::HousesAtTier { tier, .. } => sim.registry.tiers.contains_key(tier),
        MilestoneGoal::Stock { resource, .. } => sim.registry.resources.contains_key(resource),
        MilestoneGoal::Units { profession, .. } => sim.registry.professions.contains_key(profession),
        _ => true,
    }
}

/// Formats a goods map ("200 Gold, 10 Wood") with display names.
pub fn describe_goods(sim: &Simulation, goods: &BTreeMap<String, i32>) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(g) = goods.get("gold") {
        parts.push(format!("{} Gold", g));
    }
    for (id, amt) in goods {
        if id == "gold" {
            continue;
        }
        parts.push(format!("{} {}", amt, sim.registry.need_label(id)));
    }
    parts.join(", ")
}

impl Simulation {
    /// The milestones still open, in chain order (those for content that is not loaded are left out).
    pub fn open_milestones(&self) -> Vec<&MilestoneDef> {
        self.registry
            .milestones
            .iter()
            .filter(|m| !self.chronicle.completed_milestones.contains(&m.id))
            .filter(|m| milestone_applies(self, m))
            .collect()
    }

    /// The letter on the desk, if any.
    pub fn open_story(&self) -> Option<&StoryDef> {
        let id = self.chronicle.open_letter.as_ref()?;
        self.registry.stories.iter().find(|s| &s.id == id)
    }

    /// Whether the realm can pay for a choice of the open letter.
    pub fn can_afford_story_choice(&self, choice: usize) -> Result<(), String> {
        let story = self.open_story().ok_or("No letter is waiting")?;
        let c = story.choices.get(choice).ok_or("No such choice")?;
        for (id, amt) in &c.cost {
            if id == "gold" {
                if self.economy.gold < *amt as f32 {
                    return Err(format!("Needs {} Gold", amt));
                }
            } else if *self.stockpile.get(id).unwrap_or(&0) < *amt {
                return Err(format!("Needs {} {}", amt, self.registry.need_label(id)));
            }
        }
        Ok(())
    }

    pub(crate) fn chronicle_note(&mut self, kind: ChronicleKind, title: impl Into<String>, text: impl Into<String>) {
        let entry = ChronicleEntry {
            year: self.chronicle.year,
            season: self.chronicle.season(),
            kind,
            title: title.into(),
            text: text.into(),
        };
        self.chronicle.entries.push(entry);
    }

    /// The highest tier order among the realm's lived-in houses (0 with none).
    fn highest_housed_order(&self) -> u32 {
        self.buildings
            .iter()
            .filter(|b| b.owner_culture_id.is_none())
            .filter_map(|b| b.house.as_ref())
            .filter(|h| h.residents >= 1.0)
            .map(|h| self.registry.tier_rank(&h.tier_id))
            .max()
            .unwrap_or(0)
    }

    fn tier_era_year(&self, tier_id: &str) -> Option<i32> {
        self.registry.tiers.get(tier_id).and_then(|t| t.era_year)
    }

    /// The calendar may not run past the year the next age begins until the realm reaches it.
    fn calendar_ceiling(&self) -> Option<i32> {
        let highest = self.highest_housed_order().max(self.economy.highest_tier_order);
        self.registry
            .tier_order
            .iter()
            .filter_map(|id| self.registry.tiers.get(id))
            .filter(|t| t.order > highest)
            .find_map(|t| t.era_year)
            .map(|y| y - 1)
    }

    fn queue_letter(&mut self, id: String) {
        if self.chronicle.seen_stories.contains(&id)
            || self.chronicle.open_letter.as_deref() == Some(id.as_str())
            || self.chronicle.letter_queue.contains(&id)
        {
            return;
        }
        if self.chronicle.open_letter.is_none() {
            self.open_letter_now(id);
        } else {
            self.chronicle.letter_queue.push(id);
        }
    }

    fn open_letter_now(&mut self, id: String) {
        if let Some(story) = self.registry.stories.iter().find(|s| s.id == id) {
            let title = story.title.clone();
            self.pending_events.push(SimEvent::BannerNotice {
                text: format!("A letter has arrived: {}", title),
            });
            self.chronicle.open_letter = Some(id);
        }
    }

    fn begin_chronicle(&mut self) {
        let founding = self
            .registry
            .tier_order
            .first()
            .and_then(|id| self.tier_era_year(id))
            .unwrap_or(DEFAULT_FOUNDING_YEAR);
        // An older save joins the calendar at its current age.
        let housed_max = self.highest_housed_order();
        let current = self
            .registry
            .tier_order
            .iter()
            .filter_map(|id| self.registry.tiers.get(id))
            .filter(|t| t.order <= housed_max)
            .filter_map(|t| t.era_year)
            .max()
            .unwrap_or(founding);
        self.chronicle.year = current.max(founding);
        self.chronicle.year_progress = 0.0;
        self.chronicle.story_timer = FIRST_STORY_DELAY;
        let new_game = self.sim_time < 5.0;
        // The founding tier and every tier already housed count as reached, without letters.
        let housed_max = self.highest_housed_order();
        for (i, id) in self.registry.tier_order.clone().into_iter().enumerate() {
            if i == 0 || self.registry.tier_rank(&id) <= housed_max {
                self.chronicle.tiers_reached.insert(id);
            }
        }
        // Milestones already met when the chronicle begins are closed without a reward.
        {
            let done: Vec<String> = self
                .open_milestones()
                .into_iter()
                .filter(|m| {
                    let (have, need) = milestone_progress(self, m);
                    have >= need
                })
                .map(|m| m.id.clone())
                .collect();
            self.chronicle.completed_milestones.extend(done);
        }
        if !new_game {
            for s in self.registry.stories.iter() {
                if matches!(s.trigger, StoryTrigger::GameStart) {
                    self.chronicle.seen_stories.insert(s.id.clone());
                }
            }
        }
        let year = self.chronicle.year;
        if new_game {
            self.chronicle_note(
                ChronicleKind::Founding,
                "The Charter of the Isles",
                format!("In the spring of {} the first families came ashore and raised the Contor by the water.", year),
            );
            let opening: Vec<String> = self
                .registry
                .stories
                .iter()
                .filter(|s| matches!(s.trigger, StoryTrigger::GameStart))
                .map(|s| s.id.clone())
                .collect();
            for id in opening {
                self.queue_letter(id);
            }
        } else {
            self.chronicle_note(
                ChronicleKind::Founding,
                "The Chronicle Begins",
                format!("From the year {} the harbour clerk keeps a chronicle of the realm.", year),
            );
        }
    }

    pub(crate) fn step_chronicle(&mut self, dt: f32) {
        if self.chronicle.year == 0 {
            self.begin_chronicle();
        }

        // The calendar turns, but waits at the end of an age until the realm moves on.
        self.chronicle.year_progress += dt;
        while self.chronicle.year_progress >= SECONDS_PER_YEAR {
            let ceiling = self.calendar_ceiling();
            if ceiling.is_some_and(|c| self.chronicle.year >= c) {
                self.chronicle.year_progress = SECONDS_PER_YEAR - 0.01;
                break;
            }
            self.chronicle.year_progress -= SECONDS_PER_YEAR;
            self.chronicle.year += 1;
        }

        if self.chronicle.tax_bonus_left > 0.0 {
            self.chronicle.tax_bonus_left = (self.chronicle.tax_bonus_left - dt).max(0.0);
        }

        self.chronicle.milestone_timer -= dt;
        if self.chronicle.milestone_timer > 0.0 {
            return;
        }
        self.chronicle.milestone_timer = MILESTONE_CHECK_SECS;

        self.check_new_tiers();
        self.check_milestones();
        self.draw_story_from_deck(MILESTONE_CHECK_SECS);
    }

    fn check_new_tiers(&mut self) {
        let housed: BTreeSet<String> = self
            .buildings
            .iter()
            .filter(|b| b.owner_culture_id.is_none())
            .filter_map(|b| b.house.as_ref())
            .filter(|h| h.residents >= 1.0)
            .map(|h| h.tier_id.clone())
            .collect();
        let mut new_tiers: Vec<String> = self
            .registry
            .tier_order
            .iter()
            .filter(|id| housed.contains(*id) && !self.chronicle.tiers_reached.contains(*id))
            .cloned()
            .collect();
        new_tiers.sort_by_key(|id| self.registry.tier_rank(id));
        for id in new_tiers {
            self.chronicle.tiers_reached.insert(id.clone());
            let Some(tier) = self.registry.tiers.get(&id).cloned() else {
                continue;
            };
            if let Some(y) = tier.era_year {
                if y > self.chronicle.year {
                    self.chronicle.year = y;
                    self.chronicle.year_progress = 0.0;
                }
            }
            let title = tier
                .age_name
                .clone()
                .unwrap_or_else(|| format!("The First {}", tier.name));
            self.chronicle_note(
                ChronicleKind::NewAge,
                title.clone(),
                format!("The first {} moved into their new homes.", tier.name),
            );
            self.pending_events.push(SimEvent::BannerNotice {
                text: format!("{}: the first {} have moved in.", title, tier.name),
            });
            let letters: Vec<String> = self
                .registry
                .stories
                .iter()
                .filter(|s| matches!(&s.trigger, StoryTrigger::TierReached { tier } if *tier == id))
                .map(|s| s.id.clone())
                .collect();
            for l in letters {
                self.queue_letter(l);
            }
        }
    }

    fn check_milestones(&mut self) {
        let done: Vec<MilestoneDef> = self
            .open_milestones()
            .into_iter()
            .filter(|m| {
                let (have, need) = milestone_progress(self, m);
                have >= need
            })
            .cloned()
            .collect();
        for m in done {
            self.chronicle.completed_milestones.insert(m.id.clone());
            for (id, amt) in &m.reward {
                if id == "gold" {
                    self.economy.gold += *amt as f32;
                } else if self.registry.resources.contains_key(id) {
                    *self.stockpile.entry(id.clone()).or_insert(0) += *amt;
                }
            }
            let reward = describe_goods(self, &m.reward);
            let text = if m.chronicle.is_empty() { m.hint.clone() } else { m.chronicle.clone() };
            self.chronicle_note(ChronicleKind::Milestone, m.title.clone(), text);
            self.pending_events.push(SimEvent::BannerNotice {
                text: if reward.is_empty() {
                    format!("Milestone met: {}", m.title)
                } else {
                    format!("Milestone met: {}. The Crown sends {}.", m.title, reward)
                },
            });
        }
    }

    fn story_is_eligible(&self, s: &StoryDef) -> bool {
        let StoryTrigger::Random {
            min_tier,
            max_tier,
            requires_building,
        } = &s.trigger
        else {
            return false;
        };
        let realm = self.economy.highest_tier_order;
        if let Some(t) = min_tier {
            match self.registry.tiers.get(t) {
                Some(def) if realm >= def.order => {}
                _ => return false,
            }
        }
        if let Some(t) = max_tier {
            if let Some(def) = self.registry.tiers.get(t) {
                if realm > def.order {
                    return false;
                }
            }
        }
        if let Some(b) = requires_building {
            if !self
                .buildings
                .iter()
                .any(|x| x.owner_culture_id.is_none() && &x.def_id == b)
            {
                return false;
            }
        }
        !self.chronicle.seen_stories.contains(&s.id)
    }

    fn draw_story_from_deck(&mut self, dt: f32) {
        // A letter from a pack that is no longer loaded can never be answered; let it go.
        if let Some(id) = &self.chronicle.open_letter {
            if !self.registry.stories.iter().any(|s| &s.id == id) {
                self.chronicle.open_letter = None;
            }
        }
        if self.chronicle.open_letter.is_some() {
            return;
        }
        if let Some(next) = (!self.chronicle.letter_queue.is_empty()).then(|| self.chronicle.letter_queue.remove(0)) {
            self.open_letter_now(next);
            return;
        }
        self.chronicle.story_timer -= dt;
        if self.chronicle.story_timer > 0.0 {
            return;
        }
        let eligible: Vec<String> = self
            .registry
            .stories
            .iter()
            .filter(|s| self.story_is_eligible(s))
            .map(|s| s.id.clone())
            .collect();
        let h = self
            .seed
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add((self.sim_time as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
        self.chronicle.story_timer = 240.0 + (h % 120) as f32;
        if eligible.is_empty() {
            return;
        }
        let pick = eligible[(h >> 7) as usize % eligible.len()].clone();
        self.open_letter_now(pick);
    }

    /// Applies a choice from the open letter (called through `SimCommand::ChooseStoryOption`).
    pub(crate) fn choose_story_option(&mut self, story_id: &str, choice: usize) -> Result<(), String> {
        if self.chronicle.open_letter.as_deref() != Some(story_id) {
            return Err("That letter is not on the desk".into());
        }
        self.can_afford_story_choice(choice)?;
        let story = self.open_story().cloned().ok_or("No letter is waiting")?;
        let c = story.choices[choice].clone();
        for (id, amt) in &c.cost {
            if id == "gold" {
                self.economy.gold -= *amt as f32;
            } else {
                let e = self.stockpile.entry(id.clone()).or_insert(0);
                *e = (*e - *amt).max(0);
            }
        }
        for (id, amt) in &c.gain {
            if id == "gold" {
                self.economy.gold += *amt as f32;
            } else if self.registry.resources.contains_key(id) {
                *self.stockpile.entry(id.clone()).or_insert(0) += *amt;
            }
        }
        if c.attitude != 0 {
            for culture in self.cultures.iter_mut().filter(|x| x.discovered && !x.defeated) {
                culture.attitude = (culture.attitude + c.attitude).clamp(0, 100);
            }
        }
        if c.tax_bonus > 0.0 && c.tax_bonus_seconds > 0.0 {
            self.chronicle.tax_bonus = c.tax_bonus;
            self.chronicle.tax_bonus_left = c.tax_bonus_seconds;
        }
        let text = if c.outcome.is_empty() { c.label.clone() } else { c.outcome.clone() };
        self.chronicle_note(ChronicleKind::Letter, story.title.clone(), text);
        self.chronicle.seen_stories.insert(story.id.clone());
        self.chronicle.open_letter = None;
        if !self.chronicle.letter_queue.is_empty() {
            let next = self.chronicle.letter_queue.remove(0);
            self.open_letter_now(next);
        }
        Ok(())
    }
}
