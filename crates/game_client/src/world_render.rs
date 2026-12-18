use crate::state::{AssetBank, CameraRig, GameSim};
use crate::textures::build_procedural_textures;
use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use sim_core::{TerrainKind, WorldMap};
use std::collections::{HashMap, VecDeque};

#[derive(Component)]
pub struct TerrainMeshMarker;

#[derive(Component)]
pub struct WaterPlaneMarker;

#[derive(Component)]
pub struct TileProp;

#[derive(Component)]
pub struct SkyCloud {
    pub speed: f32,
    pub base_y: f32,
    pub seed: f32,
}

#[derive(Component)]
pub struct Seagull {
    pub center: Vec3,
    pub radius: f32,
    pub angle: f32,
    pub speed: f32,
    pub left_wing: Entity,
    pub right_wing: Entity,
}

#[derive(Resource, Default)]
pub struct WorldVisualCache {
    pub terrain_mesh: Option<Handle<Mesh>>,
    pub spawned_props: HashMap<usize, (Entity, u8)>,
    pub last_checksum: u64,
}

pub fn init_asset_bank(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    game: Res<GameSim>,
    mut rig: ResMut<CameraRig>,
) {
    let (hx, hy) = game.sim.map.starter_hub_tile;
    rig.focus = Vec3::new(hx as f32 + 2.5, 0.0, hy as f32 - 2.5);
    rig.target_focus = rig.focus;

    let tex = build_procedural_textures(&mut images, &game.assets_dir);

    let bank = AssetBank {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cylinder: meshes.add(Cylinder::new(0.5, 1.0)),
        cone: meshes.add(Cone::new(0.5, 1.0)),
        sphere: meshes.add(Sphere::new(0.5)),
        dome: meshes.add(build_dome_mesh()),
        gable_roof: meshes.add(build_gable_roof_mesh()),
        hip_roof: meshes.add(build_hip_roof_mesh()),
        plane: meshes.add(Plane3d::default().mesh().size(1.0, 1.0)),
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        mountain_meshes: vec![
            meshes.add(build_craggy_mountain_mesh(0, true)),
            meshes.add(build_craggy_mountain_mesh(1, true)),
            meshes.add(build_craggy_mountain_mesh(2, true)),
            meshes.add(build_craggy_mountain_mesh(3, false)),
            meshes.add(build_craggy_mountain_mesh(4, false)),
            meshes.add(build_craggy_mountain_mesh(5, false)),
        ],
        mat_trunk: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 0.30, 0.18),
            base_color_texture: Some(tex.timber_albedo.clone()),
            normal_map_texture: Some(tex.timber_normal.clone()),
            perceptual_roughness: 0.9,
            ..default()
        }),
        mat_foliage_pine: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.45, 0.20),
            base_color_texture: Some(tex.terrain_albedo.clone()),
            normal_map_texture: Some(tex.terrain_normal.clone()),
            perceptual_roughness: 0.85,
            ..default()
        }),
        mat_foliage_oak: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.54, 0.22),
            base_color_texture: Some(tex.terrain_albedo.clone()),
            normal_map_texture: Some(tex.terrain_normal.clone()),
            perceptual_roughness: 0.84,
            ..default()
        }),
        mat_stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.64, 0.66),
            base_color_texture: Some(tex.stone_albedo.clone()),
            normal_map_texture: Some(tex.stone_normal.clone()),
            perceptual_roughness: 0.78,
            ..default()
        }),
        mat_mountain: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex.mountain_albedo.clone()),
            normal_map_texture: Some(tex.mountain_normal.clone()),
            perceptual_roughness: 0.90,
            ..default()
        }),
        mat_iron: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.36, 0.32),
            base_color_texture: Some(tex.stone_albedo.clone()),
            normal_map_texture: Some(tex.stone_normal.clone()),
            metallic: 0.62,
            perceptual_roughness: 0.42,
            ..default()
        }),
        mat_salt: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.97, 1.0),
            normal_map_texture: Some(tex.stone_normal.clone()),
            metallic: 0.12,
            perceptual_roughness: 0.22,
            ..default()
        }),
        mat_road: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tex.cobble_albedo.clone()),
            normal_map_texture: Some(tex.cobble_normal.clone()),
            perceptual_roughness: 0.90,
            ..default()
        }),
        mat_dirt_road: materials.add(StandardMaterial {
            base_color: Color::srgb(0.54, 0.42, 0.29),
            base_color_texture: Some(tex.terrain_albedo.clone()),
            normal_map_texture: Some(tex.terrain_normal.clone()),
            perceptual_roughness: 0.95,
            ..default()
        }),
        mat_water: materials.add(StandardMaterial {
            base_color: Color::srgba(0.11, 0.44, 0.62, 0.62),
            normal_map_texture: Some(tex.water_normal.clone()),
            uv_transform: Affine2::from_scale(Vec2::splat(26.0)),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.10,
            metallic: 0.18,
            reflectance: 0.75,
            ..default()
        }),
        mat_fish: materials.add(StandardMaterial {
            base_color: Color::srgba(0.75, 0.95, 1.0, 0.22),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        mat_ghost_ok: materials.add(StandardMaterial {
            base_color: Color::srgba(0.25, 0.88, 0.42, 0.45),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        mat_ghost_bad: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.24, 0.22, 0.48),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    };

    // Animated ocean surface (extended out to horizon fog)
    let w = game.sim.map.width as f32;
    let h = game.sim.map.height as f32;
    commands.spawn((
        Mesh3d(bank.plane.clone()),
        MeshMaterial3d(bank.mat_water.clone()),
        Transform::from_xyz(w * 0.5, 0.0, h * 0.5).with_scale(Vec3::new(w + 120.0, 1.0, h + 120.0)),
        NotShadowCaster,
        WaterPlaneMarker,
    ));

    // Smooth PBR terrain mesh with shallow turquoise coastal shelves
    let mesh = build_terrain_mesh(&game.sim.map);
    let mesh_handle = meshes.add(mesh);
    let terrain_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex.terrain_albedo.clone()),
        normal_map_texture: Some(tex.terrain_normal.clone()),
        perceptual_roughness: 0.88,
        ..default()
    });
    commands.spawn((
        Mesh3d(mesh_handle.clone()),
        MeshMaterial3d(terrain_mat),
        Transform::IDENTITY,
        TerrainMeshMarker,
    ));

    // Soft layered alpha-feathered cumulus cloud decks high above the archipelago
    let cloud_mat_top = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.99, 0.96, 0.72),
        base_color_texture: Some(tex.cloud_albedo.clone()),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    let cloud_mat_under = materials.add(StandardMaterial {
        base_color: Color::srgba(0.84, 0.90, 0.96, 0.42),
        base_color_texture: Some(tex.cloud_albedo.clone()),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    });
    for ci in 0..14 {
        let cx = ((ci * 29 + 7) as f32) % (w.max(72.0) + 18.0) - 8.0;
        let cz = ((ci * 37 + 11) as f32) % (h.max(56.0) + 12.0) - 6.0;
        let cy = 28.5 + (ci % 4) as f32 * 1.85;
        let cloud_scale = 1.05 + (ci % 3) as f32 * 0.38;
        let yaw = (ci as f32 * 1.13).sin() * 0.45;
        commands
            .spawn((
                Transform::from_xyz(cx, cy, cz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(cloud_scale)),
                Visibility::default(),
                SkyCloud {
                    speed: 0.42 + (ci % 4) as f32 * 0.12,
                    base_y: cy,
                    seed: ci as f32 * 1.7,
                },
            ))
            .with_children(|p| {
                // Soft cool underside deck
                p.spawn((
                    Mesh3d(bank.plane.clone()),
                    MeshMaterial3d(cloud_mat_under.clone()),
                    Transform::from_xyz(0.35, -0.32, 0.25)
                        .with_scale(Vec3::new(9.2, 1.0, 6.2)),
                    NotShadowCaster,
                ));
                // Main sunlit mid-layer puff deck
                p.spawn((
                    Mesh3d(bank.plane.clone()),
                    MeshMaterial3d(cloud_mat_top.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0)
                        .with_scale(Vec3::new(8.6, 1.0, 5.8)),
                    NotShadowCaster,
                ));
                // Secondary offset upper wisp layer for soft 3D parallax depth
                p.spawn((
                    Mesh3d(bank.plane.clone()),
                    MeshMaterial3d(cloud_mat_top.clone()),
                    Transform::from_xyz(-0.95, 0.42, -0.45)
                        .with_rotation(Quat::from_rotation_y(0.38))
                        .with_scale(Vec3::new(6.2, 1.0, 4.4)),
                    NotShadowCaster,
                ));
                p.spawn((
                    Mesh3d(bank.plane.clone()),
                    MeshMaterial3d(cloud_mat_top.clone()),
                    Transform::from_xyz(1.35, 0.28, 0.35)
                        .with_rotation(Quat::from_rotation_y(-0.32))
                        .with_scale(Vec3::new(5.6, 1.0, 4.0)),
                    NotShadowCaster,
                ));
            });
    }

    // Circling coastal seagulls high above the harbor bay
    let gull_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.97),
        perceptual_roughness: 0.6,
        ..default()
    });
    let bay_center = Vec3::new(hx as f32 - 3.5, 5.4, hy as f32 + 1.0);
    for gi in 0..4 {
        let radius = 4.0 + gi as f32 * 1.5;
        let angle = gi as f32 * 1.55;
        let left_wing = commands
            .spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(gull_mat.clone()),
                Transform::from_xyz(-0.11, 0.0, 0.0)
                    .with_rotation(Quat::from_rotation_y(-0.22))
                    .with_scale(Vec3::new(0.22, 0.02, 0.06)),
                NotShadowCaster,
            ))
            .id();
        let right_wing = commands
            .spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(gull_mat.clone()),
                Transform::from_xyz(0.11, 0.0, 0.0)
                    .with_rotation(Quat::from_rotation_y(0.22))
                    .with_scale(Vec3::new(0.22, 0.02, 0.06)),
                NotShadowCaster,
            ))
            .id();
        let body = commands
            .spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(gull_mat.clone()),
                Transform::from_xyz(
                    bay_center.x + angle.cos() * radius,
                    bay_center.y + (gi % 2) as f32 * 0.6,
                    bay_center.z + angle.sin() * radius,
                )
                .with_scale(Vec3::new(0.06, 0.05, 0.18)),
                NotShadowCaster,
                Seagull {
                    center: bay_center + Vec3::new(0.0, (gi % 2) as f32 * 0.6, 0.0),
                    radius,
                    angle,
                    speed: 0.34 + (gi % 3) as f32 * 0.07,
                    left_wing,
                    right_wing,
                },
            ))
            .id();
        commands.entity(body).add_children(&[left_wing, right_wing]);
    }

    commands.insert_resource(WorldVisualCache {
        terrain_mesh: Some(mesh_handle),
        spawned_props: HashMap::new(),
        last_checksum: 0,
    });
    commands.insert_resource(tex);
    commands.insert_resource(bank);
}

