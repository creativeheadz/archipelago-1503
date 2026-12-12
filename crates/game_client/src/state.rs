use bevy::prelude::*;
use sim_core::{BuildingCategory, MapSizePreset, Simulation};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Resource)]
pub struct GameSim {
    pub sim: Simulation,
    pub packs_dir: PathBuf,
    pub assets_dir: PathBuf,
    pub enabled_pack_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolMode {
    Select,
    Build(String),
    Demolish,
}

#[derive(Debug, Clone)]
pub struct FloatingPopup {
    pub world_x: f32,
    pub world_y: f32,
    pub text: String,
    pub color: [f32; 3],
    pub age: f32,
    pub duration: f32,
}

#[derive(Debug, Clone)]
pub struct ProjectileFx {
    pub from: Vec3,
    pub to: Vec3,
    pub color: Color,
    pub age: f32,
    pub duration: f32,
}

#[derive(Resource)]
pub struct UiState {
    pub tool: ToolMode,
    pub build_category: BuildingCategory,
    pub hovered_tile: Option<(u16, u16)>,
    pub selected_building_id: Option<u32>,
    pub selected_actor_id: Option<u32>,
    pub selected_unit_ids: HashSet<u32>,
    pub drag_select_start: Option<Vec2>,
    pub drag_select_current: Option<Vec2>,
    pub show_packs_modal: bool,
    pub show_updater_modal: bool,
    pub show_game_menu: bool,
    pub show_full_stockpile: bool,
    pub show_tech_panel: bool,
    pub show_trade_panel: bool,
    pub show_npc_panel: bool,
    pub show_audio_panel: bool,
    pub show_diplomacy_panel: bool,
    pub resource_guide_id: Option<String>,
    pub space_pan_active: bool,
    pub new_map_size: MapSizePreset,
    pub pending_pack_selection: HashSet<String>,
    pub status_banner: Option<(String, f32)>,
    pub popups: Vec<FloatingPopup>,
    pub projectiles: Vec<ProjectileFx>,
    pub pointer_over_ui: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            tool: ToolMode::Select,
            build_category: BuildingCategory::Infrastructure,
            hovered_tile: None,
            selected_building_id: None,
            selected_actor_id: None,
            selected_unit_ids: HashSet::new(),
            drag_select_start: None,
            drag_select_current: None,
            show_packs_modal: false,
            show_updater_modal: false,
            show_game_menu: false,
            show_full_stockpile: false,
            show_tech_panel: false,
            show_trade_panel: false,
            show_npc_panel: false,
            show_audio_panel: false,
            show_diplomacy_panel: false,
            resource_guide_id: None,
            space_pan_active: false,
            new_map_size: MapSizePreset::Large,
            pending_pack_selection: HashSet::new(),
            status_banner: Some((
                "Welcome Governor! Your Pioneer Hamlet awaits — add a Fisher's Hut, Toolmaker & upgrade Houses!".into(),
                8.0,
            )),
            popups: Vec::new(),
            projectiles: Vec::new(),
            pointer_over_ui: false,
        }
    }
}

#[derive(Resource)]
pub struct CameraRig {
    pub focus: Vec3,
    pub target_focus: Vec3,
    pub yaw: f32,
    pub target_yaw: f32,
    pub pitch: f32,
    pub target_pitch: f32,
    pub distance: f32,
    pub target_distance: f32,
    pub last_cursor: Option<Vec2>,
}

impl Default for CameraRig {
    fn default() -> Self {
        let focus = Vec3::new(24.0, 0.0, 29.0);
        Self {
            focus,
            target_focus: focus,
            yaw: std::f32::consts::FRAC_PI_4,
            target_yaw: std::f32::consts::FRAC_PI_4,
            pitch: 0.72,
            target_pitch: 0.72,
            distance: 22.0,
            target_distance: 22.0,
            last_cursor: None,
        }
    }
}

#[derive(Resource)]
pub struct AssetBank {
    pub cube: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub dome: Handle<Mesh>,
    pub gable_roof: Handle<Mesh>,
    pub hip_roof: Handle<Mesh>,
    pub plane: Handle<Mesh>,
    pub quad: Handle<Mesh>,
    pub mountain_meshes: Vec<Handle<Mesh>>,
    pub mat_trunk: Handle<StandardMaterial>,
    pub mat_foliage_pine: Handle<StandardMaterial>,
    pub mat_foliage_oak: Handle<StandardMaterial>,
    pub mat_stone: Handle<StandardMaterial>,
    pub mat_mountain: Handle<StandardMaterial>,
    pub mat_iron: Handle<StandardMaterial>,
    pub mat_salt: Handle<StandardMaterial>,
    pub mat_road: Handle<StandardMaterial>,
    pub mat_water: Handle<StandardMaterial>,
    pub mat_fish: Handle<StandardMaterial>,
    pub mat_ghost_ok: Handle<StandardMaterial>,
    pub mat_ghost_bad: Handle<StandardMaterial>,
}
