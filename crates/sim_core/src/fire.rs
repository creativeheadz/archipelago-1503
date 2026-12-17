//! Fire in the town: a spark in a timber house or a hot workshop, and how it spreads.
//!
//! Now and then a fire breaks out in a building that can burn: the timber houses of the early
//! ages (`fire_risk` on the tier) and the trades that keep a furnace or a kiln (`fire_risk` on
//! the building). A burning building stops work and loses strength, though never below a
//! fifth of it, and it can catch its neighbours. A Fire Watch in reach (`fire_watch` service)
//! puts a fire out in moments and keeps it from spreading; a well in reach (`well`) shortens it
//! and halves its reach. Drought makes fires likelier and fiercer, and rain puts them out.

use serde::{Deserialize, Serialize};

use crate::chronicle::ChronicleKind;
use crate::economy::BuildingEntity;
use crate::plugin::SimEvent;
use crate::registry::StoryTrigger;
use crate::sim::Simulation;
use crate::weather::WeatherKind;

/// A new realm goes this long before its first fire.
pub const FIRST_FIRE_DELAY: f32 = 540.0;
/// An older save sees its first fire this soon after loading.
pub const OLD_SAVE_FIRE_DELAY: f32 = 90.0;
/// How long a fire burns with nobody to fight it.
pub const BURN_SECS: f32 = 40.0;
/// A Fire Watch in reach has a fire out within this many seconds.
pub const WATCH_BURN_SECS: f32 = 6.0;
/// Fire wears a building down to this share of its strength and no further.
pub const FIRE_HP_FLOOR: f32 = 0.2;
/// Fires only break out once the realm has this many people.
pub const FIRE_MIN_POPULATION: i32 = 30;
/// Footprints closer than this many tiles can pass a fire between them.
pub const SPREAD_GAP: f32 = 1.6;
/// Chance each second that a fire leaps to a neighbour with a fire risk of 1.
pub const SPREAD_CHANCE: f32 = 0.022;
/// A building that has just burnt has nothing left to catch for this long.
pub const BURNT_OUT_SECS: f32 = 180.0;

