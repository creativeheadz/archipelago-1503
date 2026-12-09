mod entity_render;
mod hud;
mod input;
mod state;
mod textures;
mod world_render;

use bevy::prelude::*;
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};
use entity_render::{EntityVisualMap, pump_sim_events, sync_entities_and_fx};
use hud::draw_hud;
use input::{handle_world_clicks, update_camera_and_cursor};
use sim_core::Simulation;
use state::{CameraRig, GameSim, UiState};
use std::path::PathBuf;
use world_render::{init_asset_bank, sync_world_visuals};

fn resolve_packs_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let candidate = cwd.join("data").join("packs");
    if candidate.exists() {
        return candidate;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("data")
        .join("packs")
}

fn main() {
    let packs_dir = resolve_packs_dir();
    let sim = Simulation::new(packs_dir.clone(), None, 1503, true)
        .expect("Failed to load plug-and-play packs from data/packs");
    let enabled = sim.registry.enabled_pack_ids.clone();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Archipelago 1503 — Anno 1503 × AoE2 Plug-and-Play Engine".into(),
                resolution: (1440, 900).into(),
                ..default()
            }),
            ..default()
        }))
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
            enabled_pack_ids: enabled,
        })
        .insert_resource(UiState::default())
        .insert_resource(CameraRig::default())
        .insert_resource(EntityVisualMap::default())
        .add_systems(Startup, (setup_scene, init_asset_bank))
        .add_systems(
            Update,
            (
                update_camera_and_cursor,
                handle_world_clicks,
                pump_sim_events,
                sync_world_visuals,
                sync_entities_and_fx,
            )
                .chain(),
        )
        .add_systems(EguiPrimaryContextPass, draw_hud)
        .run();
}

fn setup_scene(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(35.0, 22.0, 42.0).looking_at(Vec3::new(24.0, 0.0, 28.0), Vec3::Y),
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