pub fn sync_world_visuals(
    mut commands: Commands,
    game: Res<GameSim>,
    bank: Res<AssetBank>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cache: ResMut<WorldVisualCache>,
    time: Res<Time>,
    mut water_q: Query<&mut Transform, (With<WaterPlaneMarker>, Without<SkyCloud>, Without<Seagull>)>,
    mut cloud_q: Query<(&mut Transform, &SkyCloud), (Without<WaterPlaneMarker>, Without<Seagull>)>,
    mut gull_q: Query<(&mut Transform, &mut Seagull), (Without<WaterPlaneMarker>, Without<SkyCloud>)>,
    mut wing_tf_q: Query<&mut Transform, (Without<WaterPlaneMarker>, Without<SkyCloud>, Without<Seagull>)>,
) {
    let t_sec = time.elapsed_secs();
    let dt = time.delta_secs();

    // Gentle ocean breathing tide + auto-scaled expanse for Standard/Large/Huge maps
    let map_w = game.sim.map.width as f32;
    let map_h = game.sim.map.height as f32;
    for mut wt in &mut water_q {
        wt.translation.x = map_w * 0.5;
        wt.translation.y = -0.02 + (t_sec * 1.1).sin() * 0.022;
        wt.translation.z = map_h * 0.5;
        wt.scale = Vec3::new(map_w + 180.0, 1.0, map_h + 180.0);
    }
    if let Some(mut water_mat) = materials.get_mut(&bank.mat_water) {
        let tile_rep = ((map_w + 180.0) / 8.0).max(26.0);
        water_mat.uv_transform = Affine2::from_scale_angle_translation(
            Vec2::splat(tile_rep),
            0.0,
            Vec2::new(t_sec * 0.024, t_sec * 0.016),
        );
    }

    // Drift clouds gently across the archipelago (dynamically wraps to any map size)
    let max_x = map_w + 22.0;
    for (mut tf, c) in &mut cloud_q {
        tf.translation.x += c.speed * dt;
        tf.translation.y = c.base_y + (t_sec * 0.35 + c.seed).sin() * 0.22;
        if tf.translation.x > max_x {
            tf.translation.x = -18.0;
            tf.translation.z = ((c.seed * 31.7 + t_sec * 0.9).abs()) % (map_h + 10.0) - 5.0;
        }
    }

    // Circle seagulls lazily with flapping wings
    for (mut tf, mut g) in &mut gull_q {
        g.angle += g.speed * dt;
        let x = g.center.x + g.angle.cos() * g.radius;
        let z = g.center.z + g.angle.sin() * g.radius;
        let y = g.center.y + (t_sec * 1.6 + g.angle).sin() * 0.22;
        tf.translation = Vec3::new(x, y, z);
        tf.rotation = Quat::from_rotation_y(-g.angle);

        let flap = (t_sec * 7.5 + g.radius).sin() * 0.48;
        if let Ok(mut lw) = wing_tf_q.get_mut(g.left_wing) {
            lw.rotation = Quat::from_rotation_z(flap);
        }
        if let Ok(mut rw) = wing_tf_q.get_mut(g.right_wing) {
            rw.rotation = Quat::from_rotation_z(-flap);
        }
    }

    // Checksum terrain/roads/fog/secrets changes
    let mut sum: u64 = game.sim.map.tiles.len() as u64;
    for (i, t) in game.sim.map.tiles.iter().enumerate() {
        let code = (t.terrain as u64)
            | ((t.has_road as u64) << 4)
            | ((t.explored as u64) << 5)
            | ((t.road_paved as u64) << 6);
        sum = sum.wrapping_add(code.wrapping_mul((i as u64).wrapping_add(13)));
    }
    for s in &game.sim.map.secrets {
        let scode = (s.id as u64) * 31 + (s.claimed as u64) * 997 + (s.x as u64) * 7 + (s.y as u64) * 19;
        sum = sum.wrapping_add(scode);
    }
    if sum == cache.last_checksum {
        return;
    }
    cache.last_checksum = sum;

    if let Some(handle) = &cache.terrain_mesh {
        if let Some(mut mesh) = meshes.get_mut(handle) {
            *mesh = build_terrain_mesh(&game.sim.map);
        }
    }

    // Index secrets by tile for fast lookup during prop sync
    let mut secret_by_idx: HashMap<usize, (bool, bool)> = HashMap::new();
    for s in &game.sim.map.secrets {
        if game.sim.map.in_bounds(s.x as i32, s.y as i32) {
            secret_by_idx.insert(game.sim.map.idx(s.x, s.y), (s.claimed, s.kind.is_water_site()));
        }
    }
    let beacon_mat = if !secret_by_idx.is_empty() {
        Some(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.30),
            emissive: LinearRgba::new(2.2, 1.65, 0.25, 1.0),
            metallic: 0.55,
            perceptual_roughness: 0.22,
            ..default()
        }))
    } else {
        None
    };

    // Sync props (trees, rocks, mountains, iron veins, salt crystals, cobble roads, coastal reeds, secrets)
    for (idx, tile) in game.sim.map.tiles.iter().enumerate() {
        let desired_kind: u8 = if !tile.explored {
            0
        } else if let Some(&(claimed, is_water_secret)) = secret_by_idx.get(&idx) {
            if claimed {
                12
            } else if is_water_secret {
                10
            } else {
                11
            }
        } else if tile.has_road && tile.building_id.is_none() {
            if tile.road_paved { 13 } else { 1 }
        } else if tile.building_id.is_some() {
            0
        } else {
            match tile.terrain {
                TerrainKind::Forest => 2,
                TerrainKind::StoneDeposit => 3,
                TerrainKind::IronDeposit => 4,
                TerrainKind::SaltDeposit => 5,
                TerrainKind::Water if tile.has_fish_shoal => 6,
                TerrainKind::Mountain => 7,
                TerrainKind::Water if (tile.x * 11 + tile.y * 17) % 19 == 0 && game.sim.map.neighbors4(tile.x, tile.y).iter().any(|&(nx, ny)| !game.sim.map.get(nx, ny).terrain.is_water()) => 8,
                TerrainKind::Grass if (tile.x * 17 + tile.y * 23) % 29 == 0 && (tile.x.abs_diff(game.sim.map.starter_hub_tile.0) + tile.y.abs_diff(game.sim.map.starter_hub_tile.1)) > 5 => 9,
                _ => 0,
            }
        };

        let existing = cache.spawned_props.get(&idx).copied();
        if existing.map(|(_, k)| k) == Some(desired_kind) {
            continue;
        }
        if let Some((old_ent, _)) = existing {
            commands.entity(old_ent).despawn();
            cache.spawned_props.remove(&idx);
        }
        if desired_kind == 0 {
            continue;
        }

        let wx = tile.x as f32 + 0.5;
        let wz = tile.y as f32 + 0.5;
        let wy = tile_surface_y(tile.terrain, tile.elevation);

        let ent = match desired_kind {
            1 => {
                // Dirt road: a full-tile strip of trodden earth, so neighbouring tiles join into one track
                commands
                    .spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(bank.mat_dirt_road.clone()),
                        Transform::from_xyz(wx, wy + 0.02, wz)
                            .with_scale(Vec3::new(1.0, 0.04, 1.0)),
                        NotShadowCaster,
                        TileProp,
                    ))
                    .id()
            }
            13 => {
                // Cobbled road: raised paving stones
                commands
                    .spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(bank.mat_road.clone()),
                        Transform::from_xyz(wx, wy + 0.035, wz)
                            .with_scale(Vec3::new(0.97, 0.07, 0.97)),
                        NotShadowCaster,
                        TileProp,
                    ))
                    .id()
            }
            2 => {
                let scale = 0.80 + ((tile.x * 7 + tile.y * 13) % 4) as f32 * 0.11;
                let rot_y = ((tile.x * 19 + tile.y * 31) % 360) as f32 * std::f32::consts::PI / 180.0;
                let tree_rel = if (tile.x + tile.y) % 4 == 0 {
                    "kaykit/decoration/nature/trees_A_large.gltf"
                } else if (tile.x + tile.y) % 3 == 0 {
                    "kaykit/decoration/nature/trees_B_medium.gltf"
                } else if (tile.x + tile.y) % 2 == 0 {
                    "kaykit/decoration/nature/tree_single_A.gltf"
                } else {
                    "kaykit/decoration/nature/tree_single_B.gltf"
                };
                if game.assets_dir.join(tree_rel).exists() {
                    commands
                        .spawn((
                            Transform::from_xyz(wx, wy - 0.03, wz)
                                .with_rotation(Quat::from_rotation_y(rot_y))
                                .with_scale(Vec3::splat(scale)),
                            Visibility::default(),
                            WorldAssetRoot(asset_server.load(format!("{}#Scene0", tree_rel))),
                            TileProp,
                        ))
                        .id()
                } else {
                    commands
                        .spawn((
                            Transform::from_xyz(wx, wy - 0.04, wz),
                            Visibility::default(),
                            TileProp,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Mesh3d(bank.cylinder.clone()),
                                MeshMaterial3d(bank.mat_trunk.clone()),
                                Transform::from_xyz(0.0, 0.28 * scale, 0.0)
                                    .with_scale(Vec3::new(0.16, 0.56 * scale, 0.16)),
                            ));
                            p.spawn((
                                Mesh3d(bank.cone.clone()),
                                MeshMaterial3d(bank.mat_foliage_pine.clone()),
                                Transform::from_xyz(0.0, 0.78 * scale, 0.0)
                                    .with_scale(Vec3::new(0.68 * scale, 0.85 * scale, 0.68 * scale)),
                            ));
                        })
                        .id()
                }
            }
            3 => {
                let rock_rel = if (tile.x + tile.y) % 2 == 0 {
                    "kaykit/decoration/nature/rock_single_A.gltf"
                } else {
                    "kaykit/decoration/nature/rock_single_C.gltf"
                };
                if game.assets_dir.join(rock_rel).exists() {
                    let rot_y = ((tile.x * 13 + tile.y * 29) % 360) as f32 * std::f32::consts::PI / 180.0;
                    commands
                        .spawn((
                            Transform::from_xyz(wx, wy - 0.03, wz)
                                .with_rotation(Quat::from_rotation_y(rot_y))
                                .with_scale(Vec3::splat(1.35)),
                            Visibility::default(),
                            WorldAssetRoot(asset_server.load(format!("{}#Scene0", rock_rel))),
                            TileProp,
                        ))
                        .id()
                } else {
                    commands
                        .spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(bank.mat_stone.clone()),
                            Transform::from_xyz(wx, wy + 0.24, wz).with_scale(Vec3::splat(0.55)),
                            TileProp,
                        ))
                        .id()
                }
            }
            4 => {
                commands
                    .spawn((
                        Transform::from_xyz(wx, wy - 0.03, wz),
                        Visibility::default(),
                        TileProp,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(bank.cone.clone()),
                            MeshMaterial3d(bank.mat_iron.clone()),
                            Transform::from_xyz(-0.06, 0.36, 0.0)
                                .with_scale(Vec3::new(0.66, 0.72, 0.66)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cone.clone()),
                            MeshMaterial3d(bank.mat_iron.clone()),
                            Transform::from_xyz(0.18, 0.24, 0.12)
                                .with_scale(Vec3::new(0.40, 0.48, 0.40)),
                        ));
                    })
                    .id()
            }
            5 => {
                commands
                    .spawn((
                        Transform::from_xyz(wx, wy - 0.02, wz),
                        Visibility::default(),
                        TileProp,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(bank.cone.clone()),
                            MeshMaterial3d(bank.mat_salt.clone()),
                            Transform::from_xyz(0.0, 0.30, 0.0)
                                .with_scale(Vec3::new(0.55, 0.62, 0.55)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cone.clone()),
                            MeshMaterial3d(bank.mat_salt.clone()),
                            Transform::from_xyz(0.18, 0.22, -0.14)
                                .with_rotation(Quat::from_rotation_z(-0.22))
                                .with_scale(Vec3::new(0.34, 0.44, 0.34)),
                        ));
                    })
                    .id()
            }
            7 => {
                // Craggy faceted alpine mountain range with granite ridges, foothills & snow-dusted crests
                let hash = (tile.x as usize * 37) ^ (tile.y as usize * 73);
                let rot_y = ((tile.x * 41 + tile.y * 19) % 360) as f32 * std::f32::consts::PI / 180.0;
                let is_summit = (tile.x * 3 + tile.y * 5) % 3 == 0 || tile.elevation > 0.72;
                let mesh_idx = if is_summit {
                    hash % 3
                } else {
                    3 + (hash % 3)
                };
                let w_var = 1.25 + ((hash % 5) as f32) * 0.14;
                let z_var = 1.20 + (((hash >> 3) % 5) as f32) * 0.14;
                let peak_h = if is_summit {
                    1.85 + tile.elevation * 1.15 + ((hash % 4) as f32) * 0.18
                } else {
                    1.05 + tile.elevation * 0.72 + ((hash % 4) as f32) * 0.12
                };

                commands
                    .spawn((
                        Transform::from_xyz(wx, wy - 0.38, wz)
                            .with_rotation(Quat::from_rotation_y(rot_y)),
                        Visibility::default(),
                        TileProp,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(bank.mountain_meshes[mesh_idx].clone()),
                            MeshMaterial3d(bank.mat_mountain.clone()),
                            Transform::IDENTITY.with_scale(Vec3::new(w_var, peak_h, z_var)),
                        ));
                        // Add a smaller secondary shoulder crag or foothill boulder for irregular silhouettes
                        if hash % 2 == 0 {
                            let sub_idx = 3 + ((hash + 1) % 3);
                            p.spawn((
                                Mesh3d(bank.mountain_meshes[sub_idx].clone()),
                                MeshMaterial3d(bank.mat_mountain.clone()),
                                Transform::from_xyz(0.55, -0.08, -0.40)
                                    .with_rotation(Quat::from_rotation_y(1.3))
                                    .with_scale(Vec3::new(w_var * 0.68, peak_h * 0.56, z_var * 0.65)),
                            ));
                        }
                    })
                    .id()
            }
            8 => {
                // Coastal waterplant / lilypad
                let wp_rel = "kaykit/decoration/nature/waterplant_A.gltf";
                if game.assets_dir.join(wp_rel).exists() {
                    commands
                        .spawn((
                            Transform::from_xyz(wx, 0.0, wz).with_scale(Vec3::splat(1.1)),
                            Visibility::default(),
                            WorldAssetRoot(asset_server.load(format!("{}#Scene0", wp_rel))),
                            TileProp,
                        ))
                        .id()
                } else {
                    commands
                        .spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(bank.mat_foliage_oak.clone()),
                            Transform::from_xyz(wx, 0.02, wz).with_scale(Vec3::new(0.25, 0.04, 0.25)),
                            TileProp,
                        ))
                        .id()
                }
            }
            9 => {
                // Scattered pastoral shrubs / field rocks across grassy meadows
                let prop_rel = if (tile.x + tile.y) % 2 == 0 {
                    "kaykit/decoration/nature/trees_A_small.gltf"
                } else {
                    "kaykit/decoration/nature/rock_single_D.gltf"
                };
                if game.assets_dir.join(prop_rel).exists() {
                    let rot_y = ((tile.x * 29 + tile.y * 41) % 360) as f32 * std::f32::consts::PI / 180.0;
                    commands
                        .spawn((
                            Transform::from_xyz(wx, wy - 0.02, wz)
                                .with_rotation(Quat::from_rotation_y(rot_y))
                                .with_scale(Vec3::splat(0.68)),
                            Visibility::default(),
                            WorldAssetRoot(asset_server.load(format!("{}#Scene0", prop_rel))),
                            TileProp,
                        ))
                        .id()
                } else {
                    commands
                        .spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(bank.mat_foliage_oak.clone()),
                            Transform::from_xyz(wx, wy + 0.12, wz).with_scale(Vec3::splat(0.32)),
                            TileProp,
                        ))
                        .id()
                }
            }
            10 => {
                // Unclaimed Water Secret: Tilted Shipwreck hull + mast + glowing treasure beacon
                let gold_m = beacon_mat.clone().unwrap_or_else(|| bank.mat_salt.clone());
                commands
                    .spawn((
                        Transform::from_xyz(wx, 0.04, wz),
                        Visibility::default(),
                        TileProp,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(bank.mat_trunk.clone()),
                            Transform::from_xyz(0.0, 0.06, 0.0)
                                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.65, 0.14, 0.28))
                                .with_scale(Vec3::new(0.46, 0.22, 0.96)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(bank.mat_trunk.clone()),
                            Transform::from_xyz(-0.08, 0.42, 0.05)
                                .with_rotation(Quat::from_rotation_z(0.36))
                                .with_scale(Vec3::new(0.07, 0.88, 0.07)),
                        ));
                        p.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(gold_m),
                            Transform::from_xyz(0.0, 0.88, 0.0).with_scale(Vec3::splat(0.28)),
                            NotShadowCaster,
                        ));
                    })
                    .id()
            }
            11 => {
                // Unclaimed Land Secret: Ancient Mossy Ruins / Obelisk + glowing astrolabe beacon
                let gold_m = beacon_mat.clone().unwrap_or_else(|| bank.mat_salt.clone());
                commands
                    .spawn((
                        Transform::from_xyz(wx, wy, wz),
                        Visibility::default(),
                        TileProp,
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(bank.mat_stone.clone()),
                            Transform::from_xyz(-0.24, 0.44, 0.0)
                                .with_scale(Vec3::new(0.22, 0.88, 0.22)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(bank.mat_stone.clone()),
                            Transform::from_xyz(0.24, 0.36, 0.06)
                                .with_rotation(Quat::from_rotation_z(-0.12))
                                .with_scale(Vec3::new(0.22, 0.72, 0.22)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(bank.mat_stone.clone()),
                            Transform::from_xyz(0.0, 0.86, 0.0)
                                .with_rotation(Quat::from_rotation_z(-0.06))
                                .with_scale(Vec3::new(0.76, 0.16, 0.24)),
                        ));
                        p.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(gold_m),
                            Transform::from_xyz(0.0, 1.24, 0.0).with_scale(Vec3::splat(0.26)),
                            NotShadowCaster,
                        ));
                    })
                    .id()
            }
            12 => {
                // Claimed Secret: quiet weathered stone/timber marker
                let base_y = if tile.terrain.is_water() { 0.02 } else { wy };
                commands
                    .spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(if tile.terrain.is_water() {
                            bank.mat_trunk.clone()
                        } else {
                            bank.mat_stone.clone()
                        }),
                        Transform::from_xyz(wx, base_y + 0.12, wz)
                            .with_rotation(Quat::from_rotation_y(0.4))
                            .with_scale(Vec3::new(0.38, 0.24, 0.38)),
                        TileProp,
                    ))
                    .id()
            }
            _ => {
                // Subtle coastal fish shoal shimmer
                commands
                    .spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(bank.mat_fish.clone()),
                        Transform::from_xyz(wx, 0.01, wz).with_scale(Vec3::new(0.42, 0.015, 0.42)),
                        NotShadowCaster,
                        TileProp,
                    ))
                    .id()
            }
        };
        cache.spawned_props.insert(idx, (ent, desired_kind));
    }
}

