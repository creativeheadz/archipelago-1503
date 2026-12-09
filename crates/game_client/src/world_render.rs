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

    let tex = build_procedural_textures(&mut images);

    let bank = AssetBank {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cylinder: meshes.add(Cylinder::new(0.5, 1.0)),
        cone: meshes.add(Cone::new(0.5, 1.0)),
        sphere: meshes.add(Sphere::new(0.5)),
        plane: meshes.add(Plane3d::default().mesh().size(1.0, 1.0)),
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

    // Drifting fluffy sky clouds above the archipelago (non-shadow-casting so no dark blobs hit terrain)
    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.98, 0.99, 1.0, 0.88),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.95,
        unlit: true,
        ..default()
    });
    for ci in 0..6 {
        let cx = ((ci * 19 + 7) % 66) as f32;
        let cz = ((ci * 23 + 6) % 50) as f32;
        let cy = 12.2 + (ci % 3) as f32 * 1.4;
        let cloud_scale = 1.15 + (ci % 2) as f32 * 0.35;
        commands
            .spawn((
                Transform::from_xyz(cx, cy, cz).with_scale(Vec3::splat(cloud_scale)),
                Visibility::default(),
                SkyCloud {
                    speed: 0.38 + (ci % 3) as f32 * 0.14,
                    base_y: cy,
                    seed: ci as f32 * 1.7,
                },
            ))
            .with_children(|p| {
                for &(ox, oy, oz, sx, sy, sz) in &[
                    (0.0, 0.12, 0.0, 2.3, 1.05, 1.6),
                    (-1.1, -0.05, 0.18, 1.65, 0.85, 1.35),
                    (1.15, -0.04, -0.14, 1.75, 0.9, 1.4),
                    (0.25, 0.35, 0.1, 1.4, 0.95, 1.2),
                ] {
                    p.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(cloud_mat.clone()),
                        Transform::from_xyz(ox, oy, oz).with_scale(Vec3::new(sx, sy, sz)),
                        NotShadowCaster,
                    ));
                }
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

    // Gentle ocean breathing tide + scrolling normal ripples
    for mut wt in &mut water_q {
        wt.translation.y = -0.02 + (t_sec * 1.1).sin() * 0.022;
    }
    if let Some(mut water_mat) = materials.get_mut(&bank.mat_water) {
        water_mat.uv_transform = Affine2::from_scale_angle_translation(
            Vec2::splat(26.0),
            0.0,
            Vec2::new(t_sec * 0.024, t_sec * 0.016),
        );
    }

    // Drift clouds gently across the archipelago
    let max_x = game.sim.map.width as f32 + 16.0;
    for (mut tf, c) in &mut cloud_q {
        tf.translation.x += c.speed * dt;
        tf.translation.y = c.base_y + (t_sec * 0.4 + c.seed).sin() * 0.25;
        if tf.translation.x > max_x {
            tf.translation.x = -14.0;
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

    // Checksum terrain/roads/fog changes
    let mut sum: u64 = game.sim.map.tiles.len() as u64;
    for (i, t) in game.sim.map.tiles.iter().enumerate() {
        let code = (t.terrain as u64)
            | ((t.has_road as u64) << 4)
            | ((t.explored as u64) << 5);
        sum = sum.wrapping_add(code.wrapping_mul((i as u64).wrapping_add(13)));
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

    // Sync props (trees, rocks, mountains, iron veins, salt crystals, cobble roads, coastal reeds)
    for (idx, tile) in game.sim.map.tiles.iter().enumerate() {
        let desired_kind: u8 = if !tile.explored {
            0
        } else if tile.has_road && tile.building_id.is_none() {
            1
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
                // Cobble/dirt road slab
                commands
                    .spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(bank.mat_road.clone()),
                        Transform::from_xyz(wx, wy + 0.03, wz)
                            .with_scale(Vec3::new(0.92, 0.06, 0.92)),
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
                // Broad overlapping alpine mountain peaks on alternating tiles + rocky foothills
                let has_peak = (tile.x + tile.y) % 2 == 0;
                if !has_peak {
                    let rock_rel = "kaykit/decoration/nature/rock_single_D.gltf";
                    let rot_y = ((tile.x * 19 + tile.y * 43) % 360) as f32 * std::f32::consts::PI / 180.0;
                    if game.assets_dir.join(rock_rel).exists() {
                        commands
                            .spawn((
                                Transform::from_xyz(wx, wy - 0.35, wz)
                                    .with_rotation(Quat::from_rotation_y(rot_y))
                                    .with_scale(Vec3::new(1.9, 1.35, 1.9)),
                                Visibility::default(),
                                WorldAssetRoot(asset_server.load(format!("{}#Scene0", rock_rel))),
                                TileProp,
                            ))
                            .id()
                    } else {
                        commands
                            .spawn((
                                Mesh3d(bank.cone.clone()),
                                MeshMaterial3d(bank.mat_stone.clone()),
                                Transform::from_xyz(wx, wy + 0.1, wz).with_scale(Vec3::new(1.5, 0.9, 1.5)),
                                TileProp,
                            ))
                            .id()
                    }
                } else {
                    let rot_y = ((tile.x * 37 + tile.y * 17) % 360) as f32 * std::f32::consts::PI / 180.0;
                    let is_summit = (tile.x * 3 + tile.y * 5) % 3 == 0 || tile.elevation > 0.72;
                    let peak_h = if is_summit {
                        2.15 + tile.elevation * 1.1
                    } else {
                        1.45 + tile.elevation * 0.75
                    };
                    let base_w = if is_summit { 2.45 } else { 2.05 };
                    commands
                        .spawn((
                            Transform::from_xyz(wx, wy - 0.55, wz)
                                .with_rotation(Quat::from_rotation_y(rot_y)),
                            Visibility::default(),
                            TileProp,
                        ))
                        .with_children(|p| {
                            // Broad rocky ridge
                            p.spawn((
                                Mesh3d(bank.cone.clone()),
                                MeshMaterial3d(bank.mat_stone.clone()),
                                Transform::from_xyz(0.0, peak_h * 0.5, 0.0)
                                    .with_scale(Vec3::new(base_w, peak_h, base_w * 0.92)),
                            ));
                            // Offset secondary shoulder
                            p.spawn((
                                Mesh3d(bank.cone.clone()),
                                MeshMaterial3d(bank.mat_stone.clone()),
                                Transform::from_xyz(0.55, peak_h * 0.34, -0.35)
                                    .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.06, 0.4, -0.09))
                                    .with_scale(Vec3::new(1.75, peak_h * 0.68, 1.65)),
                            ));
                            if is_summit {
                                // Snow-dusted alpine cap
                                p.spawn((
                                    Mesh3d(bank.cone.clone()),
                                    MeshMaterial3d(bank.mat_salt.clone()),
                                    Transform::from_xyz(0.0, peak_h * 0.82, 0.0)
                                        .with_scale(Vec3::new(base_w * 0.38, peak_h * 0.40, base_w * 0.36)),
                                ));
                            }
                        })
                        .id()
                }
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
            _ => {
                // Subtle coastal fish shoal shimmer
                commands
                    .spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(bank.mat_fish.clone()),
                        Transform::from_xyz(wx, 0.01, wz).with_scale(Vec3::new(0.42, 0.015, 0.42)),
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
        TerrainKind::Mountain => [0.42, 0.43, 0.40],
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
