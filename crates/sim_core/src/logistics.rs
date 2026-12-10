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
            let step_cost = if tile.has_road {
                1.0
            } else if matches!(tile.terrain, crate::world::TerrainKind::Forest) {
                4.2
            } else {
                3.0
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
        if iterations > 6000 {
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
