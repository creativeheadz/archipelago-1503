//! Pirates off the point: now and then a pirate sloop comes to lie off the realm's harbour.
//!
//! Once the realm has a harbour and enough people to be worth robbing, a sloop under a black
//! flag sails in and beats up and down a few tiles off the harbour. She never fires on the town
//! or its ships. While she lies there she takes a toll of the coasting trade from the treasury
//! every few seconds, and trade pacts pay half. A harbour battery (`battery_defense`), a
//! watchtower or the realm's own armed ships can drive her off: once she has lost enough of her
//! strength she runs for the open sea, and the harbour pays a bounty. Left alone, she sails off
//! with her plunder after a few minutes. A letter can pay her to go (`end_pirates`).

use serde::{Deserialize, Serialize};

use crate::chronicle::ChronicleKind;
use crate::logistics::find_water_path;
use crate::plugin::SimEvent;
use crate::registry::StoryTrigger;
use crate::sim::Simulation;
use crate::units::{UnitFaction, UnitOrder};
use crate::world::TerrainKind;

/// The profession of the pirate ship.
pub const PIRATE_SHIP: &str = "pirate_sloop";
/// A new realm goes this long before pirates may first come.
pub const FIRST_PIRATES_DELAY: f32 = 1080.0;
/// An older save may see pirates this soon after loading.
pub const OLD_SAVE_PIRATES_DELAY: f32 = 240.0;
/// Pirates only come to a realm with this many people.
pub const PIRATES_MIN_POPULATION: i32 = 120;
/// How long a sloop lies off the point if nobody drives her off.
pub const LURK_SECS: f32 = 150.0;
/// She takes a toll of the coasting trade this often.
pub const TOLL_SECS: f32 = 20.0;
/// She runs for the open sea once her strength falls below this share.
pub const FLEE_SHARE: f32 = 0.45;
/// The harbour pays this much for driving a pirate off.
pub const PIRATE_BOUNTY: i32 = 150;
/// Trade pacts pay this share while pirates lie off the point.
pub const PIRATE_TRADE_SHARE: f32 = 0.5;
/// A fleeing sloop is gone after this long, wherever she is.
const FLEE_SECS: f32 = 30.0;