pub fn tile_surface_y(terrain: TerrainKind, elev: f32) -> f32 {
    match terrain {
        TerrainKind::DeepWater => -0.58,
        TerrainKind::Water => -0.22,
        TerrainKind::Sand => 0.06 + elev * 0.22,
        TerrainKind::Mountain => 0.85 + elev * 0.80,
        _ => 0.14 + elev * 0.58,
    }
}

fn compute_land_distances(map: &WorldMap) -> Vec<u8> {
    let n = map.tiles.len();
    let mut dist = vec![255u8; n];
    let mut q = VecDeque::new();
    for (i, t) in map.tiles.iter().enumerate() {
        if !t.terrain.is_water() {
            dist[i] = 0;
            q.push_back((t.x, t.y));
        }
    }
    while let Some((x, y)) = q.pop_front() {
        let d = dist[map.idx(x, y)];
        if d >= 5 {
            continue;
        }
        for (nx, ny) in map.neighbors4(x, y) {
            let nidx = map.idx(nx, ny);
            if dist[nidx] > d + 1 {
                dist[nidx] = d + 1;
                q.push_back((nx, ny));
            }
        }
    }
    dist
}

fn terrain_biome_color(
    x: u16,
    y: u16,
    terrain: TerrainKind,
    elev: f32,
    explored: bool,
    land_dist: u8,
) -> [f32; 3] {
    let variation = ((x as f32 * 0.37).sin() * (y as f32 * 0.31).cos()) * 0.045;
    let mut c = match terrain {
        TerrainKind::DeepWater => [0.04, 0.16, 0.34],
        TerrainKind::Water => {
            // Shallow turquoise shelf right next to beaches fading to deep ocean!
            match land_dist {
                1 => [0.16, 0.58, 0.68],
                2 => [0.11, 0.45, 0.60],
                3 => [0.08, 0.33, 0.50],
                _ => [0.05, 0.22, 0.41],
            }
        }
        TerrainKind::Sand => [0.87 + variation * 0.4, 0.78 + variation * 0.3, 0.55],
        TerrainKind::Grass => [
            0.31 + elev * 0.08 + variation,
            0.55 + elev * 0.04 + variation,
            0.22 + variation * 0.4,
        ],
        TerrainKind::Forest => [0.20 + variation, 0.42 + variation, 0.18],
        TerrainKind::StoneDeposit => [0.46, 0.48, 0.45],
        TerrainKind::IronDeposit => [0.44, 0.34, 0.29],
        TerrainKind::SaltDeposit => [0.76, 0.80, 0.78],
        TerrainKind::Mountain => [
            0.36 + variation * 0.5,
            0.40 + variation * 0.4,
            0.34 + variation * 0.3,
        ],
    };
    if !explored {
        c[0] *= 0.24;
        c[1] *= 0.27;
        c[2] *= 0.33;
    }
    c
}

