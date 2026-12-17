//! Fever in the town: a household falls ill, and the sickness can pass along a crowded street.
//!
//! Now and then a fever breaks out in a house, likelier in the crowded homes of the early ages
//! and the factory terraces (`fever_risk` on the tier). A sick household pays no taxes until it
//! recovers; nobody dies of it. The fever can pass to houses close by. A physician in reach
//! (`physician` service) has a household well again in a few seconds and keeps the fever from
//! passing on. A bathhouse in reach (`bathhouse`) keeps most fevers from catching at all and
//! halves how long one lasts. Clean water from a well (`well`) helps a little. Drought, with its
//! low, stale water, makes fever likelier.

use serde::{Deserialize, Serialize};

use crate::chronicle::ChronicleKind;
use crate::economy::BuildingEntity;
use crate::plugin::SimEvent;
use crate::registry::StoryTrigger;
use crate::sim::Simulation;
use crate::weather::WeatherKind;

/// A new realm goes this long before its first fever.
pub const FIRST_FEVER_DELAY: f32 = 780.0;
/// An older save sees its first fever this soon after loading.
pub const OLD_SAVE_FEVER_DELAY: f32 = 150.0;
/// How long a fever lasts with nobody to tend it.
pub const FEVER_SECS: f32 = 75.0;
/// A physician in reach has a household well again within this many seconds.
pub const PHYSICIAN_FEVER_SECS: f32 = 10.0;
/// Fevers only break out once the realm has this many people.
pub const FEVER_MIN_POPULATION: i32 = 60;
/// Houses whose footprints are closer than this many tiles can pass a fever between them.
pub const CONTAGION_GAP: f32 = 2.6;
/// Chance each second that a fever passes to a neighbour with a fever risk of 1.
pub const CONTAGION_CHANCE: f32 = 0.014;
/// A household that has just recovered cannot fall ill again for this long.
pub const RECOVERED_SECS: f32 = 240.0;
/// A bathhouse in reach leaves this share of the risk.
pub const BATHHOUSE_GUARD: f32 = 0.3;
/// A well in reach leaves this share of the risk.
pub const WELL_GUARD: f32 = 0.7;