fn old_save_pirates_delay() -> f32 {
    OLD_SAVE_PIRATES_DELAY
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PirateState {
    /// Seconds until pirates may next come.
    #[serde(default = "old_save_pirates_delay")]
    pub next_in: f32,
    /// Pirate ships that have come to the realm.
    #[serde(default)]
    pub raids: u32,
    /// Pirate ships the realm has driven off or sunk.
    #[serde(default)]
    pub driven_off: u32,
    /// The pirate ship off the point now, if any.
    #[serde(default)]
    pub ship_id: Option<u32>,
    /// Seconds she will still lie there before sailing off with her plunder.
    #[serde(default)]
    pub remaining: f32,
    /// Seconds until her next toll.
    #[serde(default)]
    pub toll_in: f32,
    /// Gold taken this time.
    #[serde(default)]
    pub taken: i32,
    /// She is running for the open sea.
    #[serde(default)]
    pub fleeing: bool,
    /// Seconds left before a fleeing ship is gone.
    #[serde(default)]
    pub flee_left: f32,
    /// Where she runs to.
    #[serde(default)]
    pub flee_to: (f32, f32),
}

impl Default for PirateState {
    fn default() -> Self {
        Self {
            next_in: OLD_SAVE_PIRATES_DELAY,
            raids: 0,
            driven_off: 0,
            ship_id: None,
            remaining: 0.0,
            toll_in: 0.0,
            taken: 0,
            fleeing: false,
            flee_left: 0.0,
            flee_to: (0.0, 0.0),
        }
    }
}

impl PirateState {
    pub fn new_realm() -> Self {
        Self {
            next_in: FIRST_PIRATES_DELAY,
            ..Self::default()
        }
    }
}

impl Simulation {
    /// The pirate ship off the point, while she is still there and not yet running.
    pub fn pirate_ship(&self) -> Option<&crate::units::UnitEntity> {
        let id = self.pirates.ship_id?;
        self.units.iter().find(|u| u.id == id && u.hp > 0)
    }

    /// Whether a pirate ship lies off the point, taking her toll.
    pub fn pirates_lurking(&self) -> bool {
        !self.pirates.fleeing && self.pirate_ship().is_some()
    }

    fn pirate_hash(&self, salt: u64) -> u64 {
        let mut h = self
            .seed
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add((self.sim_time as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
            .wrapping_add(salt.wrapping_mul(0x94D0_49BB_1331_11EB));
        h ^= h >> 30;
        h = h.wrapping_mul(0xD6E8_FEB8_6659_FD93);
        h ^ (h >> 31)
    }

    /// Whether every tile within `r` of this spot is water.
    fn open_water(&self, x: i32, y: i32, r: i32) -> bool {
        for dy in -r..=r {
            for dx in -r..=r {
                if !self.map.in_bounds(x + dx, y + dy) {
                    return false;
                }
                if !self.map.get((x + dx) as u16, (y + dy) as u16).terrain.is_water() {
                    return false;
                }
            }
        }
        true
    }

    /// Whether a straight run between two spots stays on water.
    fn straight_water(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let steps = (((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt() * 3.0).ceil().max(1.0) as i32;
        (0..=steps).all(|s| {
            let t = s as f32 / steps as f32;
            let x = a.0 + (b.0 - a.0) * t;
            let y = a.1 + (b.1 - a.1) * t;
            self.map.in_bounds(x as i32, y as i32) && self.map.get(x as u16, y as u16).terrain.is_water()
        })
    }

    /// The realm's harbours: player buildings ships shelter at.
    fn harbour_centres(&self) -> Vec<(f32, f32)> {
        self.buildings
            .iter()
            .filter(|b| b.owner_culture_id.is_none())
            .filter(|b| self.registry.buildings.get(&b.def_id).is_some_and(|d| d.haven_radius > 0.0))
            .map(|b| b.center())
            .collect()
    }

    /// Where a pirate would lie off this harbour: two spots of open water to beat between, a few
    /// tiles out, and a spot further out to come in from. None if the harbour has no open sea.
    pub fn pirate_anchorage(&self, harbour: (f32, f32), salt: u64) -> Option<[(f32, f32); 3]> {
        let (hx, hy) = harbour;
        let mut spots: Vec<(f32, f32)> = Vec::new();
        let mut far: Vec<(f32, f32)> = Vec::new();
        for dy in -18_i32..=18 {
            for dx in -18_i32..=18 {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                let (x, y) = (hx as i32 + dx, hy as i32 + dy);
                if !(5.5..=18.0).contains(&d) || !self.map.in_bounds(x, y) {
                    continue;
                }
                let t = self.map.get(x as u16, y as u16);
                if !t.terrain.is_water() {
                    continue;
                }
                let spot = (x as f32 + 0.5, y as f32 + 0.5);
                if d <= 8.5 && self.open_water(x, y, 1) {
                    spots.push(spot);
                } else if d >= 13.0 && t.terrain == TerrainKind::DeepWater && self.open_water(x, y, 2) {
                    far.push(spot);
                }
            }
        }
        if spots.is_empty() {
            return None;
        }
        let h = self.pirate_hash(salt);
        let a = spots[(h % spots.len() as u64) as usize];
        // The second spot: three to five tiles from the first, along a straight run of water.
        let b = spots
            .iter()
            .copied()
            .filter(|s| {
                let d2 = (s.0 - a.0).powi(2) + (s.1 - a.1).powi(2);
                (9.0..=25.0).contains(&d2) && self.straight_water(a, *s)
            })
            .min_by(|p, q| {
                let dp = ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2) - 16.0).abs();
                let dq = ((q.0 - a.0).powi(2) + (q.1 - a.1).powi(2) - 16.0).abs();
                dp.partial_cmp(&dq).unwrap()
            })
            .unwrap_or(a);
        let start = far
            .iter()
            .copied()
            .min_by(|p, q| {
                let dp = (p.0 - a.0).powi(2) + (p.1 - a.1).powi(2);
                let dq = (q.0 - a.0).powi(2) + (q.1 - a.1).powi(2);
                dp.partial_cmp(&dq).unwrap()
            })
            .unwrap_or(a);
        Some([a, b, start])
    }

    /// Whether a harbour battery of the realm has this spot under its guns.
    pub fn battery_covers(&self, x: f32, y: f32) -> bool {
        self.buildings.iter().any(|b| {
            b.owner_culture_id.is_none()
                && self.registry.buildings.get(&b.def_id).is_some_and(|d| {
                    d.behavior_id.as_deref() == Some("battery_defense") && {
                        let (cx, cy) = b.center();
                        (cx - x).powi(2) + (cy - y).powi(2) <= d.influence_radius.powi(2)
                    }
                })
        })
    }

    /// A pirate ship comes to lie off the realm's harbour. Returns false if there is no harbour
    /// with open sea before it.
    pub fn start_pirates(&mut self) -> bool {
        if self.pirates.ship_id.is_some() {
            return false;
        }
        let harbours = self.harbour_centres();
        if harbours.is_empty() {
            return false;
        }
        let h = self.pirate_hash(17 + self.pirates.raids as u64);
        let harbour = harbours[(h % harbours.len() as u64) as usize];
        let Some([a, b, start]) = self.pirate_anchorage(harbour, 29 + self.pirates.raids as u64) else {
            return false;
        };
        let Some(id) = self.spawn_unit(PIRATE_SHIP, UnitFaction::Raider, start.0, start.1) else {
            return false;
        };
        let path = if start != a {
            find_water_path(&self.map, (start.0 as u16, start.1 as u16), (a.0 as u16, a.1 as u16))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        if let Some(u) = self.units.iter_mut().find(|u| u.id == id) {
            u.name = "Pirate Sloop".into();
            u.path = path;
            u.order = UnitOrder::Patrol {
                ax: a.0,
                ay: a.1,
                bx: b.0,
                by: b.1,
                to_b: false,
            };
        }
        self.pirates.raids += 1;
        self.pirates.ship_id = Some(id);
        self.pirates.remaining = LURK_SECS;
        self.pirates.toll_in = TOLL_SECS;
        self.pirates.taken = 0;
        self.pirates.fleeing = false;
        self.pirates.flee_left = 0.0;
        self.pirates.flee_to = start;
        self.pending_events.push(SimEvent::PirateNotice { x: a.0, y: a.1 });
        let text = if self.battery_covers(a.0, a.1) {
            "A pirate sloop stands in toward the harbour, under the battery's guns."
        } else if self.has_service_behavior("battery_defense") {
            "A pirate sloop lies off the point, out of the battery's reach. She takes a toll of \
             the coasting trade, and trade pacts pay half, until she is driven off."
        } else {
            "A pirate sloop lies off the point. She takes a toll of the coasting trade, and trade \
             pacts pay half, until a harbour battery or armed ships drive her off."
        };
        self.pending_events.push(SimEvent::BannerNotice { text: text.into() });
        if self.pirates.raids == 1 {
            self.chronicle_note(
                ChronicleKind::Pirates,
                "Pirates Off the Point",
                "A sloop under a black flag came to lie off the point, and the coasters stayed in harbour.",
            );
        }
        self.queue_pirate_letter();
        true
    }

    fn has_service_behavior(&self, behavior: &str) -> bool {
        self.buildings.iter().any(|b| {
            b.owner_culture_id.is_none()
                && self
                    .registry
                    .buildings
                    .get(&b.def_id)
                    .is_some_and(|d| d.behavior_id.as_deref() == Some(behavior))
        })
    }

    /// Opens a letter about the pirates, if the deck holds one the realm has not read.
    fn queue_pirate_letter(&mut self) {
        let eligible: Vec<String> = self
            .registry
            .stories
            .iter()
            .filter(|s| match &s.trigger {
                StoryTrigger::Pirates { min_tier, max_tier } => {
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
        let h = self.pirate_hash(83);
        let pick = eligible[(h >> 7) as usize % eligible.len()].clone();
        self.queue_letter(pick);
    }

    /// The pirate ship runs for the open sea.
    fn pirates_flee(&mut self) {
        let Some(id) = self.pirates.ship_id else {
            return;
        };
        self.pirates.fleeing = true;
        self.pirates.flee_left = FLEE_SECS;
        let to = self.pirates.flee_to;
        if let Some(u) = self.units.iter_mut().find(|u| u.id == id) {
            let from = (u.x as u16, u.y as u16);
            u.path = find_water_path(&self.map, from, (to.0 as u16, to.1 as u16)).unwrap_or_default();
            u.order = UnitOrder::MoveTo { x: to.0, y: to.1 };
            // Under full sail now
            u.speed *= 1.3;
        }
    }

    /// The pirate ship weighs anchor and sails away, with no bounty paid (a letter's choice).
    pub fn end_pirates_now(&mut self) {
        if self.pirates_lurking() {
            self.pending_events.push(SimEvent::BannerNotice {
                text: "The pirate sloop weighs anchor and sails away.".into(),
            });
            self.pirates_flee();
        }
    }

    fn clear_pirates(&mut self, next_in: f32) {
        self.pirates.ship_id = None;
        self.pirates.fleeing = false;
        self.pirates.flee_left = 0.0;
        self.pirates.remaining = 0.0;
        self.pirates.next_in = next_in;
    }

    fn pay_pirate_bounty(&mut self) {
        self.pirates.driven_off += 1;
        self.economy.gold += PIRATE_BOUNTY as f32;
        if self.pirates.driven_off == 1 {
            self.chronicle_note(
                ChronicleKind::Pirates,
                "The Pirates Driven Off",
                "For the first time the realm drove a pirate from its waters, and the harbour paid the gunners a bounty.",
            );
        }
    }

    /// Pirates come, take their toll, and are driven off or sail away.
    pub fn step_pirates(&mut self, dt: f32) {
        let next = 540.0 + (self.pirate_hash(131 + self.pirates.raids as u64) % 360) as f32;
        if let Some(id) = self.pirates.ship_id {
            let ship = self.units.iter().find(|u| u.id == id && u.hp > 0).map(|u| {
                (u.x, u.y, u.hp, u.max_hp, matches!(u.order, UnitOrder::MoveTo { .. }))
            });
            let Some((x, y, hp, max_hp, sailing)) = ship else {
                // Sunk
                if !self.pirates.fleeing {
                    self.pay_pirate_bounty();
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: format!(
                            "The pirate sloop has gone down off the point. The harbour pays a bounty of {} gold.",
                            PIRATE_BOUNTY
                        ),
                    });
                }
                self.clear_pirates(next);
                return;
            };
            if self.pirates.fleeing {
                self.pirates.flee_left -= dt;
                let (tx, ty) = self.pirates.flee_to;
                let there = (tx - x).powi(2) + (ty - y).powi(2) <= 1.5 * 1.5;
                if there || !sailing || self.pirates.flee_left <= 0.0 {
                    self.units.retain(|u| u.id != id);
                    self.clear_pirates(next);
                }
                return;
            }
            if (hp as f32) < max_hp as f32 * FLEE_SHARE {
                self.pay_pirate_bounty();
                self.pending_events.push(SimEvent::FloatingText {
                    x,
                    y,
                    text: format!("Bounty +{} gold", PIRATE_BOUNTY),
                    color: [0.96, 0.84, 0.40],
                });
                self.pending_events.push(SimEvent::BannerNotice {
                    text: format!(
                        "The pirates have had enough and run for the open sea. The harbour pays a bounty of {} gold.",
                        PIRATE_BOUNTY
                    ),
                });
                self.pirates_flee();
                return;
            }
            self.pirates.remaining -= dt;
            self.pirates.toll_in -= dt;
            if self.pirates.toll_in <= 0.0 {
                self.pirates.toll_in = TOLL_SECS;
                let toll = (self.economy.gold * 0.015).clamp(15.0, 120.0).min(self.economy.gold.max(0.0)).floor();
                if toll >= 1.0 {
                    self.economy.gold -= toll;
                    self.pirates.taken += toll as i32;
                    self.pending_events.push(SimEvent::FloatingText {
                        x,
                        y,
                        text: format!("-{} gold: a coaster plundered", toll as i32),
                        color: [0.92, 0.46, 0.40],
                    });
                }
            }
            if self.pirates.remaining <= 0.0 {
                let text = if self.pirates.taken > 0 {
                    format!("The pirate sloop sails off with {} gold of plunder.", self.pirates.taken)
                } else {
                    "The pirate sloop sails off empty-handed.".to_string()
                };
                self.pending_events.push(SimEvent::BannerNotice { text });
                self.pirates_flee();
            }
            return;
        }

        self.pirates.next_in -= dt;
        if self.pirates.next_in > 0.0 {
            return;
        }
        if self.economy.total_population < PIRATES_MIN_POPULATION || !self.start_pirates() {
            self.pirates.next_in = 90.0;
        }
    }
}
