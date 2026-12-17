//! Weather over the isles: fair days broken by spells of rain, storms and drought.
//!
//! A spell changes how hard the realm can work. Drought slows fields and pastures, rain helps
//! them, and a storm keeps the fishers ashore and batters ships out at sea. Ships at a quay
//! (a building's `haven_radius`) or within a lighthouse's light ride the storm out, and a
//! harbour mends them in calm weather. Storms and droughts can bring a letter with bad news.

use serde::{Deserialize, Serialize};

use crate::chronicle::ChronicleKind;
use crate::plugin::SimEvent;
use crate::registry::{BuildingDef, Exposure, StoryTrigger};
use crate::sim::Simulation;
use crate::units::UnitFaction;

/// A new realm has this long of fair weather before the first spell.
pub const FIRST_SPELL_DELAY: f32 = 300.0;
/// An older save sees its first spell (always a storm) this soon after loading.
pub const OLD_SAVE_SPELL_DELAY: f32 = 60.0;
/// An observatory warns of the coming spell this many seconds before it breaks.
pub const FORECAST_SECS: f32 = 45.0;
/// A storm wears a ship down to this share of its strength and no further.
pub const STORM_SHIP_FLOOR: f32 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherKind {
    #[default]
    Fair,
    Rain,
    Storm,
    Drought,
}

impl WeatherKind {
    pub fn id(self) -> &'static str {
        match self {
            WeatherKind::Fair => "fair",
            WeatherKind::Rain => "rain",
            WeatherKind::Storm => "storm",
            WeatherKind::Drought => "drought",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WeatherKind::Fair => "Fair",
            WeatherKind::Rain => "Rain",
            WeatherKind::Storm => "Storm",
            WeatherKind::Drought => "Drought",
        }
    }

    /// What the weather does, for the top bar's tooltip.
    pub fn effects(self) -> &'static str {
        match self {
            WeatherKind::Fair => "Fair weather. Every trade works at its usual pace.",
            WeatherKind::Rain => "Soft rain. Fields and pastures work a quarter faster.",
            WeatherKind::Storm => {
                "A storm. Fishers stay ashore and fields work slower. Ships at sea are battered \
                 unless they lie at a quay or within a lighthouse's light."
            }
            WeatherKind::Drought => "Drought. Fields and pastures bring in half their usual yield.",
        }
    }

    /// How fast work goes for a building with this exposure.
    pub fn work_factor(self, exposure: Exposure) -> f32 {
        match (self, exposure) {
            (WeatherKind::Rain, Exposure::Fields) => 1.25,
            (WeatherKind::Drought, Exposure::Fields) => 0.5,
            (WeatherKind::Storm, Exposure::Fields) => 0.8,
            (WeatherKind::Storm, Exposure::Sea) => 0.35,
            _ => 1.0,
        }
    }
}

