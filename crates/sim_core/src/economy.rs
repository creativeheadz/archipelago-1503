use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectivityWarning {
    /// Building is outside any Marketplace / Coastal Contor territory radius.
    OutsideTerritory,
    /// House has no Marketplace within range.
    NoMarketplaceInRange,
    /// House is within Marketplace range but lacks a Dirt Road connection to a Marketplace.
    NoRoadToMarketplace,
    /// Industry / producer lacks a Dirt Road to a Warehouse / Marketplace (strict roads ON).
    NoRoadToHub,
    /// Industry / producer is completely walled off with no walkable land path to a Warehouse / Marketplace.
    NoPathToHub,
}

impl ConnectivityWarning {
    pub fn short_label(&self) -> &'static str {
        match self {
            ConnectivityWarning::OutsideTerritory => "Outside Market Territory",
            ConnectivityWarning::NoMarketplaceInRange => "No Marketplace in Range",
            ConnectivityWarning::NoRoadToMarketplace => "No Dirt Road to Marketplace",
            ConnectivityWarning::NoRoadToHub => "No Dirt Road to Warehouse / Marketplace",
            ConnectivityWarning::NoPathToHub => "No Path to Warehouse / Marketplace",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            ConnectivityWarning::OutsideTerritory => {
                "Outside Marketplace / Contor radius — build a Marketplace or Contor nearby!"
            }
            ConnectivityWarning::NoMarketplaceInRange => {
                "No Marketplace in range — build a Marketplace nearby & connect Dirt Roads!"
            }
            ConnectivityWarning::NoRoadToMarketplace => {
                "No Dirt Road to Marketplace — connect with Dirt Roads!"
            }
            ConnectivityWarning::NoRoadToHub => {
                "No Dirt Road to Warehouse / Marketplace — connect with Dirt Roads!"
            }
            ConnectivityWarning::NoPathToHub => {
                "Blocked — clear a walkable path to your Warehouse / Marketplace!"
            }
        }
    }

    /// True for territory / missing-marketplace issues (rendered in crimson);
    /// false for missing Dirt Road / path issues (rendered in warning amber).
    pub fn is_territory_issue(&self) -> bool {
        matches!(
            self,
            ConnectivityWarning::OutsideTerritory | ConnectivityWarning::NoMarketplaceInRange
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HouseState {
    pub tier_id: String,
    pub residents: f32,
    pub need_satisfaction: BTreeMap<String, f32>,
    pub services_in_range: Vec<String>,
    pub stalls_in_range: Vec<String>,
    pub missing_for_upgrade: Vec<String>,
    pub market_buy_timer: f32,
    /// How pleasant the street is: the beauty of the ornaments in reach, up to MAX_BEAUTY.
    #[serde(default)]
    pub beauty: f32,
}

/// A street can be no pleasanter than this, however many ornaments stand in reach.
pub const MAX_BEAUTY: f32 = 1.0;
/// Taxes a house at full beauty pays on top of its usual dues.
pub const BEAUTY_TAX_BONUS: f32 = 0.15;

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
    #[serde(default = "default_true")]
    pub road_connected_to_marketplace: bool,
    #[serde(default = "default_true")]
    pub road_connected_to_hub: bool,
    #[serde(default)]
    pub connectivity_warning: Option<ConnectivityWarning>,
    pub work_progress: f32,
    pub speed_multiplier: f32,
    pub output_buffer: BTreeMap<String, i32>,
    pub behavior_cooldown: f32,
    pub house: Option<HouseState>,
    pub train_queue: Vec<(String, f32)>,
    #[serde(default)]
    pub rally_point: Option<(f32, f32)>,
    #[serde(default)]
    pub owner_culture_id: Option<u32>,
    /// Simulation time at which this building last took damage (0 = never).
    #[serde(default)]
    pub last_damage_time: f32,
    /// Seconds of fire left in the building (0 when it is not burning).
    #[serde(default)]
    pub burning: f32,
    /// Seconds of fever left in the household (0 when it is well).
    #[serde(default)]
    pub fever: f32,
    /// Simulation time at which the household was last sick (0 = never).
    #[serde(default)]
    pub fever_since: f32,
    /// For a monument raised in stages: how many stages are finished.
    #[serde(default)]
    pub stage: u8,
    /// Seconds of work left on the stage the masons are raising (0 when none is in hand).
    #[serde(default)]
    pub raising: f32,
}

impl BuildingEntity {
    /// Remaining hit points as a 0..1 share of the maximum.
    pub fn hp_ratio(&self) -> f32 {
        if self.max_hp <= 0 {
            1.0
        } else {
            (self.hp as f32 / self.max_hp as f32).clamp(0.0, 1.0)
        }
    }

    /// Shortest distance from a world position to this building's footprint (0 when inside it).
    pub fn distance_to_footprint(&self, x: f32, y: f32) -> f32 {
        let x0 = self.tile_x as f32;
        let y0 = self.tile_y as f32;
        let x1 = x0 + self.width as f32;
        let y1 = y0 + self.height as f32;
        let dx = (x0 - x).max(0.0).max(x - x1);
        let dy = (y0 - y).max(0.0).max(y - y1);
        (dx * dx + dy * dy).sqrt()
    }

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

    /// Returns all 4-adjacent walkable land tiles around the footprint (road tiles first).
    pub fn adjacent_open_tiles(&self, map: &crate::world::WorldMap) -> Vec<(u16, u16)> {
        let mut roads = Vec::new();
        let mut plain = Vec::new();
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
                    if t.has_road {
                        roads.push((x, y));
                    } else {
                        plain.push((x, y));
                    }
                }
            }
        }
        roads.extend(plain);
        roads
    }

    /// Returns all 4-adjacent tiles that have a Dirt Road built on them.
    pub fn adjacent_road_tiles(&self, map: &crate::world::WorldMap) -> Vec<(u16, u16)> {
        self.adjacent_open_tiles(map)
            .into_iter()
            .filter(|&(x, y)| map.get(x, y).has_road)
            .collect()
    }

    /// True if two buildings touch along a 4-adjacent border edge (distance 0 between footprints).
    pub fn is_adjacent_to(&self, other: &BuildingEntity) -> bool {
        let ax0 = self.tile_x as i32;
        let ay0 = self.tile_y as i32;
        let ax1 = ax0 + self.width as i32 - 1;
        let ay1 = ay0 + self.height as i32 - 1;
        let bx0 = other.tile_x as i32;
        let by0 = other.tile_y as i32;
        let bx1 = bx0 + other.width as i32 - 1;
        let by1 = by0 + other.height as i32 - 1;

        let dx = if ax1 < bx0 {
            bx0 - ax1
        } else if bx1 < ax0 {
            ax0 - bx1
        } else {
            0
        };
        let dy = if ay1 < by0 {
            by0 - ay1
        } else if by1 < ay0 {
            ay0 - by1
        } else {
            0
        };
        dx + dy <= 1
    }

    /// Finds an adjacent walkable land tile (preferring a road) outside the building's footprint.
    pub fn access_tile(&self, map: &crate::world::WorldMap) -> (u16, u16) {
        self.adjacent_open_tiles(map)
            .into_iter()
            .next()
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
