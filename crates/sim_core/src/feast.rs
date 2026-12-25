//! Feasts: the town spends its gold on a good time at the Marketplace, and for a while something
//! goes better than usual. The player picks which feast; the cost grows with the town, so a rich
//! late realm has something to spend its treasury on.

use crate::chronicle::ChronicleKind;
use crate::plugin::SimEvent;
use crate::sim::Simulation;
use serde::{Deserialize, Serialize};

/// How long a feast lasts.
pub const FEAST_SECS: f32 = 120.0;
/// How long the town rests before the next one.
pub const REST_SECS: f32 = 240.0;
/// The first people who ask for more than bread and a roof.
const FEAST_TIER_ORDER: u32 = 2;
/// How much faster houses fill during the Harvest Home.
const HARVEST_GROWTH: f32 = 4.0;
/// How much faster workshops work during the Craftsmen's Fair.
const FAIR_WORK: f32 = 1.25;
/// What the Regatta adds to the attitude of every people we have met.
const REGATTA_ATTITUDE: i32 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeastKind {
    HarvestHome,
    CraftsmensFair,
    Regatta,
}

pub const FEASTS: [FeastKind; 3] = [FeastKind::HarvestHome, FeastKind::CraftsmensFair, FeastKind::Regatta];

impl FeastKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::HarvestHome => "The Harvest Home",
            Self::CraftsmensFair => "The Craftsmen's Fair",
            Self::Regatta => "The Regatta",
        }
    }

    /// What it does, in a line.
    pub fn effect(self) -> &'static str {
        match self {
            Self::HarvestHome => "Word goes round the isles, and houses with room fill four times as fast.",
            Self::CraftsmensFair => "Every trade shows its best work: workshops, farms and mines work a quarter faster.",
            Self::Regatta => "Boats from every shore race off the point. Every people we have met thinks better of us.",
        }
    }

    fn chronicle(self) -> &'static str {
        match self {
            Self::HarvestHome => "Long tables stood in the square until the candles burned down, and some of the guests never went home.",
            Self::CraftsmensFair => "Every trade set up its bench in the square, and the masters worked as if the Crown were watching.",
            Self::Regatta => "Sails of every colour raced off the point, and the prize was handed over in the square.",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FeastState {
    /// The feast going on now.
    #[serde(default)]
    pub kind: Option<FeastKind>,
    /// Seconds the feast has left.
    #[serde(default)]
    pub left: f32,
    /// Seconds before the town is ready for another.
    #[serde(default)]
    pub rest: f32,
    /// How many the realm has held.
    #[serde(default)]
    pub held: u32,
}

/// What a feast takes from the treasury and the stores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeastCost {
    pub gold: i32,
    /// Food of any kind.
    pub food: i32,
    pub ale: i32,
}

impl Simulation {
    pub fn feast_on(&self) -> Option<FeastKind> {
        self.feast.kind.filter(|_| self.feast.left > 0.0)
    }

    pub fn feast_cost(&self) -> FeastCost {
        let people = self.economy.total_population.max(0);
        let order = self.reached_tier_order().max(FEAST_TIER_ORDER) as i32;
        FeastCost {
            gold: ((people * order * 4) / 10 * 10).max(150),
            food: (people / 8).clamp(4, 60),
            ale: if self.registry.resources.contains_key("alcohol") { (people / 12).clamp(2, 40) } else { 0 },
        }
    }

    /// Whether the realm has come far enough to know of feasts at all.
    pub fn knows_feasts(&self) -> bool {
        self.reached_tier_order() >= FEAST_TIER_ORDER
    }

    /// Whether a feast could begin now, and if not, why.
    pub fn can_hold_feast(&self, kind: FeastKind) -> Result<(), String> {
        if !self.knows_feasts() {
            return Err("The founders have no time for feasts yet".into());
        }
        if !self.buildings.iter().any(|b| b.owner_culture_id.is_none() && b.def_id == "marketplace") {
            return Err("A feast needs a Marketplace".into());
        }
        if let Some(on) = self.feast_on() {
            return Err(format!("{} is still going on", on.name()));
        }
        if self.feast.rest > 0.0 {
            return Err(format!("The town is resting. Ready in {} min", (self.feast.rest / 60.0).ceil() as i32));
        }
        if kind == FeastKind::Regatta && !self.cultures.iter().any(|c| c.discovered && !c.defeated) {
            return Err("We have met no one to invite".into());
        }
        let cost = self.feast_cost();
        if self.economy.gold < cost.gold as f32 {
            return Err(format!("Needs {} Gold", crate::chronicle::group_thousands(cost.gold as i64)));
        }
        let food: i32 = self.registry.matching_resources("food").iter().map(|r| self.stockpile.get(&r.id).copied().unwrap_or(0)).sum();
        if food < cost.food {
            return Err(format!("Needs {} food", cost.food));
        }
        if self.stockpile.get("alcohol").copied().unwrap_or(0) < cost.ale {
            return Err(format!("Needs {} {}", cost.ale, self.registry.need_label("alcohol")));
        }
        Ok(())
    }

    pub(crate) fn hold_feast(&mut self, kind: FeastKind) -> Result<(), String> {
        self.can_hold_feast(kind)?;
        let cost = self.feast_cost();
        self.economy.gold -= cost.gold as f32;
        // The fullest larder is emptied first.
        let foods: Vec<String> = self.registry.matching_resources("food").iter().map(|r| r.id.clone()).collect();
        for _ in 0..cost.food {
            let fullest = foods.iter().max_by_key(|id| self.stockpile.get(*id).copied().unwrap_or(0));
            if let Some(n) = fullest.and_then(|id| self.stockpile.get_mut(id)) {
                *n -= 1;
            }
        }
        if let Some(n) = self.stockpile.get_mut("alcohol") {
            *n -= cost.ale;
        }
        self.feast = FeastState { kind: Some(kind), left: FEAST_SECS, rest: 0.0, held: self.feast.held + 1 };
        if kind == FeastKind::Regatta {
            for c in self.cultures.iter_mut().filter(|c| c.discovered && !c.defeated) {
                c.attitude = (c.attitude + REGATTA_ATTITUDE).clamp(0, 100);
            }
        }
        self.chronicle_note(ChronicleKind::Feast, kind.name(), kind.chronicle());
        self.pending_events.push(SimEvent::FeastBegins { kind });
        Ok(())
    }

    pub(crate) fn step_feast(&mut self, dt: f32) {
        if self.feast.left > 0.0 {
            self.feast.left -= dt;
            if self.feast.left <= 0.0 {
                self.feast.left = 0.0;
                self.feast.rest = REST_SECS;
                if let Some(kind) = self.feast.kind.take() {
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: format!("{} is over. The square is being swept.", kind.name()),
                    });
                }
            }
        } else if self.feast.rest > 0.0 {
            self.feast.rest = (self.feast.rest - dt).max(0.0);
        }
    }

    /// How much faster houses fill now.
    pub(crate) fn feast_growth(&self) -> f32 {
        if self.feast_on() == Some(FeastKind::HarvestHome) { HARVEST_GROWTH } else { 1.0 }
    }

    /// How much faster the trades work now.
    pub(crate) fn feast_work(&self) -> f32 {
        if self.feast_on() == Some(FeastKind::CraftsmensFair) { FAIR_WORK } else { 1.0 }
    }
}
