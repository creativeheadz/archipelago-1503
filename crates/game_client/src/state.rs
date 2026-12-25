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
    /// Show buildings of ages the realm has not reached in the build menu.
    #[serde(default)]
    pub show_later_ages: bool,
    #[serde(default)]
    pub autosave_off: bool,
    /// The goods in the top bar, once the player has chosen them.
    #[serde(default)]
    pub pinned_goods: Option<Vec<String>>,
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
        Self::auto_scale(logical_width, logical_height)
    }

    /// The scale the game picks for a window of this size.
    pub fn auto_scale(logical_width: f32, logical_height: f32) -> f32 {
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
    /// The page of the Game Menu and the tab of its settings (see `game_menu`).
    pub menu_page: u8,
    /// The menu for choosing a feast.
    pub show_feasts: bool,
    pub settings_tab: u8,
    /// A realm the player founded or loaded is on screen, as opposed to the scene behind the title.
    pub realm_in_play: bool,
    /// Tiers whose age is still to be proclaimed, in order.
    pub new_ages: std::collections::VecDeque<String>,
    /// What comes into the stores and goes out of them.
    pub stores_book: crate::stores::StoresBook,
    /// Buildings newly within reach, marked in the build menu.
    pub novelties: crate::build_menu::Novelties,
    pub charts: crate::saves_ui::ChartShelf,
    /// The name for the next realm founded, and whether the player typed it.
    pub new_realm_name: String,
    pub new_name_typed: bool,
    /// Which sick household the fever alert flies to next.
    pub fever_cycle: usize,
    /// Which fire the fire alert flies to next.
    pub fire_cycle: usize,
    /// Recent cannon shots (serial, from and to), for the smoke at the gun.
    pub gun_smoke: Vec<(u32, f32, f32, f32, f32)>,
    pub next_gun_smoke: u32,
}

/// The panels that open on the left of the screen, one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Stores,
    Trade,
    Research,
    Neighbours,
    Minds,
}

impl UiState {
    /// A full menu is open: the realm waits, and the camera stays put.
    pub fn menu_open(&self) -> bool {
        self.show_game_menu
            || self.show_saves_modal
            || self.show_feasts
            || (!self.show_title && (self.show_whats_new || !self.new_ages.is_empty()))
    }

    pub fn close_whats_new(&mut self) {
        self.show_whats_new = false;
        if self.ui_settings.last_seen_version.as_deref() != Some(env!("CARGO_PKG_VERSION")) {
            self.ui_settings.last_seen_version = Some(env!("CARGO_PKG_VERSION").to_string());
            self.ui_settings.save();
        }
    }

    /// One press of Esc: closes whatever is on top. Returns false if nothing was open.
    pub fn step_back(&mut self) -> bool {
        if self.rename_target_path.take().is_some() {
            self.rename_draft.clear();
            return true;
        }
        if self.delete_confirm_path.take().is_some() {
            return true;
        }
        if self.show_title {
            // On the title screen Esc steps back from a sub-page to the main page.
            self.title_page = crate::title::PAGE_MAIN;
            return true;
        }
        if self.show_whats_new {
            self.close_whats_new();
            return true;
        }
        if self.new_ages.pop_front().is_some() {
            return true;
        }
        if self.show_saves_modal {
            self.show_saves_modal = false;
            return true;
        }
        if self.show_feasts {
            self.show_feasts = false;
            return true;
        }
        if self.show_game_menu {
            if self.menu_page != crate::game_menu::PAGE_MAIN {
                self.menu_page = crate::game_menu::PAGE_MAIN;
            } else {
                self.show_game_menu = false;
            }
            return true;
        }
        if self.tool != ToolMode::Select {
            self.tool = ToolMode::Select;
            self.drag_select_start = None;
            self.drag_select_current = None;
            return true;
        }
        if self.resource_guide_id.take().is_some() {
            return true;
        }
        for window in [
            &mut self.show_trade_panel,
            &mut self.show_tech_panel,
            &mut self.show_diplomacy_panel,
            &mut self.show_packs_modal,
            &mut self.show_updater_modal,
            &mut self.show_npc_panel,
            &mut self.show_full_stockpile,
            &mut self.show_chronicle,
        ] {
            if *window {
                *window = false;
                return true;
            }
        }
        if self.selected_building_id.is_some() || self.selected_actor_id.is_some() || !self.selected_unit_ids.is_empty() {
            self.selected_building_id = None;
            self.selected_actor_id = None;
            self.selected_unit_ids.clear();
            return true;
        }
        false
    }