fn build_terrain_mesh(map: &WorldMap) -> Mesh {
    let w = map.width as usize;
    let h = map.height as usize;
    let vw = w + 1;
    let vh = h + 1;
    let land_dist = compute_land_distances(map);

    let mut heights = vec![0.0_f32; vw * vh];
    let mut vert_colors = vec![[0.0_f32; 4]; vw * vh];

    for vy in 0..vh {
        for vx in 0..vw {
            let mut sum_y = 0.0_f32;
            let mut sum_c = [0.0_f32; 3];
            let mut count = 0.0_f32;
            for dy in [0_isize, -1] {
                for dx in [0_isize, -1] {
                    let tx = vx as isize + dx;
                    let ty = vy as isize + dy;
                    if tx >= 0 && tx < w as isize && ty >= 0 && ty < h as isize {
                        let tidx = map.idx(tx as u16, ty as u16);
                        let tile = &map.tiles[tidx];
                        sum_y += tile_surface_y(tile.terrain, tile.elevation);
                        let c = terrain_biome_color(
                            tile.x,
                            tile.y,
                            tile.terrain,
                            tile.elevation,
                            tile.explored,
                            land_dist[tidx],
                        );
                        sum_c[0] += c[0];
                        sum_c[1] += c[1];
                        sum_c[2] += c[2];
                        count += 1.0;
                    }
                }
            }
            let idx = vy * vw + vx;
            heights[idx] = sum_y / count;
            vert_colors[idx] = [
                sum_c[0] / count,
                sum_c[1] / count,
                sum_c[2] / count,
                1.0,
            ];
        }
    }

    let mut positions = Vec::with_capacity(vw * vh);
    let mut normals = Vec::with_capacity(vw * vh);
    let mut uvs = Vec::with_capacity(vw * vh);

    for vy in 0..vh {
        for vx in 0..vw {
            let y = heights[vy * vw + vx];
            positions.push([vx as f32, y, vy as f32]);
            uvs.push([vx as f32 * 0.45, vy as f32 * 0.45]);

            let xl = heights[vy * vw + vx.saturating_sub(1)];
            let xr = heights[vy * vw + (vx + 1).min(vw - 1)];
            let yu = heights[vy.saturating_sub(1) * vw + vx];
            let yd = heights[(vy + 1).min(vh - 1) * vw + vx];
            let n = Vec3::new(xl - xr, 2.0, yu - yd).normalize();
            normals.push([n.x, n.y, n.z]);
        }
    }

    let mut indices = Vec::with_capacity(w * h * 6);
    for ty in 0..h {
        for tx in 0..w {
            let tl = (ty * vw + tx) as u32;
            let tr = tl + 1;
            let bl = ((ty + 1) * vw + tx) as u32;
            let br = bl + 1;
            indices.extend_from_slice(&[tl, br, tr, tl, bl, br]);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vert_colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_craggy_mountain_mesh(variant: u32, snowy: bool) -> Mesh {
    const RINGS: usize = 9;
    const SECTORS: usize = 20;

    let m_hash = |a: i32, b: i32, s: u32| -> f32 {
        let mut n = (a.wrapping_mul(374761393))
            .wrapping_add(b.wrapping_mul(668265263))
            .wrapping_add((s as i32).wrapping_mul(1442695041)) as u32;
        n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
    };

    let ridge_count = (3 + (variant % 3)) as f32;
    let phase = variant as f32 * 1.17;
    let lean_dx = ((variant as f32 * 1.9).cos()) * 0.16;
    let lean_dz = ((variant as f32 * 2.3).sin()) * 0.16;

    // Sample polar grid of (position, ridge_val, jitter)
    let mut grid: Vec<(Vec3, f32, f32)> = Vec::with_capacity((RINGS + 1) * SECTORS);
    for ri in 0..=RINGS {
        let t = ri as f32 / RINGS as f32;
        for si in 0..SECTORS {
            let theta = (si as f32 / SECTORS as f32) * std::f32::consts::TAU;
            let twist = t * (0.45 - 0.14 * (variant % 2) as f32);
            let ridge1 = (theta * ridge_count + phase + twist).cos();
            let ridge2 = (theta * (ridge_count * 2.0 + 1.0) - phase * 1.6).sin();
            let jitter = if ri == 0 {
                0.0
            } else {
                m_hash(ri as i32, si as i32, variant * 31 + 7) * 2.0 - 1.0
            };
            let ridge_val = ridge1 * 0.56 + ridge2 * 0.28 + jitter * 0.22;

            let rad = if ri == 0 {
                0.0
            } else {
                t * (0.90 + 0.26 * ridge_val)
            };
            let profile = (1.0 - t).powf(1.30);
            let ridge_lift = (1.0 - t) * t * (0.44 * ridge_val);
            let step_shelf = ((1.0 - t) * 4.5).sin() * 0.028 * (1.0 - t);
            let skirt_drop = if ri == RINGS { -0.26 } else { 0.0 };
            let y = (profile + ridge_lift + step_shelf).max(0.0) + skirt_drop;

            let px = (1.0 - t) * lean_dx + rad * theta.cos();
            let pz = (1.0 - t) * lean_dz + rad * theta.sin();
            grid.push((Vec3::new(px, y, pz), ridge_val, jitter));
        }
    }

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let lerp3 = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] {
        let u = t.clamp(0.0, 1.0);
        [
            a[0] + (b[0] - a[0]) * u,
            a[1] + (b[1] - a[1]) * u,
            a[2] + (b[2] - a[2]) * u,
        ]
    };

    let mut push_tri = |v0: (Vec3, f32, f32), v1: (Vec3, f32, f32), v2: (Vec3, f32, f32)| {
        let p0 = v0.0;
        let mut p1 = v1.0;
        let mut p2 = v2.0;
        let mut rv1 = v1.1;
        let mut rv2 = v2.1;
        let mut j1 = v1.2;
        let mut j2 = v2.2;

        let mut n = (p1 - p0).cross(p2 - p0);
        if n.y < 0.0 {
            std::mem::swap(&mut p1, &mut p2);
            std::mem::swap(&mut rv1, &mut rv2);
            std::mem::swap(&mut j1, &mut j2);
            n = -n;
        }
        let normal = n.normalize_or(Vec3::Y);
        let steepness = 1.0 - normal.y.clamp(0.0, 1.0);
        let verts = [(p0, v0.1, v0.2), (p1, rv1, j1), (p2, rv2, j2)];

        let base_idx = positions.len() as u32;
        for (p, rval, jit) in verts {
            let h_norm = p.y.clamp(0.0, 1.12);
            let ridge_01 = (rval * 0.5 + 0.5).clamp(0.0, 1.0);

            let moss = [0.27, 0.39, 0.22];
            let scree = [0.46, 0.44, 0.39];
            let slate = [0.39, 0.42, 0.46];
            let granite = [0.58, 0.54, 0.49];

            let rock_col = if h_norm < 0.22 {
                lerp3(moss, scree, h_norm / 0.22)
            } else {
                let warm_mix = (ridge_01 * 0.65 + (normal.x * 0.5 + 0.5) * 0.35).clamp(0.0, 1.0);
                let cliff = lerp3(slate, granite, warm_mix);
                lerp3(scree, cliff, (h_norm - 0.22) / 0.28)
            };

            let ao = (0.85 + 0.20 * ridge_01).clamp(0.76, 1.06);
            let mut col = [rock_col[0] * ao, rock_col[1] * ao, rock_col[2] * ao];

            if snowy {
                let snow_thresh = 0.62 - ridge_01 * 0.08 + steepness * 0.28 + jit * 0.05;
                let snow_t = ((h_norm - snow_thresh) / 0.14).clamp(0.0, 1.0);
                col = lerp3(col, [0.92, 0.95, 0.99], snow_t);
            }

            positions.push([p.x, p.y, p.z]);
            normals.push([normal.x, normal.y, normal.z]);
            uvs.push([p.x * 0.8 + p.y * 0.45, p.z * 0.8 - p.y * 0.45]);
            colors.push([col[0], col[1], col[2], 1.0]);
        }
        indices.extend_from_slice(&[base_idx, base_idx + 1, base_idx + 2]);
    };

    for ri in 0..RINGS {
        for si in 0..SECTORS {
            let s_next = (si + 1) % SECTORS;
            let a = grid[ri * SECTORS + si];
            let d = grid[ri * SECTORS + s_next];
            let b = grid[(ri + 1) * SECTORS + si];
            let c = grid[(ri + 1) * SECTORS + s_next];
            if ri == 0 {
                push_tri(a, c, b);
            } else {
                push_tri(a, c, b);
                push_tri(a, d, c);
            }
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn push_face_tri(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    a: ([f32; 3], [f32; 2]),
    b: ([f32; 3], [f32; 2]),
    c: ([f32; 3], [f32; 2]),
) {
    let va = Vec3::from_array(a.0);
    let vb = Vec3::from_array(b.0);
    let vc = Vec3::from_array(c.0);
    let n = (vb - va).cross(vc - va).normalize_or(Vec3::Y);
    let base = positions.len() as u32;
    positions.extend_from_slice(&[a.0, b.0, c.0]);
    normals.extend_from_slice(&[[n.x, n.y, n.z]; 3]);
    uvs.extend_from_slice(&[a.1, b.1, c.1]);
    indices.extend_from_slice(&[base, base + 1, base + 2]);
}

fn build_gable_roof_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uvs = Vec::new();
    let mut idx = Vec::new();

    // Left slope
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, -0.5], [0.0, 1.0]),
        ([-0.5, 0.0, 0.5], [1.0, 1.0]),
        ([0.0, 1.0, 0.5], [1.0, 0.0]),
    );
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, -0.5], [0.0, 1.0]),
        ([0.0, 1.0, 0.5], [1.0, 0.0]),
        ([0.0, 1.0, -0.5], [0.0, 0.0]),
    );
    // Right slope
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([0.5, 0.0, 0.5], [0.0, 1.0]),
        ([0.5, 0.0, -0.5], [1.0, 1.0]),
        ([0.0, 1.0, -0.5], [1.0, 0.0]),
    );
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([0.5, 0.0, 0.5], [0.0, 1.0]),
        ([0.0, 1.0, -0.5], [1.0, 0.0]),
        ([0.0, 1.0, 0.5], [0.0, 0.0]),
    );
    // Front & back gable caps
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, 0.5], [0.0, 1.0]),
        ([0.5, 0.0, 0.5], [1.0, 1.0]),
        ([0.0, 1.0, 0.5], [0.5, 0.0]),
    );
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([0.5, 0.0, -0.5], [0.0, 1.0]),
        ([-0.5, 0.0, -0.5], [1.0, 1.0]),
        ([0.0, 1.0, -0.5], [0.5, 0.0]),
    );
    // Bottom cap
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, 0.5], [0.0, 0.0]),
        ([-0.5, 0.0, -0.5], [0.0, 1.0]),
        ([0.5, 0.0, -0.5], [1.0, 1.0]),
    );
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, 0.5], [0.0, 0.0]),
        ([0.5, 0.0, -0.5], [1.0, 1.0]),
        ([0.5, 0.0, 0.5], [1.0, 0.0]),
    );

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