fn old_save_fever_delay() -> f32 {
    OLD_SAVE_FEVER_DELAY
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeverState {
    /// Seconds until the next fever may break out.
    #[serde(default = "old_save_fever_delay")]
    pub next_in: f32,
    /// Fevers the realm has had.
    #[serde(default)]
    pub outbreaks: u32,
    /// Builds up to a whole second for passing the fever on.
    #[serde(default)]
    pub tick: f32,
}

impl Default for FeverState {
    fn default() -> Self {
        Self {
            next_in: OLD_SAVE_FEVER_DELAY,
            outbreaks: 0,
            tick: 0.0,
        }
    }
}

impl FeverState {
    pub fn new_realm() -> Self {
        Self {
            next_in: FIRST_FEVER_DELAY,
            ..Self::default()
        }
    }
}

impl Simulation {
    /// How readily this household falls ill, after any bathhouse or well in reach: 0 for a
    /// building that is not a home.
    pub fn fever_risk(&self, b: &BuildingEntity) -> f32 {
        if b.owner_culture_id.is_some() {
            return 0.0;
        }
        let Some(h) = &b.house else {
            return 0.0;
        };
        if h.residents <= 0.0 {
            return 0.0;
        }
        let mut risk = self.registry.tiers.get(&h.tier_id).map(|t| t.fever_risk).unwrap_or(0.6);
        if self.fire_cover(b, "bathhouse") {
            risk *= BATHHOUSE_GUARD;
        }
        if self.fire_cover(b, "well") {
            risk *= WELL_GUARD;
        }
        risk
    }

    /// How many of the realm's households are sick.
    pub fn houses_with_fever(&self) -> usize {
        self.buildings.iter().filter(|b| b.fever > 0.0).count()
    }

    fn fever_hash(&self, salt: u64) -> u64 {
        let mut h = self
            .seed
            .wrapping_mul(0xD6E8_FEB8_6659_FD93)
            .wrapping_add((self.sim_time as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
            .wrapping_add(salt.wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
        h ^= h >> 31;
        h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^ (h >> 29)
    }

    /// "a Townsfolk household".
    fn fever_place_name(&self, b: &BuildingEntity) -> String {
        let tier = b
            .house
            .as_ref()
            .and_then(|h| self.registry.tiers.get(&h.tier_id))
            .map(|t| t.name.as_str())
            .unwrap_or("family");
        if tier.ends_with('s') {
            format!("a {}' household", tier)
        } else {
            format!("a {}'s household", tier)
        }
    }

    /// A household falls ill. Returns false if it cannot, is already sick or has just recovered.
    pub fn fall_ill(&mut self, building_id: u32) -> bool {
        let Some(idx) = self.buildings.iter().position(|b| b.id == building_id) else {
            return false;
        };
        let b = &self.buildings[idx];
        let recovered = b.fever_since > 0.0 && self.sim_time - b.fever_since < RECOVERED_SECS;
        if b.fever > 0.0 || recovered || self.fever_risk(b) <= 0.0 {
            return false;
        }
        self.buildings[idx].fever = FEVER_SECS;
        self.buildings[idx].fever_since = self.sim_time;
        true
    }

    /// Every sick household in the realm is well again.
    pub fn cure_all_fevers(&mut self) {
        for b in &mut self.buildings {
            b.fever = 0.0;
        }
    }

    pub(crate) fn has_service(&self, tag: &str) -> bool {
        self.buildings.iter().any(|o| {
            o.owner_culture_id.is_none()
                && self
                    .registry
                    .buildings
                    .get(&o.def_id)
                    .is_some_and(|d| d.service_tags.iter().any(|t| t == tag))
        })
    }

    /// A fever breaks out in a house, by chance weighted to the households most at risk.
    fn start_fever(&mut self) -> bool {
        let candidates: Vec<(u32, f32)> = self
            .buildings
            .iter()
            .filter(|b| b.fever <= 0.0)
            .map(|b| (b.id, self.fever_risk(b)))
            .filter(|(_, r)| *r > 0.0)
            .collect();
        let total: f32 = candidates.iter().map(|c| c.1).sum();
        if candidates.len() < 6 || total <= 0.0 {
            return false;
        }
        let h = self.fever_hash(11 + self.fever.outbreaks as u64);
        let mut pick = (h % 10_000) as f32 / 10_000.0 * total;
        let mut chosen = candidates[0].0;
        for (id, r) in &candidates {
            if pick < *r {
                chosen = *id;
                break;
            }
            pick -= r;
        }
        if !self.fall_ill(chosen) {
            return false;
        }
        self.fever.outbreaks += 1;
        let Some(b) = self.buildings.iter().find(|b| b.id == chosen).cloned() else {
            return false;
        };
        let name = self.fever_place_name(&b);
        let tended = self.fire_cover(&b, "physician");
        let (x, y) = b.center();
        self.pending_events.push(SimEvent::FeverNotice { x, y });
        let text = if tended {
            format!("Fever in {}. The physician is on the way.", name)
        } else if self.has_service("physician") {
            format!("Fever in {}, out of the physician's reach.", name)
        } else {
            format!(
                "Fever in {}. It pays no taxes until it recovers and may pass to its neighbours; a physician in reach would see to it.",
                name
            )
        };
        self.pending_events.push(SimEvent::BannerNotice { text });
        if self.fever.outbreaks == 1 {
            self.chronicle_note(
                ChronicleKind::Fever,
                "The First Fever",
                &format!("Fever came to {}. A yellow flag went up by the door.", name),
            );
        }
        self.queue_fever_letter();
        true
    }

    /// Opens a letter about the fever, if the deck holds one the realm has not read.
    fn queue_fever_letter(&mut self) {
        let eligible: Vec<String> = self
            .registry
            .stories
            .iter()
            .filter(|s| match &s.trigger {
                StoryTrigger::Fever { min_tier, max_tier } => {
                    self.tier_window_ok(min_tier.as_deref(), max_tier.as_deref())
                        && !self.chronicle.seen_stories.contains(&s.id)
                }
                _ => false,
            })
            .map(|s| s.id.clone())
            .collect();
        if eligible.is_empty() {
            return;
        }
        let h = self.fever_hash(67);
        let pick = eligible[(h >> 9) as usize % eligible.len()].clone();
        self.queue_letter(pick);
    }

    /// Fevers break out, pass along the street and are cured.
    pub fn step_fever(&mut self, dt: f32) {
        let drought = self.weather.kind == WeatherKind::Drought;

        // Sickness runs its course: faster under a bathhouse, and a physician in reach caps it.
        let mut well_again = Vec::new();
        for i in 0..self.buildings.len() {
            if self.buildings[i].fever <= 0.0 {
                continue;
            }
            let b = &self.buildings[i];
            if b.house.is_none() {
                self.buildings[i].fever = 0.0;
                continue;
            }
            let tended = self.fire_cover(b, "physician");
            let rate = if self.fire_cover(b, "bathhouse") { 2.0 } else { 1.0 };
            let b = &mut self.buildings[i];
            if tended {
                b.fever = b.fever.min(PHYSICIAN_FEVER_SECS);
            }
            b.fever -= dt * rate;
            b.fever_since = self.sim_time;
            if b.fever <= 0.0 {
                b.fever = 0.0;
                well_again.push(b.center());
            }
        }
        for (x, y) in well_again {
            self.pending_events.push(SimEvent::FloatingText {
                x,
                y,
                text: "Well again".into(),
                color: [0.74, 0.92, 0.66],
            });
        }

        // Once a second: the fever may pass to a house close by.
        self.fever.tick += dt;
        if self.fever.tick >= 1.0 {
            self.fever.tick -= 1.0;
            let sick: Vec<usize> = (0..self.buildings.len()).filter(|&i| self.buildings[i].fever > 0.0).collect();
            let mut catch = Vec::new();
            for &i in &sick {
                let b = &self.buildings[i];
                if self.fire_cover(b, "physician") {
                    continue;
                }
                let (bx, by) = b.center();
                let (bw, bh) = (b.width as f32, b.height as f32);
                for o in &self.buildings {
                    if o.id == b.id || o.fever > 0.0 || o.house.is_none() {
                        continue;
                    }
                    let (ox, oy) = o.center();
                    let gx = ((ox - bx).abs() - (bw + o.width as f32) * 0.5).max(0.0);
                    let gy = ((oy - by).abs() - (bh + o.height as f32) * 0.5).max(0.0);
                    if gx * gx + gy * gy > CONTAGION_GAP * CONTAGION_GAP {
                        continue;
                    }
                    let risk = self.fever_risk(o);
                    if risk <= 0.0 {
                        continue;
                    }
                    let mut chance = CONTAGION_CHANCE * risk;
                    if drought {
                        chance *= 1.6;
                    }
                    let h = self.fever_hash((b.id as u64) << 21 ^ o.id as u64);
                    if ((h % 10_000) as f32 / 10_000.0) < chance {
                        catch.push(o.id);
                    }
                }
            }
            for id in catch {
                if self.fall_ill(id) {
                    if let Some(b) = self.buildings.iter().find(|b| b.id == id) {
                        let (x, y) = b.center();
                        self.pending_events.push(SimEvent::FloatingText {
                            x,
                            y,
                            text: "The fever spreads".into(),
                            color: [0.92, 0.86, 0.42],
                        });
                    }
                }
            }
        }

        // A new fever, now and then, while nobody is sick.
        if self.houses_with_fever() > 0 {
            return;
        }
        self.fever.next_in -= if drought { dt * 1.6 } else { dt };
        if self.fever.next_in > 0.0 {
            return;
        }
        if self.economy.total_population < FEVER_MIN_POPULATION || !self.start_fever() {
            self.fever.next_in = 60.0;
            return;
        }
        let h = self.fever_hash(131 + self.fever.outbreaks as u64);
        self.fever.next_in = 420.0 + (h % 300) as f32;
    }
}