    /// Opens one of the panels that share the left of the screen, or closes it if it is open. The
    /// others make room.
    pub fn toggle_panel(&mut self, panel: Panel) {
        let was_open = self.panel_open(panel);
        self.show_full_stockpile = panel == Panel::Stores && !was_open;
        self.show_trade_panel = panel == Panel::Trade && !was_open;
        self.show_tech_panel = panel == Panel::Research && !was_open;
        self.show_diplomacy_panel = panel == Panel::Neighbours && !was_open;
        self.show_npc_panel = panel == Panel::Minds && !was_open;
    }

    /// Opens a panel, whether or not it was open already.
    pub fn open_panel(&mut self, panel: Panel) {
        if !self.panel_open(panel) {
            self.toggle_panel(panel);
        }
    }

    fn panel_open(&self, panel: Panel) -> bool {
        match panel {
            Panel::Stores => self.show_full_stockpile,
            Panel::Trade => self.show_trade_panel,
            Panel::Research => self.show_tech_panel,
            Panel::Neighbours => self.show_diplomacy_panel,
            Panel::Minds => self.show_npc_panel,
        }
    }

    pub fn open_game_menu(&mut self, page: u8) {
        self.menu_page = page;
        self.show_game_menu = true;
    }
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
            new_seed: 0,
            resource_guide_id: None,
            space_pan_active: false,
            new_map_size: MapSizePreset::Large,
            pending_pack_selection: HashSet::new(),
            status_banner: None,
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
            save_name_input: String::new(),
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
            menu_page: crate::game_menu::PAGE_MAIN,
            show_feasts: false,
            settings_tab: crate::game_menu::TAB_DISPLAY,
            realm_in_play: false,
            new_ages: std::collections::VecDeque::new(),
            stores_book: Default::default(),
            novelties: Default::default(),
            charts: Default::default(),
            new_realm_name: String::new(),
            new_name_typed: false,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_closes_what_is_on_top_one_at_a_time() {
        let mut ui = UiState { show_title: false, show_whats_new: false, ..Default::default() };
        assert!(!ui.step_back(), "nothing is open");
        ui.selected_building_id = Some(4);
        ui.show_full_stockpile = true;
        ui.show_trade_panel = true;
        ui.tool = ToolMode::Build("fisher".into());
        assert!(!ui.menu_open());
        ui.open_game_menu(crate::game_menu::PAGE_SETTINGS);
        assert!(ui.menu_open());
        assert!(ui.step_back() && ui.show_game_menu, "from the settings back to the menu");
        assert!(ui.step_back() && !ui.show_game_menu);
        assert!(ui.step_back() && ui.tool == ToolMode::Select);
        assert!(ui.step_back() && !ui.show_trade_panel && ui.show_full_stockpile);
        assert!(ui.step_back() && !ui.show_full_stockpile);
        assert!(ui.step_back() && ui.selected_building_id.is_none());
        assert!(!ui.step_back());
    }

    #[test]
    fn the_side_panels_take_turns() {
        let mut ui = UiState::default();
        ui.toggle_panel(Panel::Stores);
        ui.toggle_panel(Panel::Trade);
        assert!(ui.show_trade_panel && !ui.show_full_stockpile);
        ui.toggle_panel(Panel::Trade);
        assert!(!ui.show_trade_panel && !ui.show_full_stockpile);
    }

    #[test]
    fn settings_from_earlier_versions_still_load() {
        let s: UiSettings =
            serde_json::from_str(r#"{"ui_scale":1.25,"last_seen_version":"0.2.27","hold_afternoon":true}"#).unwrap();
        assert!(s.hold_afternoon && !s.show_later_ages && !s.autosave_off && s.pinned_goods.is_none());
    }
}