fn build_hip_roof_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uvs = Vec::new();
    let mut idx = Vec::new();
    let r = 0.24_f32;

    // Left trapezoid slope
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, -0.5], [0.0, 1.0]),
        ([-0.5, 0.0, 0.5], [1.0, 1.0]),
        ([0.0, 1.0, r], [0.74, 0.0]),
    );
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, -0.5], [0.0, 1.0]),
        ([0.0, 1.0, r], [0.74, 0.0]),
        ([0.0, 1.0, -r], [0.26, 0.0]),
    );
    // Right trapezoid slope
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([0.5, 0.0, 0.5], [0.0, 1.0]),
        ([0.5, 0.0, -0.5], [1.0, 1.0]),
        ([0.0, 1.0, -r], [0.74, 0.0]),
    );
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([0.5, 0.0, 0.5], [0.0, 1.0]),
        ([0.0, 1.0, -r], [0.74, 0.0]),
        ([0.0, 1.0, r], [0.26, 0.0]),
    );
    // Front & back hip triangles
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, 0.5], [0.0, 1.0]),
        ([0.5, 0.0, 0.5], [1.0, 1.0]),
        ([0.0, 1.0, r], [0.5, 0.0]),
    );
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([0.5, 0.0, -0.5], [0.0, 1.0]),
        ([-0.5, 0.0, -0.5], [1.0, 1.0]),
        ([0.0, 1.0, -r], [0.5, 0.0]),
    );
    // Bottom cap
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, 0.5], [0.0, 0.0]),
        ([-0.5, 0.0, -0.5], [0.0, 1.0]),
        ([0.5, 0.0, -0.5], [1.0, 1.0]),
    );
    push_face_tri(
        &mut pos, &mut nrm, &mut uvs, &mut idx,
        ([-0.5, 0.0, 0.5], [0.0, 0.0]),
        ([0.5, 0.0, -0.5], [1.0, 1.0]),
        ([0.5, 0.0, 0.5], [1.0, 0.0]),
    );

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

fn build_dome_mesh() -> Mesh {
    const RINGS: usize = 8;
    const SECTORS: usize = 16;
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uvs = Vec::new();
    let mut idx = Vec::new();

    for r in 0..=RINGS {
        let phi = (r as f32 / RINGS as f32) * std::f32::consts::FRAC_PI_2;
        let y = phi.sin() * 0.5;
        let rad = phi.cos() * 0.5;
        for s in 0..=SECTORS {
            let theta = (s as f32 / SECTORS as f32) * std::f32::consts::TAU;
            let x = rad * theta.cos();
            let z = rad * theta.sin();
            let n = Vec3::new(x, y, z).normalize_or(Vec3::Y);
            pos.push([x, y, z]);
            nrm.push([n.x, n.y, n.z]);
            uvs.push([s as f32 / SECTORS as f32, 1.0 - r as f32 / RINGS as f32]);
        }
    }
    let stride = (SECTORS + 1) as u32;
    for r in 0..RINGS as u32 {
        for s in 0..SECTORS as u32 {
            let a = r * stride + s;
            let b = a + 1;
            let c = (r + 1) * stride + s;
            let d = c + 1;
            idx.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}
