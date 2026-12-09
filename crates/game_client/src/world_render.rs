use crate::state::{AssetBank, CameraRig, GameSim};
use crate::textures::build_procedural_textures;
use bevy::asset::RenderAssetUsages;
use bevy::math::Affine2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use sim_core::{TerrainKind, WorldMap};
use std::collections::HashMap;

#[derive(Component)]
pub struct TerrainMeshMarker;

#[derive(Component)]
pub struct WaterPlaneMarker;

#[derive(Component)]
pub struct TileProp;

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
    rig.focus = Vec3::new(hx as f32 + 1.5, 0.0, hy as f32 - 1.5);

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
        mat_foliage_pine_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.34, 0.16),
            base_color_texture: Some(tex.terrain_albedo.clone()),
            normal_map_texture: Some(tex.terrain_normal.clone()),
            perceptual_roughness: 0.88,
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
            base_color: Color::srgba(0.08, 0.35, 0.56, 0.78),
            normal_map_texture: Some(tex.water_normal.clone()),
            uv_transform: Affine2::from_scale(Vec2::splat(22.0)),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.12,
            metallic: 0.15,
            reflectance: 0.65,
            ..default()
        }),
        mat_fish: materials.add(StandardMaterial {
            base_color: Color::srgba(0.72, 0.94, 1.0, 0.28),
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

    // Animated ocean plane
    let w = game.sim.map.width as f32;
    let h = game.sim.map.height as f32;
    commands.spawn((
        Mesh3d(bank.plane.clone()),
        MeshMaterial3d(bank.mat_water.clone()),
        Transform::from_xyz(w * 0.5, 0.0, h * 0.5).with_scale(Vec3::new(w + 28.0, 1.0, h + 28.0)),
        WaterPlaneMarker,
    ));

    // Smooth PBR terrain mesh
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
    mut water_q: Query<&mut Transform, With<WaterPlaneMarker>>,
) {
    let t_sec = time.elapsed_secs();

    // Gentle ocean breathing tide + scrolling normal ripples
    for mut wt in &mut water_q {
        wt.translation.y = -0.02 + (t_sec * 1.1).sin() * 0.022;
    }
    if let Some(mut water_mat) = materials.get_mut(&bank.mat_water) {
        water_mat.uv_transform = Affine2::from_scale_angle_translation(
            Vec2::splat(22.0),
            0.0,
            Vec2::new(t_sec * 0.025, t_sec * 0.017),
        );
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

    // Sync props (multi-tier trees, boulders, iron veins, salt crystals, cobble roads, fish shoals)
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
                // Cobble/dirt road slab with subtle raised curb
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
                // KayKit CC0 stylized trees if present, else procedural multi-tier trees
                let scale = 1.05 + ((tile.x * 7 + tile.y * 13) % 5) as f32 * 0.12;
                let rot_y = ((tile.x * 19 + tile.y * 31) % 360) as f32 * std::f32::consts::PI / 180.0;
                let tree_rel = if (tile.x + tile.y) % 3 == 0 {
                    "kaykit/decoration/nature/trees_A_medium.gltf"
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
                    let is_pine = (tile.x + tile.y) % 2 == 0;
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
                            if is_pine {
                                p.spawn((
                                    Mesh3d(bank.cone.clone()),
                                    MeshMaterial3d(bank.mat_foliage_pine_dark.clone()),
                                    Transform::from_xyz(0.0, 0.60 * scale, 0.0)
                                        .with_scale(Vec3::new(0.72 * scale, 0.65 * scale, 0.72 * scale)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cone.clone()),
                                    MeshMaterial3d(bank.mat_foliage_pine.clone()),
                                    Transform::from_xyz(0.0, 0.95 * scale, 0.0)
                                        .with_scale(Vec3::new(0.52 * scale, 0.62 * scale, 0.52 * scale)),
                                ));
                            } else {
                                p.spawn((
                                    Mesh3d(bank.sphere.clone()),
                                    MeshMaterial3d(bank.mat_foliage_oak.clone()),
                                    Transform::from_xyz(0.0, 0.72 * scale, 0.0)
                                        .with_scale(Vec3::new(0.68 * scale, 0.56 * scale, 0.68 * scale)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.sphere.clone()),
                                    MeshMaterial3d(bank.mat_foliage_pine.clone()),
                                    Transform::from_xyz(0.14, 0.86 * scale, -0.10)
                                        .with_scale(Vec3::splat(0.42 * scale)),
                                ));
                            }
                        })
                        .id()
                }
            }
            3 => {
                // KayKit CC0 rock outcrop if present, else procedural granite outcrop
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
                                .with_scale(Vec3::splat(1.25)),
                            Visibility::default(),
                            WorldAssetRoot(asset_server.load(format!("{}#Scene0", rock_rel))),
                            TileProp,
                        ))
                        .id()
                } else {
                    commands
                        .spawn((
                            Transform::from_xyz(wx, wy - 0.03, wz),
                            Visibility::default(),
                            TileProp,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(bank.mat_stone.clone()),
                                Transform::from_xyz(-0.08, 0.26, 0.04)
                                    .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.45, 0.12, -0.08))
                                    .with_scale(Vec3::new(0.58, 0.52, 0.52)),
                            ));
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(bank.mat_stone.clone()),
                                Transform::from_xyz(0.20, 0.18, -0.12)
                                    .with_rotation(Quat::from_rotation_y(-0.35))
                                    .with_scale(Vec3::new(0.38, 0.34, 0.36)),
                            ));
                        })
                        .id()
                }
            }
            4 => {
                // Iron ore vein ridge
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
                // Salt crystal dome cluster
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
        TerrainKind::DeepWater => -0.45,
        TerrainKind::Water => -0.18,
        TerrainKind::Sand => 0.05 + elev * 0.18,
        TerrainKind::Mountain => 0.72 + elev * 0.65,
        _ => 0.10 + elev * 0.36,
    }
}

fn terrain_base_color(terrain: TerrainKind, explored: bool) -> [f32; 3] {
    let mut c = match terrain {
        TerrainKind::DeepWater => [0.06, 0.20, 0.36],
        TerrainKind::Water => [0.10, 0.32, 0.48],
        TerrainKind::Sand => [0.85, 0.77, 0.55],
        TerrainKind::Grass => [0.34, 0.58, 0.26],
        TerrainKind::Forest => [0.25, 0.48, 0.21],
        TerrainKind::StoneDeposit => [0.48, 0.50, 0.48],
        TerrainKind::IronDeposit => [0.44, 0.36, 0.32],
        TerrainKind::SaltDeposit => [0.76, 0.80, 0.78],
        TerrainKind::Mountain => [0.46, 0.45, 0.47],
    };
    if !explored {
        c[0] *= 0.25;
        c[1] *= 0.28;
        c[2] *= 0.33;
    }
    c
}

/// Builds a smooth, continuous height-averaged & color-blended island terrain mesh with UVs + normals!
fn build_terrain_mesh(map: &WorldMap) -> Mesh {
    let w = map.width as usize;
    let h = map.height as usize;
    let vw = w + 1;
    let vh = h + 1;

    let mut heights = vec![0.0_f32; vw * vh];
    let mut vert_colors = vec![[0.0_f32; 4]; vw * vh];

    // Average heights & colors across up to 4 adjacent tiles at each grid corner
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
                        let tile = map.get(tx as u16, ty as u16);
                        sum_y += tile_surface_y(tile.terrain, tile.elevation);
                        let c = terrain_base_color(tile.terrain, tile.explored);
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
