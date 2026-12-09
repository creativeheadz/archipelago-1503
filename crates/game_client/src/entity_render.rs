use crate::state::{AssetBank, GameSim, ProjectileFx, ToolMode, UiState};
use crate::textures::ProceduralTextures;
use crate::world_render::tile_surface_y;
use bevy::prelude::*;
use sim_core::{ActorKind, PlacementResult, UnitFaction};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum MatKind {
    Fachwerk,
    Timber,
    Shingle,
    Stone,
    Plain,
}

#[derive(Resource, Default)]
pub struct EntityVisualMap {
    pub buildings: HashMap<u32, (Entity, String)>,
    pub actors: HashMap<u32, (Entity, bool)>,
    pub units: HashMap<u32, Entity>,
    pub ghost: Option<Entity>,
    mat_cache: HashMap<(MatKind, [u8; 3]), Handle<StandardMaterial>>,
}

fn get_or_make_pbr_mat(
    cache: &mut HashMap<(MatKind, [u8; 3]), Handle<StandardMaterial>>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    kind: MatKind,
    rgb: [f32; 3],
) -> Handle<StandardMaterial> {
    let key = (
        kind,
        [
            (rgb[0].clamp(0.0, 1.0) * 255.0) as u8,
            (rgb[1].clamp(0.0, 1.0) * 255.0) as u8,
            (rgb[2].clamp(0.0, 1.0) * 255.0) as u8,
        ],
    );
    cache
        .entry(key)
        .or_insert_with(|| {
            let color = Color::srgb(rgb[0], rgb[1], rgb[2]);
            match kind {
                MatKind::Fachwerk => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.fachwerk_albedo.clone()),
                    normal_map_texture: Some(tex.fachwerk_normal.clone()),
                    perceptual_roughness: 0.80,
                    ..default()
                }),
                MatKind::Timber => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.timber_albedo.clone()),
                    normal_map_texture: Some(tex.timber_normal.clone()),
                    perceptual_roughness: 0.84,
                    ..default()
                }),
                MatKind::Shingle => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.shingle_albedo.clone()),
                    normal_map_texture: Some(tex.shingle_normal.clone()),
                    perceptual_roughness: 0.72,
                    ..default()
                }),
                MatKind::Stone => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.stone_albedo.clone()),
                    normal_map_texture: Some(tex.stone_normal.clone()),
                    perceptual_roughness: 0.78,
                    ..default()
                }),
                MatKind::Plain => materials.add(StandardMaterial {
                    base_color: color,
                    perceptual_roughness: 0.65,
                    ..default()
                }),
            }
        })
        .clone()
}

fn spawn_gabled_roof(
    p: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    roof_mat: &Handle<StandardMaterial>,
    trim_mat: &Handle<StandardMaterial>,
    cx: f32,
    y_eaves: f32,
    cz: f32,
    span_w: f32,
    span_d: f32,
    pitch_rad: f32,
) {
    let half_w = span_w * 0.54;
    let slope_len = half_w / pitch_rad.cos();
    let rise = half_w * pitch_rad.tan() * 0.5;

    p.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(roof_mat.clone()),
        Transform::from_xyz(cx - half_w * 0.48, y_eaves + rise, cz)
            .with_rotation(Quat::from_rotation_z(pitch_rad))
            .with_scale(Vec3::new(slope_len, 0.09, span_d * 1.06)),
    ));
    p.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(roof_mat.clone()),
        Transform::from_xyz(cx + half_w * 0.48, y_eaves + rise, cz)
            .with_rotation(Quat::from_rotation_z(-pitch_rad))
            .with_scale(Vec3::new(slope_len, 0.09, span_d * 1.06)),
    ));
    p.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(trim_mat.clone()),
        Transform::from_xyz(cx, y_eaves + rise * 2.0, cz)
            .with_scale(Vec3::new(0.11, 0.11, span_d * 1.08)),
    ));
}

