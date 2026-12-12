use crate::world::WorldMap;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorKind {
    MarketCart,
    Harvester,
    Shopper,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActorTask {
    Idle,
    CartToProducer {
        producer_id: u32,
    },
    CartReturnHome {
        home_id: u32,
        resource: String,
        amount: i32,
    },
    HarvesterGoToNode {
        node_x: u16,
        node_y: u16,
        resource: String,
    },
    HarvesterWorking {
        node_x: u16,
        node_y: u16,
        resource: String,
        timer: f32,
    },
    HarvesterReturnHome {
        home_id: u32,
        resource: String,
        amount: i32,
    },
    ShopperToStall {
        stall_id: u32,
        house_id: u32,
    },
    ShopperReturnHome {
        house_id: u32,
    },
    FreewillStroll {
        target_x: u16,
        target_y: u16,
        linger_timer: f32,
        arriving: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WuselActor {
    pub id: u32,
    pub kind: ActorKind,
    pub profession_id: String,
    pub home_building_id: u32,
    pub x: f32,
    pub y: f32,
    pub speed: f32,
    pub color: [f32; 3],
    pub carrying_resource: Option<String>,
    pub carrying_amount: i32,
    pub path: Vec<(f32, f32)>,
    pub task: ActorTask,
    pub idle_timer: f32,
    #[serde(default)]
    pub profile: Option<crate::npc::NpcProfile>,
}

#[derive(Copy, Clone, PartialEq)]
struct Node {
    cost: f32,
    x: u16,
    y: u16,
}

impl Eq for Node {}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A* land pathfinding that strongly prefers Dirt Roads (1.0) over open grass (3.2) and forest (4.5).
pub fn find_land_path(
    map: &WorldMap,
    start: (u16, u16),
    goal: (u16, u16),
    allow_goal_building: bool,
) -> Option<Vec<(f32, f32)>> {
    if !map.in_bounds(start.0 as i32, start.1 as i32)
        || !map.in_bounds(goal.0 as i32, goal.1 as i32)
    {
        return None;
    }
    if start == goal {
        return Some(vec![(goal.0 as f32 + 0.5, goal.1 as f32 + 0.5)]);
    }

    let start_building = map.get(start.0, start.1).building_id;
    let mut dist: HashMap<(u16, u16), f32> = HashMap::new();
    let mut prev: HashMap<(u16, u16), (u16, u16)> = HashMap::new();
    let mut heap = BinaryHeap::new();

    dist.insert(start, 0.0);
    heap.push(Node {
        cost: 0.0,
        x: start.0,
        y: start.1,
    });

    let mut iterations = 0usize;
    while let Some(Node { cost: _, x, y }) = heap.pop() {
        iterations += 1;
        if iterations > 4500 {
            break;
        }
        if (x, y) == goal {
            let mut path = Vec::new();
            let mut cur = goal;
            while cur != start {
                path.push((cur.0 as f32 + 0.5, cur.1 as f32 + 0.5));
                if let Some(&p) = prev.get(&cur) {
                    cur = p;
                } else {
                    break;
                }
            }
            path.reverse();
            return Some(path);
        }

        let current_g = *dist.get(&(x, y)).unwrap_or(&f32::MAX);
        for (nx, ny) in map.neighbors4(x, y) {
            let tile = map.get(nx, ny);
            if !tile.terrain.is_walkable_land() {
                continue;
            }
            // Walk around buildings unless it's the goal/start tile, a road, or exiting start building
            if tile.building_id.is_some()
                && !tile.has_road
                && (nx, ny) != start
                && tile.building_id != start_building
                && (!allow_goal_building || (nx, ny) != goal)
            {
                continue;
            }
            let cur_elev = map.get(x, y).elevation;
            let slope_pen = (tile.elevation - cur_elev).max(0.0) * 8.0;
            let step_cost = if tile.has_road {
                1.0 + slope_pen * 0.25
            } else if matches!(tile.terrain, crate::world::TerrainKind::Forest) {
                9.5 + slope_pen
            } else if matches!(tile.terrain, crate::world::TerrainKind::Sand) {
                6.8 + slope_pen
            } else {
                5.5 + slope_pen
            };
            let next_g = current_g + step_cost;
            if next_g < *dist.get(&(nx, ny)).unwrap_or(&f32::MAX) {
                dist.insert((nx, ny), next_g);
                prev.insert((nx, ny), (x, y));
                let h = ((nx as f32 - goal.0 as f32).abs() + (ny as f32 - goal.1 as f32).abs())
                    * 1.0;
                heap.push(Node {
                    cost: next_g + h,
                    x: nx,
                    y: ny,
                });
            }
        }
    }
    None
}

/// Multi-goal land A* that reaches ANY valid goal tile around a building (avoids pinched-off single-side deadlocks).
pub fn find_land_path_to_any(
    map: &WorldMap,
    start: (u16, u16),
    goals: &[(u16, u16)],
) -> Option<Vec<(f32, f32)>> {
    if goals.is_empty() || !map.in_bounds(start.0 as i32, start.1 as i32) {
        return None;
    }
    let goal_set: std::collections::HashSet<(u16, u16)> = goals
        .iter()
        .copied()
        .filter(|&(gx, gy)| map.in_bounds(gx as i32, gy as i32))
        .collect();
    if goal_set.is_empty() {
        return None;
    }
    if goal_set.contains(&start) {
        return Some(vec![(start.0 as f32 + 0.5, start.1 as f32 + 0.5)]);
    }

    let start_building = map.get(start.0, start.1).building_id;
    let mut dist: HashMap<(u16, u16), f32> = HashMap::new();
    let mut prev: HashMap<(u16, u16), (u16, u16)> = HashMap::new();
    let mut heap = BinaryHeap::new();

    dist.insert(start, 0.0);
    heap.push(Node {
        cost: 0.0,
        x: start.0,
        y: start.1,
    });

    let min_h = |x: u16, y: u16| -> f32 {
        goals
            .iter()
            .map(|&(gx, gy)| (x as f32 - gx as f32).abs() + (y as f32 - gy as f32).abs())
            .fold(f32::MAX, f32::min)
    };

    let mut iterations = 0usize;
    while let Some(Node { x, y, .. }) = heap.pop() {
        iterations += 1;
        if iterations > 6500 {
            break;
        }
        if goal_set.contains(&(x, y)) {
            let mut path = Vec::new();
            let mut cur = (x, y);
            while cur != start {
                path.push((cur.0 as f32 + 0.5, cur.1 as f32 + 0.5));
                if let Some(&p) = prev.get(&cur) {
                    cur = p;
                } else {
                    break;
                }
            }
            path.reverse();
            return Some(path);
        }

        let current_g = *dist.get(&(x, y)).unwrap_or(&f32::MAX);
        let cur_elev = map.get(x, y).elevation;
        for (nx, ny) in map.neighbors4(x, y) {
            let tile = map.get(nx, ny);
            if !tile.terrain.is_walkable_land() {
                continue;
            }
            if tile.building_id.is_some()
                && !tile.has_road
                && (nx, ny) != start
                && tile.building_id != start_building
                && !goal_set.contains(&(nx, ny))
            {
                continue;
            }
            let slope_pen = (tile.elevation - cur_elev).max(0.0) * 8.0;
            let step_cost = if tile.has_road {
                1.0 + slope_pen * 0.25
            } else if matches!(tile.terrain, crate::world::TerrainKind::Forest) {
                9.5 + slope_pen
            } else if matches!(tile.terrain, crate::world::TerrainKind::Sand) {
                6.8 + slope_pen
            } else {
                5.5 + slope_pen
            };
            let next_g = current_g + step_cost;
            if next_g < *dist.get(&(nx, ny)).unwrap_or(&f32::MAX) {
                dist.insert((nx, ny), next_g);
                prev.insert((nx, ny), (x, y));
                heap.push(Node {
                    cost: next_g + min_h(nx, ny),
                    x: nx,
                    y: ny,
                });
            }
        }
    }
    None
}

/// Strict road-only multi-source / multi-goal A* for wheeled Market Carts!
/// Carts only travel along connected Dirt Roads (never cutting off-road across grass, forest, or water).
pub fn find_road_path_multi(
    map: &WorldMap,
    starts: &[(u16, u16)],
    goals: &[(u16, u16)],
) -> Option<Vec<(f32, f32)>> {
    let valid_starts: Vec<(u16, u16)> = starts
        .iter()
        .copied()
        .filter(|&(x, y)| map.in_bounds(x as i32, y as i32) && map.get(x, y).has_road)
        .collect();
    let goal_set: std::collections::HashSet<(u16, u16)> = goals
        .iter()
        .copied()
        .filter(|&(x, y)| map.in_bounds(x as i32, y as i32) && map.get(x, y).has_road)
        .collect();
    if valid_starts.is_empty() || goal_set.is_empty() {
        return None;
    }

    let mut dist: HashMap<(u16, u16), f32> = HashMap::new();
    let mut prev: HashMap<(u16, u16), (u16, u16)> = HashMap::new();
    let mut heap = BinaryHeap::new();

    let min_h = |x: u16, y: u16| -> f32 {
        goals
            .iter()
            .map(|&(gx, gy)| (x as f32 - gx as f32).abs() + (y as f32 - gy as f32).abs())
            .fold(f32::MAX, f32::min)
    };

    for &s in &valid_starts {
        if goal_set.contains(&s) {
            return Some(vec![(s.0 as f32 + 0.5, s.1 as f32 + 0.5)]);
        }
        dist.insert(s, 0.0);
        heap.push(Node {
            cost: min_h(s.0, s.1),
            x: s.0,
            y: s.1,
        });
    }

    let start_set: std::collections::HashSet<(u16, u16)> = valid_starts.into_iter().collect();
    let mut iterations = 0usize;
    while let Some(Node { x, y, .. }) = heap.pop() {
        iterations += 1;
        if iterations > 6500 {
            break;
        }
        if goal_set.contains(&(x, y)) {
            let mut path = Vec::new();
            let mut cur = (x, y);
            while !start_set.contains(&cur) {
                path.push((cur.0 as f32 + 0.5, cur.1 as f32 + 0.5));
                if let Some(&p) = prev.get(&cur) {
                    cur = p;
                } else {
                    break;
                }
            }
            path.push((cur.0 as f32 + 0.5, cur.1 as f32 + 0.5));
            path.reverse();
            return Some(path);
        }

        let current_g = *dist.get(&(x, y)).unwrap_or(&f32::MAX);
        for (nx, ny) in map.neighbors4(x, y) {
            let tile = map.get(nx, ny);
            if !tile.has_road || !tile.terrain.is_walkable_land() {
                continue;
            }
            let next_g = current_g + 1.0;
            if next_g < *dist.get(&(nx, ny)).unwrap_or(&f32::MAX) {
                dist.insert((nx, ny), next_g);
                prev.insert((nx, ny), (x, y));
                heap.push(Node {
                    cost: next_g + min_h(nx, ny),
                    x: nx,
                    y: ny,
                });
            }
        }
    }
    None
}

/// Water A* pathfinding for Trade Ships across the archipelago.
pub fn find_water_path(
    map: &WorldMap,
    start: (u16, u16),
    goal: (u16, u16),
) -> Option<Vec<(f32, f32)>> {
    if !map.in_bounds(start.0 as i32, start.1 as i32)
        || !map.in_bounds(goal.0 as i32, goal.1 as i32)
    {
        return None;
    }
    if !map.get(goal.0, goal.1).terrain.is_water() {
        return None;
    }
    let mut dist: HashMap<(u16, u16), f32> = HashMap::new();
    let mut prev: HashMap<(u16, u16), (u16, u16)> = HashMap::new();
    let mut heap = BinaryHeap::new();
    dist.insert(start, 0.0);
    heap.push(Node {
        cost: 0.0,
        x: start.0,
        y: start.1,
    });

    let mut iterations = 0usize;
    while let Some(Node { x, y, .. }) = heap.pop() {
        iterations += 1;
        if iterations > 65000 {
            break;
        }
        if (x, y) == goal {
            let mut path = Vec::new();
            let mut cur = goal;
            while cur != start {
                path.push((cur.0 as f32 + 0.5, cur.1 as f32 + 0.5));
                if let Some(&p) = prev.get(&cur) {
                    cur = p;
                } else {
                    break;
                }
            }
            path.reverse();
            return Some(path);
        }
        let current_g = *dist.get(&(x, y)).unwrap_or(&f32::MAX);
        for (nx, ny) in map.neighbors4(x, y) {
            if !map.get(nx, ny).terrain.is_water() {
                continue;
            }
            let next_g = current_g + 1.0;
            if next_g < *dist.get(&(nx, ny)).unwrap_or(&f32::MAX) {
                dist.insert((nx, ny), next_g);
                prev.insert((nx, ny), (x, y));
                let h = (nx as f32 - goal.0 as f32).abs() + (ny as f32 - goal.1 as f32).abs();
                heap.push(Node {
                    cost: next_g + h,
                    x: nx,
                    y: ny,
                });
            }
        }
    }
    None
}