fn default_next_spell() -> f32 {
    OLD_SAVE_SPELL_DELAY
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Weather {
    #[serde(default)]
    pub kind: WeatherKind,
    /// Seconds left of the current spell (0 in fair weather).
    #[serde(default)]
    pub remaining: f32,
    /// How long the current spell was set to last.
    #[serde(default)]
    pub spell_len: f32,
    /// Seconds of fair weather before the next spell.
    #[serde(default = "default_next_spell")]
    pub next_in: f32,
    #[serde(default)]
    pub tick: f32,
    /// Ships already reported battered in this storm.
    #[serde(default)]
    pub battered: Vec<u32>,
    /// Spells since the realm was founded.
    #[serde(default)]
    pub spells: u32,
    /// The next spell, decided when the last one ended (an observatory can read it).
    #[serde(default)]
    pub next_kind: Option<WeatherKind>,
    /// The observatory has already warned of the coming spell.
    #[serde(default)]
    pub forecast_given: bool,
}

impl Default for Weather {
    fn default() -> Self {
        Self {
            kind: WeatherKind::Fair,
            remaining: 0.0,
            spell_len: 0.0,
            next_in: default_next_spell(),
            tick: 0.0,
            battered: Vec::new(),
            spells: 0,
            next_kind: None,
            forecast_given: false,
        }
    }
}

impl Weather {
    pub fn new_realm() -> Self {
        Self {
            next_in: FIRST_SPELL_DELAY,
            ..Self::default()
        }
    }

    /// How far the spell has run, 0 at its start and 1 at its end.
    pub fn spell_progress(&self) -> f32 {
        if self.kind == WeatherKind::Fair || self.spell_len <= 0.0 {
            return 0.0;
        }
        (1.0 - self.remaining / self.spell_len).clamp(0.0, 1.0)
    }
}

impl Simulation {
    /// How fast this building works in today's weather.
    pub fn weather_work_factor(&self, def: &BuildingDef) -> f32 {
        self.weather.kind.work_factor(def.exposure)
    }

    /// Whether the realm has an observatory to read the weather.
    pub fn has_observatory(&self) -> bool {
        self.buildings.iter().any(|b| {
            b.owner_culture_id.is_none()
                && !b.paused
                && self
                    .registry
                    .buildings
                    .get(&b.def_id)
                    .is_some_and(|d| d.service_tags.iter().any(|t| t == "observatory"))
        })
    }

    /// The coming spell and the seconds until it breaks, when an observatory can see it.
    pub fn weather_forecast(&self) -> Option<(WeatherKind, f32)> {
        if self.weather.kind != WeatherKind::Fair || !self.has_observatory() {
            return None;
        }
        Some((self.weather.next_kind?, self.weather.next_in.max(0.0)))
    }

    /// Whether a ship at this spot rides out a storm: at a quay, or within a lighthouse's light.
    pub fn ship_is_sheltered(&self, x: f32, y: f32) -> bool {
        self.buildings.iter().any(|b| {
            if b.owner_culture_id.is_some() {
                return false;
            }
            let Some(def) = self.registry.buildings.get(&b.def_id) else {
                return false;
            };
            let mut r = def.haven_radius;
            if def.service_tags.iter().any(|t| t == "lighthouse") {
                r = r.max(def.influence_radius);
            }
            if r <= 0.0 {
                return false;
            }
            let (cx, cy) = b.center();
            (cx - x).powi(2) + (cy - y).powi(2) <= r * r
        })
    }

    /// Whether a ship at this spot lies at a quay, where it is mended in calm weather.
    fn ship_at_quay(&self, x: f32, y: f32) -> bool {
        self.buildings.iter().any(|b| {
            if b.owner_culture_id.is_some() {
                return false;
            }
            let Some(def) = self.registry.buildings.get(&b.def_id) else {
                return false;
            };
            let r = def.haven_radius;
            let (cx, cy) = b.center();
            r > 0.0 && (cx - x).powi(2) + (cy - y).powi(2) <= r * r
        })
    }

    /// Sets a spell of weather at once, with its notices and any letter it brings.
    pub fn set_weather(&mut self, kind: WeatherKind, seconds: f32) {
        if kind == WeatherKind::Fair {
            if self.weather.kind != WeatherKind::Fair {
                self.end_spell();
            }
            return;
        }
        self.begin_spell(kind, seconds.max(1.0));
    }

    fn weather_hash(&self, salt: u64) -> u64 {
        self.seed
            .wrapping_mul(0xA24B_AED4_963E_E407)
            .wrapping_add((self.sim_time as u64).wrapping_mul(0x9FB2_1C65_1E98_DF25))
            .wrapping_add(salt.wrapping_mul(0x2545_F491_4F6C_DD1D))
    }

    fn begin_spell(&mut self, kind: WeatherKind, seconds: f32) {
        let was = self.weather.kind;
        self.weather.kind = kind;
        self.weather.remaining = seconds;
        self.weather.spell_len = seconds;
        self.weather.tick = 0.0;
        self.weather.battered.clear();
        self.weather.spells += 1;
        self.weather.next_kind = None;
        self.weather.forecast_given = false;
        if was == kind {
            return;
        }
        match kind {
            WeatherKind::Storm => {
                self.wind_strength = self.wind_strength.max(1.3);
                self.chronicle_note(
                    ChronicleKind::Weather,
                    "A Storm Off the Sea",
                    "A storm came in off the sea. The boats were drawn up and the shutters barred.",
                );
                self.pending_events.push(SimEvent::BannerNotice {
                    text: "A storm comes in off the sea. Fishers stay ashore; ships out at sea \
                           will be battered unless they lie at a quay or in a lighthouse's light."
                        .into(),
                });
            }
            WeatherKind::Drought => {
                self.chronicle_note(
                    ChronicleKind::Weather,
                    "The Dry Season",
                    "No rain fell for weeks. The pastures browned and the farms brought in half.",
                );
                self.pending_events.push(SimEvent::BannerNotice {
                    text: "No rain for weeks. Fields and pastures bring in half until it breaks.".into(),
                });
            }
            WeatherKind::Rain => {
                self.pending_events.push(SimEvent::BannerNotice {
                    text: "Soft rain over the isles. The fields drink it in.".into(),
                });
            }
            WeatherKind::Fair => {}
        }
        self.queue_weather_letter(kind);
    }

    fn end_spell(&mut self) {
        let kind = self.weather.kind;
        let h = self.weather_hash(7 + self.weather.spells as u64);
        self.weather.kind = WeatherKind::Fair;
        self.weather.remaining = 0.0;
        self.weather.spell_len = 0.0;
        self.weather.battered.clear();
        self.weather.next_in = 150.0 + (h % 120) as f32;
        self.weather.next_kind = None;
        self.weather.forecast_given = false;
        let text = match kind {
            WeatherKind::Storm => {
                self.wind_strength = self.wind_strength.min(0.9);
                "The storm has blown itself out. Ships at a quay are mended there."
            }
            WeatherKind::Drought => "The drought breaks. The farms are back to their old yield.",
            WeatherKind::Rain => "The rain clears.",
            WeatherKind::Fair => return,
        };
        self.pending_events.push(SimEvent::BannerNotice { text: text.into() });
    }

    /// Opens a letter about this weather, if the deck holds one the realm has not read.
    fn queue_weather_letter(&mut self, kind: WeatherKind) {
        let eligible: Vec<String> = self
            .registry
            .stories
            .iter()
            .filter(|s| match &s.trigger {
                StoryTrigger::Weather {
                    weather,
                    min_tier,
                    max_tier,
                } => {
                    weather == kind.id()
                        && self.tier_window_ok(min_tier.as_deref(), max_tier.as_deref())
                        && !self.chronicle.seen_stories.contains(&s.id)
                }
                _ => false,
            })
            .map(|s| s.id.clone())
            .collect();
        if eligible.is_empty() {
            return;
        }
        let h = self.weather_hash(31);
        let pick = eligible[(h >> 5) as usize % eligible.len()].clone();
        self.queue_letter(pick);
    }

    /// Mends every ship of the realm to full strength.
    pub(crate) fn repair_all_ships(&mut self) {
        for u in self
            .units
            .iter_mut()
            .filter(|u| u.is_ship && u.faction == UnitFaction::Player && u.hp > 0)
        {
            u.hp = u.max_hp;
        }
    }

    pub(crate) fn end_weather_now(&mut self) {
        if self.weather.kind != WeatherKind::Fair {
            self.end_spell();
        }
    }

    pub(crate) fn step_weather(&mut self, dt: f32) {
        if self.weather.kind == WeatherKind::Fair {
            let h = self.weather_hash(1 + self.weather.spells as u64);
            if self.weather.next_kind.is_none() {
                // The realm's first spell is always a storm, so its effects are learnt early.
                let roll = (h >> 9) % 100;
                self.weather.next_kind = Some(if self.weather.spells == 0 || (42..72).contains(&roll) {
                    WeatherKind::Storm
                } else if roll < 42 {
                    WeatherKind::Rain
                } else {
                    WeatherKind::Drought
                });
            }
            self.weather.next_in -= dt;
            if !self.weather.forecast_given && self.weather.next_in <= FORECAST_SECS {
                if let Some((kind, _)) = self.weather_forecast() {
                    self.weather.forecast_given = true;
                    let text = match kind {
                        WeatherKind::Storm => {
                            "The observatory's glass is falling fast: a storm will break within \
                             the minute. Bring the ships in to a quay."
                        }
                        WeatherKind::Drought => {
                            "The astronomers see no rain in the sky for weeks: a dry season is \
                             coming."
                        }
                        _ => "The observatory expects rain within the minute.",
                    };
                    self.pending_events.push(SimEvent::BannerNotice { text: text.into() });
                }
            }
            if self.weather.next_in <= 0.0 {
                let kind = self.weather.next_kind.take().unwrap_or(WeatherKind::Rain);
                let secs = match kind {
                    WeatherKind::Storm if self.weather.spells == 0 => 45.0,
                    WeatherKind::Storm => 36.0 + ((h >> 3) % 20) as f32,
                    WeatherKind::Drought => 90.0 + ((h >> 3) % 40) as f32,
                    _ => 50.0 + ((h >> 3) % 30) as f32,
                };
                self.begin_spell(kind, secs);
            }
        } else {
            self.weather.remaining -= dt;
        }

        self.weather.tick += dt;
        if self.weather.tick >= 1.0 {
            self.weather.tick -= 1.0;
            if self.weather.kind == WeatherKind::Storm {
                self.batter_ships();
            } else {
                self.mend_ships_at_quay();
            }
        }

        if self.weather.kind != WeatherKind::Fair && self.weather.remaining <= 0.0 {
            self.end_spell();
        }
    }

    fn batter_ships(&mut self) {
        let hits: Vec<(usize, f32, f32)> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.is_ship && u.faction == UnitFaction::Player && u.hp > 0)
            .filter(|(_, u)| (u.hp as f32) > u.max_hp as f32 * STORM_SHIP_FLOOR)
            .filter(|(_, u)| !self.ship_is_sheltered(u.x, u.y))
            .map(|(i, u)| (i, u.x, u.y))
            .collect();
        for (i, x, y) in hits {
            let u = &mut self.units[i];
            let floor = (u.max_hp as f32 * STORM_SHIP_FLOOR).ceil() as i32;
            u.hp = (u.hp - (u.max_hp / 60).max(1)).max(floor);
            if !self.weather.battered.contains(&u.id) {
                self.weather.battered.push(u.id);
                let name = u.name.clone();
                self.pending_events.push(SimEvent::FloatingText {
                    x,
                    y,
                    text: format!("{} is battered by the storm", name),
                    color: [0.70, 0.82, 0.96],
                });
            }
        }
    }

    fn mend_ships_at_quay(&mut self) {
        let mend: Vec<usize> = self
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.is_ship && u.faction == UnitFaction::Player && u.hp > 0 && u.hp < u.max_hp)
            .filter(|(_, u)| self.ship_at_quay(u.x, u.y))
            .map(|(i, _)| i)
            .collect();
        for i in mend {
            let u = &mut self.units[i];
            u.hp = (u.hp + (u.max_hp / 40).max(1)).min(u.max_hp);
        }
    }
}
