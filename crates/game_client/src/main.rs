#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autosave;
mod build_menu;
mod building_art;
mod chronicle_ui;
mod entity_render;
mod feast_menu;
mod feast_render;
mod game_menu;
mod goods_guide;
mod house_card;
mod hud;
mod input;
mod kit;
mod menu_shots;
mod minds;
mod neighbours;
mod new_age;
mod npc_mind;
mod research;
mod saves_ui;
mod showcase;
mod sky;
mod title;
mod sound;
mod state;
mod stores;
mod textures;
mod top_bar;
mod trade;
mod ui_art;
mod updater;
mod whats_new;
mod world_render;

use autosave::{AUTOSAVE_INTERVAL_SECS, AutosaveState};
use bevy::app::AppExit;
use bevy::camera::{CameraOutputMode, visibility::RenderLayers};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::window::ExitSystems;
use bevy::render::render_resource::BlendState;
use bevy_egui::{EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext};
use entity_render::{EntityVisualMap, pump_sim_events, spin_rotors, sync_entities_and_fx};
use hud::draw_hud;
use input::{handle_world_clicks, update_camera_and_cursor};
use npc_mind::{NpcMindManager, tick_npc_minds};
use showcase::{ShowcaseRunner, tick_showcase_screenshots};
use sim_core::Simulation;
use sound::{SoundSystem, tick_sound_system};
use state::{CameraRig, GameSim, UiState};
use std::path::PathBuf;
use ui_art::UiIconBank;
use updater::UpdaterHandle;
use world_render::{init_asset_bank, sync_world_visuals};

fn resolve_packs_dir() -> PathBuf {
    if let Ok(env_dir) = std::env::var("ARCHIPELAGO_PACKS_DIR") {
        let candidate = PathBuf::from(env_dir);
        if candidate.exists() {
            return candidate;
        }
    }
    if let Some(synced) = updater::synced_packs_override_dir() {
        return synced;
    }
    // Set by the AppImage launcher: the packs bundled inside the image. Checked after the
    // synced content so the self-updater's pack downloads take effect inside the AppImage.
    if let Ok(env_dir) = std::env::var("ARCHIPELAGO_BUNDLED_PACKS_DIR") {
        let candidate = PathBuf::from(env_dir);
        if candidate.exists() {
            return candidate;
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let candidate = cwd.join("data").join("packs");
    if candidate.exists() {
        return candidate;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let portable = exe_dir.join("data").join("packs");
            if portable.exists() {
                return portable;
            }
            let macos_resources = exe_dir
                .join("..")
                .join("Resources")
                .join("data")
                .join("packs");
            if macos_resources.exists() {
                return macos_resources;
            }
            let appimage_share = exe_dir
                .join("..")
                .join("share")
                .join("archipelago-1503")
                .join("data")
                .join("packs");
            if appimage_share.exists() {
                return appimage_share;
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("data")
        .join("packs")
}

fn resolve_assets_dir() -> PathBuf {
    if let Ok(env_dir) = std::env::var("ARCHIPELAGO_ASSETS_DIR") {
        let candidate = PathBuf::from(env_dir);
        if candidate.exists() {
            return candidate;
        }
    }
    if let Some(synced) = updater::synced_assets_override_dir() {
        return synced;
    }
    if let Ok(env_dir) = std::env::var("ARCHIPELAGO_BUNDLED_ASSETS_DIR") {
        let candidate = PathBuf::from(env_dir);
        if candidate.exists() {
            return candidate;
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let candidate = cwd.join("assets");
    if candidate.exists() {
        return candidate;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let portable = exe_dir.join("assets");
            if portable.exists() {
                return portable;
            }
            let macos_resources = exe_dir.join("..").join("Resources").join("assets");
            if macos_resources.exists() {
                return macos_resources;
            }
            let appimage_share = exe_dir
                .join("..")
                .join("share")
                .join("archipelago-1503")
                .join("assets");
            if appimage_share.exists() {
                return appimage_share;
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("assets")
}

fn main() {
    let packs_dir = resolve_packs_dir();
    let assets_dir = resolve_assets_dir();
    let sim = Simulation::new(packs_dir.clone(), None, 1503, true)
        .expect("Failed to load plug-and-play packs from data/packs");
    let enabled = sim.registry.enabled_pack_ids.clone();

    let updater = UpdaterHandle::default();
    if updater.snapshot().check_on_startup {
        updater.check_updates_async();
    }
    let sound = SoundSystem::initialize(&assets_dir);

    let mut app = App::new();
    if let Some(runner) = ShowcaseRunner::from_env() {
        app.insert_resource(runner);
    }
    app
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Archipelago".into(),
                        resolution: (1440, 900).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: assets_dir.to_string_lossy().into_owned(),
                    ..default()
                }),
        )
        .add_plugins(EguiPlugin::default())
        .insert_resource(ClearColor(Color::srgb(0.46, 0.66, 0.82)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.76, 0.87, 1.0),
            brightness: 520.0,
            ..default()
        })
        .insert_resource(DirectionalLightShadowMap { size: 4096 })
        .insert_resource(GameSim {
            sim,
            packs_dir,
            assets_dir,
            enabled_pack_ids: enabled,
        })
        .insert_resource(UiState::default())
        .insert_resource(CameraRig::default())
        .insert_resource(EntityVisualMap::default())
        .insert_resource(AutosaveState::default())
        .insert_resource(UiIconBank::default())
        .insert_resource(sky::SkyState::default())
        .insert_resource(NpcMindManager::from_file())
        .insert_resource(sound)
        .insert_resource(updater)
        .add_systems(Startup, (setup_scene, init_asset_bank))
        .add_systems(
            Update,
            (
                update_camera_and_cursor,
                handle_world_clicks,
                pump_sim_events,
                tick_npc_minds,
                tick_sound_system,
                autosave_system,
                sync_world_visuals,
                sky::update_sky,
                sky::update_rain,
                sky::update_night_lights,
                entity_render::update_fire_glow,
                entity_render::update_fire_brigades,
                (entity_render::update_fever_flags, feast_render::update_feast).chain(),
                sync_entities_and_fx,
                spin_rotors,
                building_art::aim_battery_guns,
                building_art::animate_grazers,
                building_art::animate_cathedral_works,
                building_art::animate_fire_watches,
                (tick_showcase_screenshots, menu_shots::tick_menu_shots).chain(),
            )
                .chain(),
        )
        .add_systems(EguiPrimaryContextPass, draw_hud)
        .add_systems(Last, save_before_leaving.after(ExitSystems))
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut egui_global_settings: ResMut<EguiGlobalSettings>,
) {
    egui_global_settings.auto_create_primary_context = false;

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(35.0, 22.0, 42.0).looking_at(Vec3::new(24.0, 0.0, 28.0), Vec3::Y),
        DistanceFog {
            color: Color::srgba(0.62, 0.78, 0.88, 1.0),
            falloff: FogFalloff::Linear {
                start: 68.0,
                end: 195.0,
            },
            ..default()
        },
    ));

    commands.spawn((
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 1,
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
    ));

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.80),
            illuminance: 16500.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.025,
            shadow_normal_bias: 1.6,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 3.0,
            first_cascade_far_bound: 36.0,
            maximum_distance: 160.0,
            overlap_proportion: 0.25,
        }
        .build(),
        sky::SunLight,
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.72, -0.78, 0.0)),
    ));
}

