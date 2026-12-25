//! Requests from the neighbours: now and then a people we have met is short of something the realm
//! makes, and asks. Sending it pays well and warms them; letting it pass costs nothing.

use crate::chronicle::ChronicleKind;
use crate::diplomacy::{AiCulture, DiplomaticRelation};
use crate::plugin::SimEvent;
use crate::registry::ResourceCategory;
use crate::sim::Simulation;
use serde::{Deserialize, Serialize};

/// How long a people waits for an answer.
pub const REQUEST_SECS: f32 = 300.0;
/// Quiet time between one request and the next.
const PAUSE_SECS: f32 = 200.0;
/// The first request comes this soon after there is someone to ask.
const FIRST_SECS: f32 = 45.0;
/// What a request answered adds to their attitude.
pub const REQUEST_ATTITUDE: i32 = 10;

const FOOD_REASONS: [&str; 3] = [
    "The nets came up empty all month.",
    "A wet autumn has spoiled our larders.",
    "Two ships' crews are wintering with us, and they eat like four.",
];
const HOUSEHOLD_REASONS: [&str; 3] = [
    "There is a wedding in the spring, and half the isles are invited.",
    "Our own workshop burned down in the night.",
    "The market stalls have stood empty since the last storm.",
];
const BUILDING_REASONS: [&str; 3] = [
    "The storm took the roof off our meeting hall.",
    "We are building a new quay, and the work has stopped.",
    "The spring flood carried our bridge away.",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeighbourRequest {
    pub culture_id: u32,
    pub good: String,
    pub amount: i32,
    /// What they pay for the lot.
    pub gold: i32,
    /// Why they ask, in their own words.
    pub reason: String,
    /// Seconds until they look elsewhere.
    pub left: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestState {
    #[serde(default)]
    pub open: Option<NeighbourRequest>,
    /// Seconds until someone asks again.
    #[serde(default)]
    pub wait: f32,
    /// How many have been made, and how many the realm has answered.
    #[serde(default)]
    pub made: u32,
    #[serde(default)]
    pub answered: u32,
}

impl Default for RequestState {
    fn default() -> Self {
        Self { open: None, wait: FIRST_SECS, made: 0, answered: 0 }
    }
}

fn may_ask(c: &AiCulture) -> bool {
    c.discovered && !c.defeated && !c.capitulated && c.relation != DiplomaticRelation::War
}

impl Simulation {
    /// The request waiting for an answer, if any.
    pub fn open_request(&self) -> Option<&NeighbourRequest> {
        self.requests.open.as_ref()
    }

    /// Whether the realm could send what was asked for now, and if not, why.
    pub fn can_answer_request(&self) -> Result<(), String> {
        let r = self.open_request().ok_or_else(|| "Nobody is asking for anything".to_string())?;
        let have = self.stockpile.get(&r.good).copied().unwrap_or(0);
        if have < r.amount {
            return Err(format!("We have {} of the {}", have, r.amount));
        }
        Ok(())
    }

    pub(crate) fn answer_request(&mut self) -> Result<(), String> {
        self.can_answer_request()?;
        let Some(r) = self.requests.open.take() else {
            return Err("Nobody is asking for anything".into());
        };
        if let Some(n) = self.stockpile.get_mut(&r.good) {
            *n -= r.amount;
        }
        self.economy.gold += r.gold as f32;
        self.requests.wait = PAUSE_SECS;
        self.requests.answered += 1;
        let good = self.registry.need_label(&r.good);
        if let Some(c) = self.cultures.iter_mut().find(|c| c.id == r.culture_id) {
            c.attitude = (c.attitude + REQUEST_ATTITUDE).clamp(0, 100);
            c.treasury = (c.treasury - r.gold as f32).max(0.0);
            let (name, leader) = (c.name.clone(), c.leader_name.clone());
            self.chronicle_note(
                ChronicleKind::Neighbours,
                "A Good Turn",
                format!("\"{}\" So wrote {}, and the realm sent {} {} to the {}.", r.reason, leader, r.amount, good, name),
            );
            self.pending_events.push(SimEvent::BannerNotice {
                text: format!("{} sends thanks, and {} gold.", leader, crate::chronicle::group_thousands(r.gold as i64)),
            });
        }
        Ok(())
    }

    pub(crate) fn step_requests(&mut self, dt: f32) {
        if let Some(r) = &mut self.requests.open {
            r.left -= dt;
            let (id, over) = (r.culture_id, r.left <= 0.0);
            let asker = self.cultures.iter().find(|c| c.id == id && may_ask(c)).map(|c| c.name.clone());
            if over || asker.is_none() {
                self.requests.open = None;
                self.requests.wait = PAUSE_SECS;
                if let Some(name) = asker {
                    self.pending_events.push(SimEvent::BannerNotice {
                        text: format!("The {} found what they needed elsewhere.", name),
                    });
                }
            }
            return;
        }
        if !self.cultures.iter().any(may_ask) {
            return;
        }
        self.requests.wait -= dt;
        if self.requests.wait <= 0.0 {
            // Nothing to ask for yet: they look again in a while.
            self.requests.wait = FIRST_SECS;
            if let Some(r) = self.draw_request() {
                self.requests.made += 1;
                self.pending_events.push(SimEvent::NeighbourAsks { culture_id: r.culture_id });
                self.requests.open = Some(r);
            }
        }
    }

    fn draw_request(&self) -> Option<NeighbourRequest> {
        let dice = |salt: u64| {
            let mut h = self.seed ^ (self.requests.made as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
            h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            (h ^ (h >> 31)) as usize
        };
        let askers: Vec<&AiCulture> = self.cultures.iter().filter(|c| may_ask(c)).collect();
        let c = *askers.get(dice(1) % askers.len().max(1))?;
        let goods = self.goods_to_ask_for(c);
        let good = if goods.contains(&c.desired_import) && dice(2) % 3 == 0 {
            c.desired_import.clone()
        } else {
            goods.get(dice(3) % goods.len().max(1))?.clone()
        };
        let def = self.registry.resources.get(&good)?;
        let price = def.market_price.max(1);
        // A bigger town is asked for more, in fives.
        let worth = (200 + self.economy.total_population * 2).clamp(200, 1200);
        let amount = ((worth / price + 2) / 5 * 5).clamp(5, 40);
        let reasons = match def.category {
            ResourceCategory::Food => FOOD_REASONS,
            ResourceCategory::Consumer => HOUSEHOLD_REASONS,
            _ => BUILDING_REASONS,
        };
        Some(NeighbourRequest {
            culture_id: c.id,
            good,
            amount,
            // Well above what the Contor pays, and below what it charges, so that nobody can buy
            // the goods at the quay and send them on at a profit.
            gold: price * amount * 3 / 2,
            reason: reasons[dice(4) % reasons.len()].to_string(),
            left: REQUEST_SECS,
        })
    }

    /// What this people could ask for: goods the realm makes that somebody eats, wears or builds
    /// with, and that they do not sell themselves.
    fn goods_to_ask_for(&self, c: &AiCulture) -> Vec<String> {
        let made: std::collections::BTreeSet<&String> = self
            .buildings
            .iter()
            .filter(|b| b.owner_culture_id.is_none())
            .filter_map(|b| self.registry.buildings.get(&b.def_id))
            .flat_map(|d| d.outputs.keys())
            .collect();
        made.into_iter()
            .filter(|id| **id != c.specialty_export)
            .filter(|id| {
                self.registry.resources.get(*id).is_some_and(|r| {
                    matches!(r.category, ResourceCategory::Food | ResourceCategory::Consumer)
                        || self.registry.buildings.values().any(|b| b.resource_cost.contains_key(*id))
                })
            })
            .cloned()
            .collect()
    }
}
