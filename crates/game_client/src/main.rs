mod autosave;
mod entity_render;
mod hud;
mod input;
mod state;
mod textures;
mod ui_art;
mod updater;
mod world_render;

use autosave::{AUTOSAVE_INTERVAL_SECS, AUTOSAVE_SLOTS, AutosaveState, autosave_slot_path, spawn_background_save};
use bevy::app::AppExit;
use bevy::camera::{CameraOutputMode, visibility::RenderLayers};
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy_egui::{EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext};
use entity_render::{EntityVisualMap, pump_sim_events, sync_entities_and_fx};
use hud::draw_hud;
use input::{handle_world_clicks, update_camera_and_cursor};
use sim_core::Simulation;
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

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Archipelago 1503 — Anno 1503 × AoE2 Plug-and-Play Engine".into(),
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
        .insert_resource(ClearColor(Color::srgb(0.06, 0.14, 0.24)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.95, 0.92, 0.86),
            brightness: 420.0,
            ..default()
        })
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
        .insert_resource(updater)
        .add_systems(Startup, (setup_scene, init_asset_bank))
        .add_systems(
            Update,
            (
                update_camera_and_cursor,
                handle_world_clicks,
                pump_sim_events,
                autosave_system,
                sync_world_visuals,
                sync_entities_and_fx,
            )
                .chain(),
        )
        .add_systems(EguiPrimaryContextPass, draw_hud)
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
            illuminance: 12000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.65, -0.82, 0.0)),
    ));
}

fn autosave_system(
    time: Res<Time>,
    game: Res<GameSim>,
    mut auto: ResMut<AutosaveState>,
    mut ui: ResMut<UiState>,
    mut exit_ev: MessageReader<AppExit>,
) {
    if !auto.enabled {
        return;
    }
    let exiting = exit_ev.read().next().is_some();
    if !game.sim.paused {
        auto.timer -= time.delta_secs();
    }
    if exiting || auto.timer <= 0.0 {
        auto.timer = AUTOSAVE_INTERVAL_SECS;
        let slot = auto.next_slot;
        auto.next_slot = (auto.next_slot % AUTOSAVE_SLOTS) + 1;
        let path = autosave_slot_path(slot);
        spawn_background_save(&game.sim, path);
        auto.last_saved_label = Some(format!("Autosave #{}", slot));
        if !exiting {
            ui.status_banner = Some((format!("Autosaved to slot #{}", slot), 2.5));
        }
    }
}
