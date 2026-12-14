use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormationKind {
    #[default]
    Box,
    Line,
    Wedge,
    Staggered,
}

impl FormationKind {
    pub fn label(self) -> &'static str {
        match self {
            FormationKind::Box => "Box",
            FormationKind::Line => "Line",
            FormationKind::Wedge => "Wedge",
            FormationKind::Staggered => "Loose",
        }
    }

    /// Returns centered `(dx, dy)` offsets in world tiles for `count` units arranged in this formation.
    pub fn compute_offsets(self, count: usize, spacing: f32) -> Vec<(f32, f32)> {
        if count == 0 {
            return Vec::new();
        }
        if count == 1 {
            return vec![(0.0, 0.0)];
        }
        let mut out = Vec::with_capacity(count);
        match self {
            FormationKind::Box => {
                let cols = (count as f32).sqrt().ceil().max(1.0) as usize;
                let rows = count.div_ceil(cols);
                let y_center = (rows as f32 - 1.0) * 0.5;
                for i in 0..count {
                    let row = i / cols;
                    let col = i % cols;
                    let row_len = if row + 1 == rows {
                        count - row * cols
                    } else {
                        cols
                    };
                    let x_center = (row_len as f32 - 1.0) * 0.5;
                    out.push((
                        (col as f32 - x_center) * spacing,
                        (row as f32 - y_center) * spacing,
                    ));
                }
            }
            FormationKind::Line => {
                let rows = if count <= 5 { 1 } else { 2 };
                let cols = count.div_ceil(rows);
                let y_center = (rows as f32 - 1.0) * 0.5;
                for i in 0..count {
                    let row = i / cols;
                    let col = i % cols;
                    let row_len = if row + 1 == rows {
                        count - row * cols
                    } else {
                        cols
                    };
                    let x_center = (row_len as f32 - 1.0) * 0.5;
                    out.push((
                        (col as f32 - x_center) * spacing,
                        (row as f32 - y_center) * spacing,
                    ));
                }
            }
            FormationKind::Wedge => {
                // Tip of wedge at front, flanks stepping outward and back
                let mut rows_placed = 0usize;
                let mut rank = 0usize;
                while out.len() < count {
                    if rank == 0 {
                        out.push((0.0, 0.0));
                        rows_placed = 1;
                    } else {
                        let y = rank as f32 * spacing * 0.92;
                        let x = rank as f32 * spacing * 0.95;
                        out.push((-x, y));
                        if out.len() < count {
                            out.push((x, y));
                        }
                        rows_placed = rank + 1;
                    }
                    rank += 1;
                }
                let y_shift = (rows_placed as f32 - 1.0) * 0.46 * spacing;
                for p in &mut out {
                    p.1 -= y_shift;
                }
            }
            FormationKind::Staggered => {
                let loose = spacing * 1.32;
                let cols = (count as f32).sqrt().ceil().max(1.0) as usize;
                let rows = count.div_ceil(cols);
                let y_center = (rows as f32 - 1.0) * 0.5;
                for i in 0..count {
                    let row = i / cols;
                    let col = i % cols;
                    let row_len = if row + 1 == rows {
                        count - row * cols
                    } else {
                        cols
                    };
                    let x_center = (row_len as f32 - 1.0) * 0.5;
                    let stagger = if row % 2 == 1 { loose * 0.45 } else { 0.0 };
                    out.push((
                        (col as f32 - x_center) * loose + stagger,
                        (row as f32 - y_center) * loose,
                    ));
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitFaction {
    Player,
    Raider,
    Culture(u32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UnitOrder {
    Idle,
    MoveTo {
        x: f32,
        y: f32,
    },
    GatherTile {
        tile_x: u16,
        tile_y: u16,
        timer: f32,
        returning: bool,
        carried_resource: Option<String>,
        carried_amount: i32,
    },
    FishAt {
        x: f32,
        y: f32,
        timer: f32,
        returning: bool,
        caught: i32,
    },
    BoardShip {
        ship_id: u32,
    },
    DisembarkAt {
        land_x: u16,
        land_y: u16,
    },
    AttackTarget {
        target_unit_id: u32,
    },
    AttackBuilding {
        building_id: u32,
    },
    Patrol {
        ax: f32,
        ay: f32,
        bx: f32,
        by: f32,
        to_b: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitEntity {
    pub id: u32,
    pub profession_id: String,
    pub name: String,
    pub faction: UnitFaction,
    pub is_ship: bool,
    #[serde(default)]
    pub is_flying: bool,
    pub x: f32,
    pub y: f32,
    pub speed: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub attack_damage: i32,
    pub attack_range: f32,
    pub attack_cooldown: f32,
    pub cooldown_timer: f32,
    pub color: [f32; 3],
    pub path: Vec<(f32, f32)>,
    pub order: UnitOrder,
    /// Optional cargo for Trade Ships
    pub ship_cargo: Option<(String, i32)>,
    #[serde(default)]
    pub transport_capacity: u8,
    #[serde(default)]
    pub embarked_units: Vec<UnitEntity>,
    #[serde(default)]
    pub profile: Option<crate::npc::NpcProfile>,
}