pub fn sync_entities_and_fx(
    mut commands: Commands,
    game: Res<GameSim>,
    ui: Res<UiState>,
    bank: Res<AssetBank>,
    tex: Res<ProceduralTextures>,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut vis_map: ResMut<EntityVisualMap>,
    mut transforms: Query<&mut Transform>,
    mut gizmos: Gizmos,
    time: Res<Time>,
) {
    // 1. Sync Buildings
    let live_building_ids: HashSet<u32> = game.sim.buildings.iter().map(|b| b.id).collect();
    let dead_buildings: Vec<u32> = vis_map
        .buildings
        .keys()
        .filter(|id| !live_building_ids.contains(id))
        .copied()
        .collect();
    for id in dead_buildings {
        if let Some((ent, _)) = vis_map.buildings.remove(&id) {
            commands.entity(ent).despawn();
        }
    }

    for b in &game.sim.buildings {
        let tier_tag = b
            .house
            .as_ref()
            .map(|h| h.tier_id.clone())
            .unwrap_or_else(|| b.def_id.clone());

        let needs_respawn = match vis_map.buildings.get(&b.id) {
            None => true,
            Some((_, old_tag)) => old_tag != &tier_tag,
        };

        if needs_respawn {
            if let Some((old_ent, _)) = vis_map.buildings.remove(&b.id) {
                commands.entity(old_ent).despawn();
            }
            let (cx, cz) = b.center();
            let t = game.sim.map.get(b.tile_x, b.tile_y);
            let cy = tile_surface_y(t.terrain, t.elevation);

            let Some(def) = game.sim.registry.buildings.get(&b.def_id) else {
                continue;
            };

            // Optional .glb drop-in model support!
            if let Some(model_path) = &def.model {
                let ent = commands
                    .spawn((
                        Transform::from_xyz(cx, cy, cz),
                        Visibility::default(),
                        WorldAssetRoot(asset_server.load(model_path.clone())),
                    ))
                    .id();
                vis_map.buildings.insert(b.id, (ent, tier_tag));
                continue;
            }

            let w = b.width as f32 * 0.88;
            let d = b.height as f32 * 0.88;

            let (wall_col, roof_col) = if let Some(house) = &b.house {
                if let Some(tier) = game.sim.registry.tiers.get(&house.tier_id) {
                    (tier.wall_color, tier.roof_color)
                } else {
                    (def.color, [0.58, 0.32, 0.22])
                }
            } else {
                (def.color, [
                    (def.color[0] * 0.75).max(0.18),
                    (def.color[1] * 0.52).max(0.14),
                    (def.color[2] * 0.44).max(0.14),
                ])
            };

            let tier_order = b
                .house
                .as_ref()
                .map(|h| game.sim.registry.tier_rank(&h.tier_id))
                .unwrap_or(1);

            let fach_mat = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Fachwerk,
                [0.95, 0.92, 0.86],
            );
            let timber_mat = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Timber,
                wall_col,
            );
            let stone_mat = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Stone,
                [0.82, 0.80, 0.76],
            );
            let roof_mat = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Shingle,
                roof_col,
            );
            let trim_mat = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Timber,
                [0.36, 0.24, 0.15],
            );
            let glow_mat = materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.45, 0.12),
                emissive: LinearRgba::new(2.4, 0.65, 0.1, 1.0),
                ..default()
            });

            let ent = commands
                .spawn((Transform::from_xyz(cx, cy, cz), Visibility::default()))
                .with_children(|p| {
                    // Stone masonry foundation plinth
                    p.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(stone_mat.clone()),
                        Transform::from_xyz(0.0, 0.08, 0.0)
                            .with_scale(Vec3::new(w, 0.16, d)),
                    ));

                    match def.archetype.as_str() {
                        "warehouse" | "harbor" => {
                            // Timber dock deck + Contor storehouse + crane
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(timber_mat.clone()),
                                Transform::from_xyz(0.0, 0.18, 0.0)
                                    .with_scale(Vec3::new(w * 0.96, 0.10, d * 0.96)),
                            ));
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(fach_mat.clone()),
                                Transform::from_xyz(-w * 0.14, 0.60, 0.0)
                                    .with_scale(Vec3::new(w * 0.56, 0.78, d * 0.78)),
                            ));
                            spawn_gabled_roof(
                                p,
                                &bank.cube,
                                &roof_mat,
                                &trim_mat,
                                -w * 0.14,
                                0.99,
                                0.0,
                                w * 0.58,
                                d * 0.80,
                                0.55,
                            );
                            // Wooden cargo crane
                            p.spawn((
                                Mesh3d(bank.cylinder.clone()),
                                MeshMaterial3d(trim_mat.clone()),
                                Transform::from_xyz(w * 0.30, 0.78, d * 0.16)
                                    .with_scale(Vec3::new(0.16, 1.30, 0.16)),
                            ));
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(trim_mat.clone()),
                                Transform::from_xyz(w * 0.42, 1.32, d * 0.16)
                                    .with_rotation(Quat::from_rotation_z(-0.35))
                                    .with_scale(Vec3::new(0.75, 0.10, 0.10)),
                            ));
                        }
                        "marketplace" => {
                            // Paved plaza + Guildhall + colorful striped market stalls
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(fach_mat.clone()),
                                Transform::from_xyz(0.0, 0.54, -d * 0.24)
                                    .with_scale(Vec3::new(w * 0.76, 0.78, d * 0.36)),
                            ));
                            spawn_gabled_roof(
                                p,
                                &bank.cube,
                                &roof_mat,
                                &trim_mat,
                                0.0,
                                0.93,
                                -d * 0.24,
                                w * 0.78,
                                d * 0.38,
                                0.52,
                            );
                            let stall_cols = [
                                [0.85, 0.28, 0.22],
                                [0.22, 0.55, 0.78],
                                [0.88, 0.68, 0.22],
                            ];
                            for (si, sc) in stall_cols.iter().enumerate() {
                                let sx = (si as f32 - 1.0) * (w * 0.30);
                                let sm = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Shingle,
                                    *sc,
                                );
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(trim_mat.clone()),
                                    Transform::from_xyz(sx, 0.28, d * 0.22)
                                        .with_scale(Vec3::new(0.55, 0.26, 0.48)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(sm),
                                    Transform::from_xyz(sx, 0.55, d * 0.22)
                                        .with_rotation(Quat::from_rotation_x(0.22))
                                        .with_scale(Vec3::new(0.64, 0.08, 0.58)),
                                ));
                            }
                        }
                        "house" => {
                            let h_scale = 0.50 + tier_order as f32 * 0.24;
                            let wall_m = if tier_order >= 2 {
                                fach_mat.clone()
                            } else {
                                timber_mat.clone()
                            };
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(wall_m),
                                Transform::from_xyz(0.0, 0.16 + h_scale * 0.5, 0.0)
                                    .with_scale(Vec3::new(w * 0.76, h_scale, d * 0.76)),
                            ));
                            spawn_gabled_roof(
                                p,
                                &bank.cube,
                                &roof_mat,
                                &trim_mat,
                                0.0,
                                0.16 + h_scale,
                                0.0,
                                w * 0.80,
                                d * 0.78,
                                0.62,
                            );
                            // Stone chimney
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(stone_mat.clone()),
                                Transform::from_xyz(w * 0.20, 0.24 + h_scale + 0.30, -d * 0.16)
                                    .with_scale(Vec3::new(0.18, 0.55, 0.18)),
                            ));
                        }
                        "chapel" | "academy" => {
                            let is_acad = def.archetype == "academy";
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(stone_mat.clone()),
                                Transform::from_xyz(0.0, 0.64, 0.0)
                                    .with_scale(Vec3::new(w * 0.76, 0.96, d * 0.78)),
                            ));
                            spawn_gabled_roof(
                                p,
                                &bank.cube,
                                &roof_mat,
                                &trim_mat,
                                0.0,
                                1.12,
                                0.0,
                                w * 0.78,
                                d * 0.80,
                                0.58,
                            );
                            if is_acad {
                                // Royal Academy dome & observatory cupola
                                p.spawn((
                                    Mesh3d(bank.cylinder.clone()),
                                    MeshMaterial3d(stone_mat.clone()),
                                    Transform::from_xyz(0.0, 1.38, 0.0)
                                        .with_scale(Vec3::new(0.95, 0.55, 0.95)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.sphere.clone()),
                                    MeshMaterial3d(roof_mat.clone()),
                                    Transform::from_xyz(0.0, 1.72, 0.0)
                                        .with_scale(Vec3::new(0.92, 0.75, 0.92)),
                                ));
                            } else {
                                // Chapel spire
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(stone_mat.clone()),
                                    Transform::from_xyz(0.0, 1.35, -d * 0.24)
                                        .with_scale(Vec3::new(0.55, 1.25, 0.55)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cone.clone()),
                                    MeshMaterial3d(roof_mat.clone()),
                                    Transform::from_xyz(0.0, 2.30, -d * 0.24)
                                        .with_scale(Vec3::new(0.68, 0.90, 0.68)),
                                ));
                            }
                        }
                        "tower" => {
                            p.spawn((
                                Mesh3d(bank.cylinder.clone()),
                                MeshMaterial3d(stone_mat.clone()),
                                Transform::from_xyz(0.0, 0.98, 0.0)
                                    .with_scale(Vec3::new(0.66, 1.80, 0.66)),
                            ));
                            p.spawn((
                                Mesh3d(bank.cylinder.clone()),
                                MeshMaterial3d(timber_mat.clone()),
                                Transform::from_xyz(0.0, 1.88, 0.0)
                                    .with_scale(Vec3::new(0.82, 0.26, 0.82)),
                            ));
                            p.spawn((
                                Mesh3d(bank.cone.clone()),
                                MeshMaterial3d(roof_mat.clone()),
                                Transform::from_xyz(0.0, 2.24, 0.0)
                                    .with_scale(Vec3::new(0.90, 0.56, 0.90)),
                            ));
                        }
                        "forge" | "kiln" | "mine" => {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(stone_mat.clone()),
                                Transform::from_xyz(-w * 0.12, 0.50, 0.0)
                                    .with_scale(Vec3::new(w * 0.68, 0.72, d * 0.74)),
                            ));
                            spawn_gabled_roof(
                                p,
                                &bank.cube,
                                &roof_mat,
                                &trim_mat,
                                -w * 0.12,
                                0.86,
                                0.0,
                                w * 0.70,
                                d * 0.76,
                                0.52,
                            );
                            // Tall brick/stone smokestack + glowing hearth!
                            p.spawn((
                                Mesh3d(bank.cylinder.clone()),
                                MeshMaterial3d(stone_mat.clone()),
                                Transform::from_xyz(w * 0.28, 0.95, -d * 0.16)
                                    .with_scale(Vec3::new(0.30, 1.65, 0.30)),
                            ));
                            p.spawn((
                                Mesh3d(bank.sphere.clone()),
                                MeshMaterial3d(glow_mat),
                                Transform::from_xyz(w * 0.22, 0.32, d * 0.20)
                                    .with_scale(Vec3::splat(0.24)),
                            ));
                        }
                        "stall" => {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(trim_mat.clone()),
                                Transform::from_xyz(0.0, 0.30, 0.0)
                                    .with_scale(Vec3::new(0.68, 0.36, 0.62)),
                            ));
                            spawn_gabled_roof(
                                p,
                                &bank.cube,
                                &roof_mat,
                                &trim_mat,
                                0.0,
                                0.64,
                                0.0,
                                0.84,
                                0.78,
                                0.45,
                            );
                        }
                        "farm" => {
                            // Farmhouse + fenced pasture/crop rows
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(fach_mat.clone()),
                                Transform::from_xyz(-w * 0.26, 0.46, 0.0)
                                    .with_scale(Vec3::new(w * 0.38, 0.62, d * 0.68)),
                            ));
                            spawn_gabled_roof(
                                p,
                                &bank.cube,
                                &roof_mat,
                                &trim_mat,
                                -w * 0.26,
                                0.77,
                                0.0,
                                w * 0.42,
                                d * 0.72,
                                0.58,
                            );
                            let crop_mat = get_or_make_pbr_mat(
                                &mut vis_map.mat_cache,
                                &mut materials,
                                &tex,
                                MatKind::Plain,
                                wall_col,
                            );
                            for row in 0..3 {
                                let rz = (row as f32 - 1.0) * (d * 0.24);
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(crop_mat.clone()),
                                    Transform::from_xyz(w * 0.22, 0.20, rz)
                                        .with_scale(Vec3::new(w * 0.42, 0.14, d * 0.16)),
                                ));
                            }
                        }
                        _ => {
                            // Cabin / Workshop / Tavern / Barracks
                            let wall_m = if matches!(def.archetype.as_str(), "cabin" | "dock_hut") {
                                timber_mat.clone()
                            } else {
                                fach_mat.clone()
                            };
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(wall_m),
                                Transform::from_xyz(0.0, 0.48, 0.0)
                                    .with_scale(Vec3::new(w * 0.78, 0.68, d * 0.76)),
                            ));
                            spawn_gabled_roof(
                                p,
                                &bank.cube,
                                &roof_mat,
                                &trim_mat,
                                0.0,
                                0.82,
                                0.0,
                                w * 0.82,
                                d * 0.78,
                                0.58,
                            );
                        }
                    }
                })
                .id();

            vis_map.buildings.insert(b.id, (ent, tier_tag));
        }
    }

    // 2. Sync Wuselfaktor Actors
    let live_actor_ids: HashSet<u32> = game.sim.actors.iter().map(|a| a.id).collect();
    let dead_actors: Vec<u32> = vis_map
        .actors
        .keys()
        .filter(|id| !live_actor_ids.contains(id))
        .copied()
        .collect();
    for id in dead_actors {
        if let Some((ent, _)) = vis_map.actors.remove(&id) {
            commands.entity(ent).despawn();
        }
    }

    for a in &game.sim.actors {
        let carrying = a.carrying_resource.is_some();
        let needs_spawn = match vis_map.actors.get(&a.id) {
            None => true,
            Some((_, was_c)) => *was_c != carrying,
        };
        if needs_spawn {
            if let Some((old, _)) = vis_map.actors.remove(&a.id) {
                commands.entity(old).despawn();
            }
            let body_mat = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Timber,
                a.color,
            );
            let crate_mat = a
                .carrying_resource
                .as_ref()
                .and_then(|r| game.sim.registry.resources.get(r))
                .map(|r| {
                    get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        &mut materials,
                        &tex,
                        MatKind::Plain,
                        r.color,
                    )
                });

            let ent = commands
                .spawn((
                    Transform::from_xyz(a.x, 0.25, a.y),
                    Visibility::default(),
                ))
                .with_children(|p| match a.kind {
                    ActorKind::MarketCart => {
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(body_mat.clone()),
                            Transform::from_xyz(0.0, 0.16, 0.0)
                                .with_scale(Vec3::new(0.44, 0.18, 0.28)),
                        ));
                        // Wheels
                        let wheel_m = get_or_make_pbr_mat(
                            &mut vis_map.mat_cache,
                            &mut materials,
                            &tex,
                            MatKind::Plain,
                            [0.24, 0.18, 0.12],
                        );
                        for wz in [-0.15_f32, 0.15] {
                            p.spawn((
                                Mesh3d(bank.cylinder.clone()),
                                MeshMaterial3d(wheel_m.clone()),
                                Transform::from_xyz(0.0, 0.08, wz)
                                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                    .with_scale(Vec3::new(0.16, 0.05, 0.16)),
                            ));
                        }
                        if let Some(cm) = crate_mat {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(cm),
                                Transform::from_xyz(0.0, 0.34, 0.0)
                                    .with_scale(Vec3::new(0.24, 0.20, 0.20)),
                            ));
                        }
                    }
                    ActorKind::Harvester | ActorKind::Shopper => {
                        p.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(body_mat),
                            Transform::from_xyz(0.0, 0.18, 0.0)
                                .with_scale(Vec3::new(0.18, 0.34, 0.18)),
                        ));
                        p.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(get_or_make_pbr_mat(
                                &mut vis_map.mat_cache,
                                &mut materials,
                                &tex,
                                MatKind::Plain,
                                [0.92, 0.78, 0.64],
                            )),
                            Transform::from_xyz(0.0, 0.42, 0.0)
                                .with_scale(Vec3::splat(0.16)),
                        ));
                        if let Some(cm) = crate_mat {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(cm),
                                Transform::from_xyz(0.14, 0.25, 0.0)
                                    .with_scale(Vec3::splat(0.15)),
                            ));
                        }
                    }
                })
                .id();
            vis_map.actors.insert(a.id, (ent, carrying));
        }

        if let Some((ent, _)) = vis_map.actors.get(&a.id) {
            if let Ok(mut tf) = transforms.get_mut(*ent) {
                let tx = a.x.clamp(0.0, (game.sim.map.width - 1) as f32) as u16;
                let ty = a.y.clamp(0.0, (game.sim.map.height - 1) as f32) as u16;
                let tile = game.sim.map.get(tx, ty);
                let y = tile_surface_y(tile.terrain, tile.elevation) + 0.05;
                tf.translation = Vec3::new(a.x, y, a.y);
            }
        }
    }

    // 3. Sync AoE2 Controllable Units & Ships
    let live_unit_ids: HashSet<u32> = game.sim.units.iter().map(|u| u.id).collect();
    let dead_units: Vec<u32> = vis_map
        .units
        .keys()
        .filter(|id| !live_unit_ids.contains(id))
        .copied()
        .collect();
    for id in dead_units {
        if let Some(ent) = vis_map.units.remove(&id) {
            commands.entity(ent).despawn();
        }
    }

    for u in &game.sim.units {
        let tx = u.x.clamp(0.0, (game.sim.map.width - 1) as f32) as u16;
        let ty = u.y.clamp(0.0, (game.sim.map.height - 1) as f32) as u16;
        let tile = game.sim.map.get(tx, ty);
        let visible = tile.explored || u.faction == UnitFaction::Player;

        if !vis_map.units.contains_key(&u.id) {
            let mat = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Timber,
                u.color,
            );
            let ent = commands
                .spawn((Transform::from_xyz(u.x, 0.25, u.y), Visibility::default()))
                .with_children(|p| {
                    if u.is_ship {
                        let sail_mat = get_or_make_pbr_mat(
                            &mut vis_map.mat_cache,
                            &mut materials,
                            &tex,
                            MatKind::Plain,
                            [0.96, 0.94, 0.86],
                        );
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_xyz(0.0, 0.14, 0.0)
                                .with_scale(Vec3::new(0.56, 0.24, 1.05)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(mat),
                            Transform::from_xyz(0.0, 0.65, 0.0)
                                .with_scale(Vec3::new(0.08, 1.05, 0.08)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(sail_mat),
                            Transform::from_xyz(0.0, 0.70, 0.05)
                                .with_scale(Vec3::new(0.70, 0.58, 0.06)),
                        ));
                    } else {
                        let scale = if u.profession_id == "scout" { 1.15 } else { 1.0 };
                        p.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(mat),
                            Transform::from_xyz(0.0, 0.26 * scale, 0.0)
                                .with_scale(Vec3::new(0.26, 0.48 * scale, 0.26)),
                        ));
                        p.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(get_or_make_pbr_mat(
                                &mut vis_map.mat_cache,
                                &mut materials,
                                &tex,
                                MatKind::Plain,
                                [0.94, 0.82, 0.70],
                            )),
                            Transform::from_xyz(0.0, 0.58 * scale, 0.0)
                                .with_scale(Vec3::splat(0.21)),
                        ));
                    }
                })
                .id();
            vis_map.units.insert(u.id, ent);
        }

        if let Some(ent) = vis_map.units.get(&u.id) {
            if let Ok(mut tf) = transforms.get_mut(*ent) {
                let y = if u.is_ship {
                    0.02 + (time.elapsed_secs() * 2.0 + u.id as f32).sin() * 0.03
                } else {
                    tile_surface_y(tile.terrain, tile.elevation) + 0.05
                };
                tf.translation = Vec3::new(u.x, y, u.y);
            }
        }

        if visible && ui.selected_unit_ids.contains(&u.id) {
            let y = if u.is_ship {
                0.08
            } else {
                tile_surface_y(tile.terrain, tile.elevation) + 0.10
            };
            let iso = Isometry3d::new(
                Vec3::new(u.x, y, u.y),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            );
            gizmos.circle(
                iso,
                if u.is_ship { 0.68 } else { 0.42 },
                Color::srgb(0.2, 0.95, 0.35),
            );
        }
        if visible && u.hp < u.max_hp {
            let y = tile_surface_y(tile.terrain, tile.elevation) + 0.95;
            let frac = (u.hp as f32 / u.max_hp.max(1) as f32).clamp(0.0, 1.0);
            let col = if u.faction == UnitFaction::Raider {
                Color::srgb(0.95, 0.25, 0.22)
            } else {
                Color::srgb(0.25, 0.90, 0.35)
            };
            gizmos.line(
                Vec3::new(u.x - 0.3, y, u.y),
                Vec3::new(u.x - 0.3 + 0.6 * frac, y, u.y),
                col,
            );
        }
    }

    // 4. Influence radius gizmo for selected building
    if let Some(sel_id) = ui.selected_building_id {
        if let Some(b) = game.sim.buildings.iter().find(|b| b.id == sel_id) {
            let (cx, cz) = b.center();
            let t = game.sim.map.get(b.tile_x, b.tile_y);
            let y = tile_surface_y(t.terrain, t.elevation) + 0.14;
            let iso = Isometry3d::new(
                Vec3::new(cx, y, cz),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            );
            gizmos.circle(
                iso,
                (b.width.max(b.height) as f32) * 0.65,
                Color::srgb(0.98, 0.85, 0.30),
            );
            if let Some(def) = game.sim.registry.buildings.get(&b.def_id) {
                if def.influence_radius > 0.5 {
                    gizmos.circle(
                        iso,
                        def.influence_radius,
                        Color::srgba(0.35, 0.82, 0.96, 0.65),
                    );
                }
            }
        }
    }

    // 5. Build Ghost Preview
    let ghost_data = if let (ToolMode::Build(def_id), Some((tx, ty))) = (&ui.tool, ui.hovered_tile) {
        game.sim.registry.buildings.get(def_id).map(|def| {
            let ok = game.sim.can_place_building(def_id, tx, ty) == PlacementResult::Ok;
            (def.clone(), tx, ty, ok)
        })
    } else {
        None
    };

    if let Some((def, tx, ty, ok)) = ghost_data {
        let w = def.footprint[0] as f32;
        let d = def.footprint[1] as f32;
        let cx = tx as f32 + w * 0.5;
        let cz = ty as f32 + d * 0.5;
        let t = game.sim.map.get(tx, ty);
        let y = tile_surface_y(t.terrain, t.elevation) + 0.45;
        let mat = if ok {
            bank.mat_ghost_ok.clone()
        } else {
            bank.mat_ghost_bad.clone()
        };

        let ent = match vis_map.ghost {
            Some(e) => e,
            None => {
                let e = commands
                    .spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(cx, y, cz)
                            .with_scale(Vec3::new(w * 0.92, 0.8, d * 0.92)),
                    ))
                    .id();
                vis_map.ghost = Some(e);
                e
            }
        };
        commands.entity(ent).insert(MeshMaterial3d(mat));
        if let Ok(mut tf) = transforms.get_mut(ent) {
            tf.translation = Vec3::new(cx, y, cz);
            tf.scale = Vec3::new(w * 0.92, 0.8, d * 0.92);
        }

        if def.influence_radius > 0.5 {
            let iso = Isometry3d::new(
                Vec3::new(cx, y - 0.30, cz),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            );
            gizmos.circle(
                iso,
                def.influence_radius,
                if ok {
                    Color::srgba(0.30, 0.92, 0.55, 0.7)
                } else {
                    Color::srgba(0.95, 0.30, 0.25, 0.7)
                },
            );
        }
    } else if let Some(ent) = vis_map.ghost.take() {
        commands.entity(ent).despawn();
    }

    // 6. Active projectile trails
    for p in &ui.projectiles {
        let t = (p.age / p.duration).clamp(0.0, 1.0);
        let pos = p.from.lerp(p.to, t) + Vec3::Y * ((1.0 - (2.0 * t - 1.0).powi(2)) * 0.65);
        gizmos.sphere(Isometry3d::from_translation(pos), 0.12, p.color);
    }
}

