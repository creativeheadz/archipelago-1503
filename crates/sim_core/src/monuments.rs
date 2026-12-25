//! Monuments raised in stages, such as the Cathedral.
//!
//! Placing a monument lays out the site and pays for its first stage; the masons begin at once.
//! When a stage is finished the player pays for the next one from the inspector
//! (`SimCommand::RaiseStage`), and the masons put up scaffolding again. A monument gives its
//! services only once every stage is finished. Its beauty grows with each stage.

use crate::chronicle::ChronicleKind;
use crate::economy::BuildingEntity;
use crate::plugin::SimEvent;
use crate::registry::BuildingDef;
use crate::sim::Simulation;

/// How many of a monument's stages are finished, out of how many (0 of 0 for other buildings).
pub fn stage_progress(b: &BuildingEntity, def: &BuildingDef) -> (usize, usize) {
    let total = def.stages.len();
    ((b.stage as usize).min(total), total)
}

/// Whether a building is whole: an ordinary building always, a monument once its last stage is done.
pub fn is_finished(b: &BuildingEntity, def: &BuildingDef) -> bool {
    def.stages.is_empty() || b.stage as usize >= def.stages.len()
}

impl Simulation {
    /// Whether the next stage of this monument can be begun now: `Ok(stage index)` or the reason not.
    pub fn next_stage(&self, building_id: u32) -> Result<usize, String> {
        let b = self
            .buildings
            .iter()
            .find(|b| b.id == building_id && b.owner_culture_id.is_none())
            .ok_or_else(|| "No such building".to_string())?;
        let def = self
            .registry
            .buildings
            .get(&b.def_id)
            .ok_or_else(|| "Unknown building".to_string())?;
        let idx = b.stage as usize;
        if def.stages.is_empty() {
            return Err("It is not built in stages".into());
        }
        if idx >= def.stages.len() {
            return Err("Every stage is finished".into());
        }
        if b.raising > 0.0 {
            return Err(format!("The masons are still at work on {}", def.stages[idx].name.to_lowercase()));
        }
        let st = &def.stages[idx];
        if let Some(tier) = &st.unlock_tier {
            if self.economy.highest_tier_order < self.registry.tier_rank(tier) {
                let name = self.registry.tiers.get(tier).map(|t| t.name.as_str()).unwrap_or(tier);
                return Err(format!("Needs {} in the realm", name));
            }
        }
        if self.economy.gold < st.gold_cost as f32 {
            return Err(format!("Need {} Gold", st.gold_cost));
        }
        for (res, &need) in &st.resource_cost {
            if *self.stockpile.get(res).unwrap_or(&0) < need {
                let name = self.registry.resources.get(res).map(|r| r.name.as_str()).unwrap_or(res);
                return Err(format!("Need {} {}", need, name));
            }
        }
        Ok(idx)
    }

    /// Pays for the next stage of a monument and sets the masons to work on it.
    pub fn raise_stage(&mut self, building_id: u32) -> Result<(), String> {
        let idx = self.next_stage(building_id)?;
        let Some(bi) = self.buildings.iter().position(|b| b.id == building_id) else {
            return Err("No such building".into());
        };
        let def = self.registry.buildings.get(&self.buildings[bi].def_id).cloned().unwrap();
        let st = &def.stages[idx];
        self.economy.gold -= st.gold_cost as f32;
        for (res, amt) in &st.resource_cost {
            *self.stockpile.entry(res.clone()).or_insert(0) -= *amt;
        }
        self.buildings[bi].raising = st.seconds.max(1.0);
        self.pending_events.push(SimEvent::BannerNotice {
            text: format!("The masons begin work on the {}: {}.", def.name, st.name.to_lowercase()),
        });
        Ok(())
    }

    /// The masons' work: counts down each stage in hand and finishes it.
    pub(crate) fn step_stages(&mut self, dt: f32) {
        for bi in 0..self.buildings.len() {
            if self.buildings[bi].raising <= 0.0 {
                continue;
            }
            // A burning or paused site waits.
            if self.buildings[bi].paused || self.buildings[bi].burning > 0.0 {
                continue;
            }
            self.buildings[bi].raising -= dt;
            if self.buildings[bi].raising > 0.0 {
                continue;
            }
            self.buildings[bi].raising = 0.0;
            let Some(def) = self.registry.buildings.get(&self.buildings[bi].def_id).cloned() else {
                continue;
            };
            let done = self.buildings[bi].stage as usize;
            if done >= def.stages.len() {
                continue;
            }
            self.buildings[bi].stage += 1;
            let finished = self.buildings[bi].stage as usize >= def.stages.len();
            let (x, y) = self.buildings[bi].center();
            if self.buildings[bi].owner_culture_id.is_some() {
                continue;
            }
            self.pending_events.push(SimEvent::StageRaised { x, y, finished });
            let stage_name = def.stages[done].name.to_lowercase();
            if finished {
                self.pending_events.push(SimEvent::BannerNotice {
                    text: format!(
                        "The {} is finished. Its bells ring out over the town, and every street in reach is the finer for it.",
                        def.name
                    ),
                });
                self.chronicle_note(
                    ChronicleKind::Monument,
                    format!("The {} Finished", def.name),
                    format!(
                        "The masons took down the last scaffolding from {}, and the whole town came to hear the bells.",
                        stage_name
                    ),
                );
            } else {
                let next = &def.stages[done + 1];
                self.pending_events.push(SimEvent::BannerNotice {
                    text: format!(
                        "The masons have finished work on the {}: {}. Next, {}.",
                        def.name,
                        stage_name,
                        next.name.to_lowercase()
                    ),
                });
                if done == 0 {
                    self.chronicle_note(
                        ChronicleKind::Monument,
                        format!("The {} Begun", def.name),
                        format!("The foundation stone of the {} was laid, and a crypt dug beneath it.", def.name),
                    );
                }
            }
        }
    }

    /// The most stages finished on any of the player's buildings of this kind.
    pub fn monument_stages(&self, def_id: &str) -> (usize, usize) {
        let total = self.registry.buildings.get(def_id).map(|d| d.stages.len()).unwrap_or(0);
        let done = self
            .buildings
            .iter()
            .filter(|b| b.owner_culture_id.is_none() && b.def_id == def_id)
            .map(|b| b.stage as usize)
            .max()
            .unwrap_or(0);
        (done.min(total), total)
    }
}