fn old_save_fire_delay() -> f32 {
    OLD_SAVE_FIRE_DELAY
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FireState {
    /// Seconds until the next fire may break out.
    #[serde(default = "old_save_fire_delay")]
    pub next_in: f32,
    /// Fires the realm has had.
    #[serde(default)]
    pub fires: u32,
    /// Builds up to a whole second for damage and spreading.
    #[serde(default)]
    pub tick: f32,
}

impl Default for FireState {
    fn default() -> Self {
        Self {
            next_in: OLD_SAVE_FIRE_DELAY,
            fires: 0,
            tick: 0.0,
        }
    }
}

impl FireState {
    pub fn new_realm() -> Self {
        Self {
            next_in: FIRST_FIRE_DELAY,
            ..Self::default()
        }
    }
}

impl Simulation {
    /// How readily this building catches fire: 0 for one that cannot burn.
    pub fn fire_risk(&self, b: &BuildingEntity) -> f32 {
        if b.owner_culture_id.is_some() {
            return 0.0;
        }
        if let Some(h) = &b.house {
            return self.registry.tiers.get(&h.tier_id).map(|t| t.fire_risk).unwrap_or(0.5);
        }
        self.registry.buildings.get(&b.def_id).map(|d| d.fire_risk).unwrap_or(0.0)
    }

    /// Whether one of the realm's buildings with this service tag has `b` in its reach.
    pub fn fire_cover(&self, b: &BuildingEntity, tag: &str) -> bool {
        let (cx, cy) = b.center();
        self.buildings.iter().any(|o| {
            o.owner_culture_id.is_none()
                && !o.paused
                && self.registry.buildings.get(&o.def_id).is_some_and(|d| {
                    d.service_tags.iter().any(|t| t == tag) && {
                        let (ox, oy) = o.center();
                        (ox - cx).powi(2) + (oy - cy).powi(2) <= d.influence_radius.powi(2)
                    }
                })
        })
    }

    /// How many of the realm's buildings are burning.
    pub fn fires_burning(&self) -> usize {
        self.buildings.iter().filter(|b| b.burning > 0.0).count()
    }

    fn fire_hash(&self, salt: u64) -> u64 {
        let mut h = self
            .seed
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add((self.sim_time as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
            .wrapping_add(salt.wrapping_mul(0x1656_67B1_9E37_79F9));
        h ^= h >> 29;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^ (h >> 32)
    }

    /// "the Fisher's Hut", or for a home "a Homesteaders' house".
    fn fire_place_name(&self, b: &BuildingEntity) -> String {
        if let Some(h) = &b.house {
            let tier = self.registry.tiers.get(&h.tier_id).map(|t| t.name.as_str()).unwrap_or("family");
            return if tier.ends_with('s') {
                format!("a {}' house", tier)
            } else {
                format!("a {}'s house", tier)
            };
        }
        let name = self.registry.buildings.get(&b.def_id).map(|d| d.name.clone()).unwrap_or_else(|| b.def_id.clone());
        format!("the {}", name)
    }

    /// Sets a building alight. Returns false if it cannot burn or is already burning.
    pub fn ignite(&mut self, building_id: u32) -> bool {
        let Some(idx) = self.buildings.iter().position(|b| b.id == building_id) else {
            return false;
        };
        let b = &self.buildings[idx];
        let burnt_out = b.last_damage_time > 0.0 && self.sim_time - b.last_damage_time < BURNT_OUT_SECS;
        if b.burning > 0.0 || burnt_out || self.fire_risk(b) <= 0.0 {
            return false;
        }
        let fierce = if self.weather.kind == WeatherKind::Drought { 1.4 } else { 1.0 };
        self.buildings[idx].burning = BURN_SECS * fierce;
        self.buildings[idx].last_damage_time = self.sim_time;
        true
    }

    /// Puts out every fire in the realm at once.
    pub fn douse_all_fires(&mut self) {
        for b in &mut self.buildings {
            b.burning = 0.0;
        }
    }

    /// A fire breaks out somewhere in the town, by chance weighted to what burns best.
    fn start_town_fire(&mut self) -> bool {
        let candidates: Vec<(u32, f32)> = self
            .buildings
            .iter()
            .filter(|b| b.burning <= 0.0)
            .map(|b| (b.id, self.fire_risk(b)))
            .filter(|(_, r)| *r > 0.0)
            .collect();
        let total: f32 = candidates.iter().map(|c| c.1).sum();
        if candidates.len() < 4 || total <= 0.0 {
            return false;
        }
        let h = self.fire_hash(7 + self.fire.fires as u64);
        let mut pick = (h % 10_000) as f32 / 10_000.0 * total;
        let mut chosen = candidates[0].0;
        for (id, r) in &candidates {
            if pick < *r {
                chosen = *id;
                break;
            }
            pick -= r;
        }
        if !self.ignite(chosen) {
            return false;
        }
        self.fire.fires += 1;
        let Some(b) = self.buildings.iter().find(|b| b.id == chosen).cloned() else {
            return false;
        };
        let name = self.fire_place_name(&b);
        let watched = self.fire_cover(&b, "fire_watch");
        let (x, y) = b.center();
        self.pending_events.push(SimEvent::FireBell { x, y });
        let text = if watched {
            format!("Fire in {}. The Fire Watch is on its way.", name)
        } else if self.has_fire_watch() {
            format!("Fire in {}, out of the Fire Watch's reach.", name)
        } else {
            format!(
                "Fire in {}. It may spread to its neighbours; a Fire Watch in reach would put it out.",
                name
            )
        };
        self.pending_events.push(SimEvent::BannerNotice { text });
        if self.fire.fires == 1 {
            self.chronicle_note(
                ChronicleKind::Fire,
                "The First Fire",
                &format!("Fire broke out in {}. The neighbours ran with buckets.", name),
            );
        }
        self.queue_fire_letter();
        true
    }

    fn has_fire_watch(&self) -> bool {
        self.buildings.iter().any(|o| {
            o.owner_culture_id.is_none()
                && self
                    .registry
                    .buildings
                    .get(&o.def_id)
                    .is_some_and(|d| d.service_tags.iter().any(|t| t == "fire_watch"))
        })
    }

    /// Opens a letter about the fire, if the deck holds one the realm has not read.
    fn queue_fire_letter(&mut self) {
        let eligible: Vec<String> = self
            .registry
            .stories
            .iter()
            .filter(|s| match &s.trigger {
                StoryTrigger::Fire { min_tier, max_tier } => {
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
        let h = self.fire_hash(53);
        let pick = eligible[(h >> 7) as usize % eligible.len()].clone();
        self.queue_letter(pick);
    }

    /// Fires break out, burn, spread and go out.
    pub fn step_fire(&mut self, dt: f32) {
        let wet = matches!(self.weather.kind, WeatherKind::Rain | WeatherKind::Storm);
        let drought = self.weather.kind == WeatherKind::Drought;

        // Burning: each fire counts down, faster under a well or in the rain, and a Fire
        // Watch in reach caps what is left of it.
        let mut out = Vec::new();
        for i in 0..self.buildings.len() {
            if self.buildings[i].burning <= 0.0 {
                continue;
            }
            let b = &self.buildings[i];
            let watched = self.fire_cover(b, "fire_watch");
            let mut rate = 1.0;
            if self.fire_cover(b, "well") {
                rate *= 2.0;
            }
            if wet {
                rate *= 8.0;
            }
            let b = &mut self.buildings[i];
            if watched {
                b.burning = b.burning.min(WATCH_BURN_SECS);
            }
            b.burning -= dt * rate;
            b.last_damage_time = self.sim_time;
            if b.burning <= 0.0 {
                b.burning = 0.0;
                out.push(b.center());
            }
        }
        for (x, y) in out {
            self.pending_events.push(SimEvent::FloatingText {
                x,
                y,
                text: "The fire is out".into(),
                color: [0.62, 0.84, 0.98],
            });
        }

        // Once a second: fire eats at the buildings and leaps to their neighbours.
        self.fire.tick += dt;
        if self.fire.tick >= 1.0 {
            self.fire.tick -= 1.0;
            let burning: Vec<usize> = (0..self.buildings.len()).filter(|&i| self.buildings[i].burning > 0.0).collect();
            let mut catch = Vec::new();
            for &i in &burning {
                let b = &mut self.buildings[i];
                let floor = (b.max_hp as f32 * FIRE_HP_FLOOR) as i32;
                if b.hp > floor {
                    b.hp = (b.hp - (b.max_hp / 45).max(2)).max(floor);
                }
                let b = &self.buildings[i];
                if wet || self.fire_cover(b, "fire_watch") {
                    continue;
                }
                let (bx, by) = b.center();
                let (bw, bh) = (b.width as f32, b.height as f32);
                for o in &self.buildings {
                    if o.id == b.id || o.burning > 0.0 {
                        continue;
                    }
                    let risk = self.fire_risk(o);
                    if risk <= 0.0 {
                        continue;
                    }
                    let (ox, oy) = o.center();
                    let gx = ((ox - bx).abs() - (bw + o.width as f32) * 0.5).max(0.0);
                    let gy = ((oy - by).abs() - (bh + o.height as f32) * 0.5).max(0.0);
                    if gx * gx + gy * gy > SPREAD_GAP * SPREAD_GAP {
                        continue;
                    }
                    let mut chance = SPREAD_CHANCE * risk;
                    if drought {
                        chance *= 1.8;
                    }
                    if self.fire_cover(o, "well") {
                        chance *= 0.5;
                    }
                    let h = self.fire_hash((b.id as u64) << 20 ^ o.id as u64);
                    if ((h % 10_000) as f32 / 10_000.0) < chance {
                        catch.push(o.id);
                    }
                }
            }
            for id in catch {
                if self.ignite(id) {
                    if let Some(b) = self.buildings.iter().find(|b| b.id == id) {
                        let (x, y) = b.center();
                        self.pending_events.push(SimEvent::FloatingText {
                            x,
                            y,
                            text: "The fire spreads".into(),
                            color: [1.0, 0.56, 0.30],
                        });
                    }
                }
            }
        }

        // A new fire, now and then, while none is burning.
        if self.fires_burning() > 0 {
            return;
        }
        self.fire.next_in -= if drought { dt * 2.0 } else { dt };
        if self.fire.next_in > 0.0 {
            return;
        }
        if wet {
            self.fire.next_in = 30.0;
            return;
        }
        if self.economy.total_population < FIRE_MIN_POPULATION || !self.start_town_fire() {
            self.fire.next_in = 60.0;
            return;
        }
        let h = self.fire_hash(101 + self.fire.fires as u64);
        self.fire.next_in = 300.0 + (h % 240) as f32;
    }
}