pub fn pump_sim_events(
    mut game: ResMut<GameSim>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    game.sim.step(dt);

    for ev in game.sim.drain_events() {
        match ev {
            sim_core::SimEvent::FloatingText { x, y, text, color } => {
                if ui.popups.len() < 40 {
                    ui.popups.push(crate::state::FloatingPopup {
                        world_x: x,
                        world_y: y,
                        text,
                        color,
                        age: 0.0,
                        duration: 1.8,
                    });
                }
            }
            sim_core::SimEvent::Projectile {
                from_x,
                from_y,
                to_x,
                to_y,
                color,
            } => {
                ui.projectiles.push(ProjectileFx {
                    from: Vec3::new(from_x, 0.9, from_y),
                    to: Vec3::new(to_x, 0.5, to_y),
                    color: Color::srgb(color[0], color[1], color[2]),
                    age: 0.0,
                    duration: 0.28,
                });
            }
            sim_core::SimEvent::BannerNotice { text } => {
                ui.status_banner = Some((text, 6.0));
            }
        }
    }

    for p in &mut ui.popups {
        p.age += dt;
    }
    ui.popups.retain(|p| p.age < p.duration);

    for pr in &mut ui.projectiles {
        pr.age += dt;
    }
    ui.projectiles.retain(|pr| pr.age < pr.duration);

    if let Some((_, rem)) = &mut ui.status_banner {
        *rem -= dt;
        if *rem <= 0.0 {
            ui.status_banner = None;
        }
    }
}
