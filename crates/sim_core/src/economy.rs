use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HouseState {
    pub tier_id: String,
    pub residents: f32,
    pub need_satisfaction: BTreeMap<String, f32>,
    pub services_in_range: Vec<String>,
    pub stalls_in_range: Vec<String>,
    pub missing_for_upgrade: Vec<String>,
    pub market_buy_timer: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildingEntity {
    pub id: u32,
    pub def_id: String,
    pub tile_x: u16,
    pub tile_y: u16,
    pub width: u8,
    pub height: u8,
    pub island_id: u16,
    pub hp: i32,
    pub max_hp: i32,
    pub paused: bool,
    pub connected_to_market: bool,
    pub work_progress: f32,
    pub speed_multiplier: f32,
    pub output_buffer: BTreeMap<String, i32>,
    pub behavior_cooldown: f32,
    pub house: Option<HouseState>,
    pub train_queue: Vec<(String, f32)>,
}

impl BuildingEntity {
    pub fn center(&self) -> (f32, f32) {
        (
            self.tile_x as f32 + self.width as f32 * 0.5,
            self.tile_y as f32 + self.height as f32 * 0.5,
        )
    }

    pub fn entry_tile(&self) -> (u16, u16) {
        (
            self.tile_x + (self.width as u16 / 2),
            self.tile_y + self.height as u16 - 1,
        )
    }

    /// Finds an adjacent walkable land tile (preferring a road) outside the building's footprint.
    pub fn access_tile(&self, map: &crate::world::WorldMap) -> (u16, u16) {
        let mut best: Option<(i32, u16, u16)> = None;
        let x0 = self.tile_x.saturating_sub(1);
        let y0 = self.tile_y.saturating_sub(1);
        let x1 = (self.tile_x + self.width as u16).min(map.width - 1);
        let y1 = (self.tile_y + self.height as u16).min(map.height - 1);

        for y in y0..=y1 {
            for x in x0..=x1 {
                let inside = x >= self.tile_x
                    && x < self.tile_x + self.width as u16
                    && y >= self.tile_y
                    && y < self.tile_y + self.height as u16;
                if inside {
                    continue;
                }
                // Must be 4-adjacent to footprint
                let dx_dist = if x < self.tile_x {
                    self.tile_x - x
                } else if x >= self.tile_x + self.width as u16 {
                    x - (self.tile_x + self.width as u16 - 1)
                } else {
                    0
                };
                let dy_dist = if y < self.tile_y {
                    self.tile_y - y
                } else if y >= self.tile_y + self.height as u16 {
                    y - (self.tile_y + self.height as u16 - 1)
                } else {
                    0
                };
                if dx_dist + dy_dist != 1 {
                    continue;
                }
                let t = map.get(x, y);
                if t.terrain.is_walkable_land() && t.building_id.is_none() {
                    let score = if t.has_road { 0 } else { 1 };
                    if best.map_or(true, |(bs, _, _)| score < bs) {
                        best = Some((score, x, y));
                    }
                }
            }
        }
        best.map(|(_, x, y)| (x, y))
            .unwrap_or_else(|| self.entry_tile())
    }

    pub fn total_buffered_output(&self) -> i32 {
        self.output_buffer.values().sum()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveResearch {
    pub tech_id: String,
    pub progress_seconds: f32,
    pub total_seconds: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EconomyStats {
    pub gold: f32,
    pub net_gold_per_min: f32,
    pub tax_gold_per_min: f32,
    pub stall_gold_per_min: f32,
    pub upkeep_gold_per_min: f32,
    pub total_population: i32,
    pub pop_by_tier: BTreeMap<String, i32>,
    pub highest_tier_order: u32,
    pub highest_tier_id: String,
    pub researched_techs: HashSet<String>,
    pub active_research: Option<ActiveResearch>,
    /// Running rolling tracker for market stall sales in the last 15s
    pub recent_stall_gold: f32,
    pub stall_window_timer: f32,
}