/// Whether the realm on screen should be saved by itself: it is the player's, autosaving is on, and
/// time has passed since it was last saved or loaded.
fn worth_autosaving(game: &GameSim, auto: &AutosaveState, ui: &UiState) -> bool {
    auto.enabled
        && !ui.ui_settings.autosave_off
        && ui.realm_in_play
        && (game.sim.sim_time - auto.saved_at_sim_time).abs() > 1.0
}

fn autosave_system(
    time: Res<Time>,
    game: Res<GameSim>,
    mut auto: ResMut<AutosaveState>,
    mut ui: ResMut<UiState>,
) {
    if let Some(err) = autosave::take_save_error() {
        ui.status_banner = Some((format!("The realm could not be saved: {}", err), 8.0));
    }
    if game.sim.paused || ui.menu_open() || ui.show_title {
        return;
    }
    auto.timer -= time.delta_secs();
    if auto.timer <= 0.0 {
        auto.timer = AUTOSAVE_INTERVAL_SECS;
        if worth_autosaving(&game, &auto, &ui) {
            auto.saved_at_sim_time = game.sim.sim_time;
            autosave::spawn_autosave(&game.sim, None, auto.disk_revision.clone());
        }
    }
}

/// The last thing the game does. It runs after everything that can ask to leave, the window's own
/// close button included, and holds the door until the realm is on disk.
fn save_before_leaving(
    mut leaving: MessageReader<AppExit>,
    game: Res<GameSim>,
    auto: Res<AutosaveState>,
    ui: Res<UiState>,
) {
    if leaving.read().next().is_none() {
        return;
    }
    if worth_autosaving(&game, &auto, &ui) {
        if let Err(err) = autosave::autosave_now(&game.sim) {
            error!("The realm could not be saved on leaving: {err}");
        }
    }
    autosave::wait_for_saves(std::time::Duration::from_secs(15));
}
