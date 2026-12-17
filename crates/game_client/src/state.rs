use crate::autosave::SaveEntry;
use crate::updater::xdg_app_data_dir;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim_core::{BuildingCategory, CharterKind, MapSizePreset, Simulation};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

pub const UI_SCALE_MIN: f32 = 0.85;
pub const UI_SCALE_MAX: f32 = 2.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UiSettings {
    /// `None` = Auto-scale based on logical window resolution (e.g. boosts unscaled 1440p/4K screens);
    /// `Some(scale)` = explicit user zoom factor in `[0.85, 2.0]`.
    #[serde(default)]
    pub ui_scale: Option<f32>,
    /// The last version whose What's New panel the player has seen.
    #[serde(default)]
    pub last_seen_version: Option<String>,
    /// Keep the golden afternoon instead of running through day and night.
    #[serde(default)]
    pub hold_afternoon: bool,
}

impl UiSettings {
    pub fn settings_path() -> PathBuf {
        xdg_app_data_dir().join("ui_settings.json")
    }

    pub fn load() -> Self {
        let path = Self::settings_path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .map(|mut s| {
                s.ui_scale = s.ui_scale.map(|v| v.clamp(UI_SCALE_MIN, UI_SCALE_MAX));
                s
            })
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::settings_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, json);
        }
    }

    /// Computes the effective egui zoom factor for the current Bevy logical window size.
    pub fn effective_scale(&self, logical_width: f32, logical_height: f32) -> f32 {
        if let Some(manual) = self.ui_scale {
            return manual.clamp(UI_SCALE_MIN, UI_SCALE_MAX);
        }
        // When an OS runs a 4K or 1440p screen at scale_factor 1.0, logical dimensions are huge;
        // automatically boost UI scale so panels and text remain effortlessly readable.
        if logical_width >= 3200.0 || logical_height >= 1800.0 {
            1.5
        } else if logical_width >= 2400.0 || logical_height >= 1350.0 {
            1.2
        } else {
            1.0
        }
    }
}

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
    SetRallyPoint(u32),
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

/// Rubble left where a building collapsed; cleared away after a while.
#[derive(Debug, Clone)]
pub struct RubbleFx {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub width: u8,
    pub height: u8,
    pub age: f32,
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
    pub show_saves_modal: bool,
    pub show_full_stockpile: bool,
    pub show_tech_panel: bool,
    pub show_trade_panel: bool,
    pub show_npc_panel: bool,
    pub show_audio_panel: bool,
    pub show_diplomacy_panel: bool,
    pub show_whats_new: bool,
    /// The Chronicle window and its tab (0 entries, 1 milestones)
    pub show_chronicle: bool,
    pub chronicle_tab: u8,
    /// The letter the player set aside; it waits under "Letter" in the top bar.
    pub letter_set_aside: Option<String>,
    /// Keeps letters off screen (the screenshot showcase stages its own).
    pub suppress_letters: bool,
    /// The title screen: shown at start-up, and from the Game Menu or the Crown's verdict.
    pub show_title: bool,
    /// Which page of the title screen is open (see `title::PAGE_*`).
    pub title_page: u8,
    /// The title was opened over a realm in progress, which can be resumed.
    pub title_from_game: bool,
    /// Choices for the next realm founded from the title screen.
    pub new_charter: CharterKind,
    pub new_peaceful: bool,
    pub new_seed: u64,
    pub resource_guide_id: Option<String>,
    pub space_pan_active: bool,
    pub new_map_size: MapSizePreset,
    pub pending_pack_selection: HashSet<String>,
    pub status_banner: Option<(String, f32)>,
    pub popups: Vec<FloatingPopup>,
    pub projectiles: Vec<ProjectileFx>,
    pub rubble: Vec<RubbleFx>,
    pub next_rubble_id: u32,
    /// Tile where a road drag began, and the snapped run of tiles it currently covers
    pub road_drag_start: Option<(u16, u16)>,
    pub road_drag_path: Vec<(u16, u16)>,
    /// Time and unit type of the last unit click, for double-click "select all of this type"
    pub last_unit_click: Option<(f64, String)>,
    pub pointer_over_ui: bool,
    pub keyboard_captured_by_ui: bool,
    pub ui_settings: UiSettings,
    // Named savegames UI state
    pub save_name_input: String,
    pub active_save_name: Option<String>,
    pub saves_cache: Vec<SaveEntry>,
    pub saves_cache_revision: u64,
    pub saves_cache_loaded: bool,
    pub rename_target_path: Option<PathBuf>,
    pub rename_draft: String,
    pub delete_confirm_path: Option<PathBuf>,
    /// The time of day the sky is showing, 0 to 1 from midnight (set by the sky each frame).
    pub day_phase: f32,
    /// Which sick household the fever alert flies to next.
    pub fever_cycle: usize,
    /// Which fire the fire alert flies to next.
    pub fire_cycle: usize,
    /// Recent cannon shots (serial, from and to), for the smoke at the gun.
    pub gun_smoke: Vec<(u32, f32, f32, f32, f32)>,
    pub next_gun_smoke: u32,
}

impl Default for UiState {
    fn default() -> Self {
        let ui_settings = UiSettings::load();
        let show_whats_new =
            ui_settings.last_seen_version.as_deref() != Some(env!("CARGO_PKG_VERSION"));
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
            show_saves_modal: false,
            show_full_stockpile: false,
            show_tech_panel: false,
            show_trade_panel: false,
            show_npc_panel: false,
            show_audio_panel: false,
            show_diplomacy_panel: false,
            show_whats_new,
            show_chronicle: false,
            chronicle_tab: 0,
            letter_set_aside: None,
            suppress_letters: false,
            show_title: true,
            title_page: 0,
            title_from_game: false,
            new_charter: CharterKind::LongRoad,
            new_peaceful: true,
            new_seed: crate::title::fresh_seed(),
            resource_guide_id: None,
            space_pan_active: false,
            new_map_size: MapSizePreset::Large,
            pending_pack_selection: HashSet::new(),
            status_banner: Some((
                "Welcome, Governor. Your founding hamlet awaits — add a Fisher's Hut and a Toolmaker, and help your Houses grow.".into(),
                8.0,
            )),
            popups: Vec::new(),
            projectiles: Vec::new(),
            rubble: Vec::new(),
            next_rubble_id: 1,
            road_drag_start: None,
            road_drag_path: Vec::new(),
            last_unit_click: None,
            pointer_over_ui: false,
            keyboard_captured_by_ui: false,
            ui_settings,
            save_name_input: "Standard Archipelago".to_string(),
            active_save_name: None,
            saves_cache: Vec::new(),
            saves_cache_revision: 0,
            saves_cache_loaded: false,
            rename_target_path: None,
            rename_draft: String::new(),
            delete_confirm_path: None,
            day_phase: crate::sky::AFTERNOON,
            fire_cycle: 0,
            gun_smoke: Vec::new(),
            next_gun_smoke: 0,
            fever_cycle: 0,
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
    pub mat_dirt_road: Handle<StandardMaterial>,
    pub mat_water: Handle<StandardMaterial>,
    pub mat_fish: Handle<StandardMaterial>,
    pub mat_ghost_ok: Handle<StandardMaterial>,
    pub mat_ghost_bad: Handle<StandardMaterial>,
}
