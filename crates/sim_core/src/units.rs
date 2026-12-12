use serde::{Deserialize, Serialize};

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
