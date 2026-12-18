use crate::entity_render::RotorSpin;
use crate::state::AssetBank;
use crate::textures::ProceduralTextures;
use bevy::prelude::*;
use sim_core::{BuildingDef, BuildingEntity};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatKind {
    Fachwerk,
    Timber,
    Shingle,
    Stone,
    Brick,
    Thatch,
    Solar,
    TechPanel,
    Copper,
    Iron,
    Glass,
    WarmWindow,
    CyanGlow,
    Cloth,
    Plain,
    /// A cone of lamplight, drawn only after dark (the sky sets its strength).
    Beam,
}

pub fn get_or_make_pbr_mat(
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
                    perceptual_roughness: 0.82,
                    ..default()
                }),
                MatKind::Shingle => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.shingle_albedo.clone()),
                    normal_map_texture: Some(tex.shingle_normal.clone()),
                    perceptual_roughness: 0.68,
                    ..default()
                }),
                MatKind::Stone => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.stone_albedo.clone()),
                    normal_map_texture: Some(tex.stone_normal.clone()),
                    perceptual_roughness: 0.78,
                    ..default()
                }),
                MatKind::Brick => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.brick_albedo.clone()),
                    normal_map_texture: Some(tex.brick_normal.clone()),
                    perceptual_roughness: 0.76,
                    ..default()
                }),
                MatKind::Thatch => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.thatch_albedo.clone()),
                    normal_map_texture: Some(tex.thatch_normal.clone()),
                    perceptual_roughness: 0.92,
                    ..default()
                }),
                MatKind::Solar => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.solar_albedo.clone()),
                    normal_map_texture: Some(tex.solar_normal.clone()),
                    metallic: 0.42,
                    perceptual_roughness: 0.18,
                    reflectance: 0.75,
                    ..default()
                }),
                MatKind::TechPanel => materials.add(StandardMaterial {
                    base_color: color,
                    base_color_texture: Some(tex.panel_albedo.clone()),
                    normal_map_texture: Some(tex.panel_normal.clone()),
                    metallic: 0.28,
                    perceptual_roughness: 0.36,
                    ..default()
                }),
                MatKind::Copper => materials.add(StandardMaterial {
                    base_color: color,
                    metallic: 0.85,
                    perceptual_roughness: 0.28,
                    ..default()
                }),
                MatKind::Iron => materials.add(StandardMaterial {
                    base_color: color,
                    metallic: 0.78,
                    perceptual_roughness: 0.38,
                    ..default()
                }),
                MatKind::Glass => materials.add(StandardMaterial {
                    base_color: color,
                    metallic: 0.18,
                    perceptual_roughness: 0.08,
                    reflectance: 0.88,
                    ..default()
                }),
                MatKind::WarmWindow => materials.add(StandardMaterial {
                    base_color: color,
                    emissive: LinearRgba::new(rgb[0] * 1.35, rgb[1] * 0.92, rgb[2] * 0.32, 1.0),
                    perceptual_roughness: 0.25,
                    ..default()
                }),
                MatKind::CyanGlow => materials.add(StandardMaterial {
                    base_color: color,
                    emissive: LinearRgba::new(0.25, 1.45, 1.85, 1.0),
                    perceptual_roughness: 0.20,
                    ..default()
                }),
                MatKind::Cloth => materials.add(StandardMaterial {
                    base_color: color,
                    perceptual_roughness: 0.94,
                    ..default()
                }),
                MatKind::Plain => materials.add(StandardMaterial {
                    base_color: color,
                    perceptual_roughness: 0.65,
                    ..default()
                }),
                MatKind::Beam => materials.add(StandardMaterial {
                    base_color: Color::srgba(rgb[0], rgb[1], rgb[2], 0.0),
                    unlit: true,
                    alpha_mode: AlphaMode::Add,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                }),
            }
        })
        .clone()
}

struct Palette {
    fachwerk: Handle<StandardMaterial>,
    plaster: Handle<StandardMaterial>,
    timber: Handle<StandardMaterial>,
    dark_oak: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    dark_stone: Handle<StandardMaterial>,
    brick: Handle<StandardMaterial>,
    roof: Handle<StandardMaterial>,
    thatch: Handle<StandardMaterial>,
    copper: Handle<StandardMaterial>,
    iron: Handle<StandardMaterial>,
    gold_brass: Handle<StandardMaterial>,
    window: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    solar: Handle<StandardMaterial>,
    tech_panel: Handle<StandardMaterial>,
    cyan_glow: Handle<StandardMaterial>,
    fire_glow: Handle<StandardMaterial>,
    salt_white: Handle<StandardMaterial>,
    brine_aqua: Handle<StandardMaterial>,
    turf: Handle<StandardMaterial>,
    crimson: Handle<StandardMaterial>,
    cobalt: Handle<StandardMaterial>,
    saffron: Handle<StandardMaterial>,
    rust_ore: Handle<StandardMaterial>,
    coal_black: Handle<StandardMaterial>,
    slate: Handle<StandardMaterial>,
    sand: Handle<StandardMaterial>,
    wine: Handle<StandardMaterial>,
    leaf_dark: Handle<StandardMaterial>,
    coffee_brown: Handle<StandardMaterial>,
    verdigris: Handle<StandardMaterial>,
    burlap: Handle<StandardMaterial>,
    soot_brick: Handle<StandardMaterial>,
    cast_iron: Handle<StandardMaterial>,
    gas_green: Handle<StandardMaterial>,
    tin: Handle<StandardMaterial>,
    terracotta: Handle<StandardMaterial>,
    roughcast: Handle<StandardMaterial>,
    faience: Handle<StandardMaterial>,
    tile_red: Handle<StandardMaterial>,
    tram_green: Handle<StandardMaterial>,
    skin: Handle<StandardMaterial>,
    bulb_glow: Handle<StandardMaterial>,
    beam: Handle<StandardMaterial>,
}

impl Palette {
    fn build(
        cache: &mut HashMap<(MatKind, [u8; 3]), Handle<StandardMaterial>>,
        materials: &mut Assets<StandardMaterial>,
        tex: &ProceduralTextures,
        wall_rgb: [f32; 3],
        roof_rgb: [f32; 3],
        faction_tint: Option<[f32; 3]>,
    ) -> Self {
        let roof_col = faction_tint
            .map(|f| [roof_rgb[0] * 0.55 + f[0] * 0.45, roof_rgb[1] * 0.55 + f[1] * 0.45, roof_rgb[2] * 0.55 + f[2] * 0.45])
            .unwrap_or(roof_rgb);
        let fire_glow = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.45, 0.10),
            emissive: LinearRgba::new(2.6, 0.72, 0.12, 1.0),
            ..default()
        });
        Self {
            fachwerk: get_or_make_pbr_mat(cache, materials, tex, MatKind::Fachwerk, [0.96, 0.93, 0.87]),
            plaster: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, wall_rgb),
            timber: get_or_make_pbr_mat(cache, materials, tex, MatKind::Timber, [0.80, 0.62, 0.42]),
            dark_oak: get_or_make_pbr_mat(cache, materials, tex, MatKind::Timber, [0.42, 0.28, 0.17]),
            stone: get_or_make_pbr_mat(cache, materials, tex, MatKind::Stone, [0.84, 0.82, 0.78]),
            dark_stone: get_or_make_pbr_mat(cache, materials, tex, MatKind::Stone, [0.54, 0.55, 0.57]),
            brick: get_or_make_pbr_mat(cache, materials, tex, MatKind::Brick, [0.86, 0.46, 0.34]),
            roof: get_or_make_pbr_mat(cache, materials, tex, MatKind::Shingle, roof_col),
            thatch: get_or_make_pbr_mat(cache, materials, tex, MatKind::Thatch, [0.88, 0.78, 0.52]),
            copper: get_or_make_pbr_mat(cache, materials, tex, MatKind::Copper, [0.78, 0.46, 0.28]),
            iron: get_or_make_pbr_mat(cache, materials, tex, MatKind::Iron, [0.44, 0.47, 0.52]),
            gold_brass: get_or_make_pbr_mat(cache, materials, tex, MatKind::Copper, [0.90, 0.74, 0.30]),
            window: get_or_make_pbr_mat(cache, materials, tex, MatKind::WarmWindow, [0.98, 0.84, 0.48]),
            glass: get_or_make_pbr_mat(cache, materials, tex, MatKind::Glass, [0.54, 0.76, 0.88]),
            solar: get_or_make_pbr_mat(cache, materials, tex, MatKind::Solar, [0.95, 0.98, 1.0]),
            tech_panel: get_or_make_pbr_mat(cache, materials, tex, MatKind::TechPanel, [0.94, 0.96, 0.98]),
            cyan_glow: get_or_make_pbr_mat(cache, materials, tex, MatKind::CyanGlow, [0.42, 0.90, 1.0]),
            fire_glow,
            salt_white: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.96, 0.97, 0.99]),
            brine_aqua: get_or_make_pbr_mat(cache, materials, tex, MatKind::Glass, [0.48, 0.84, 0.90]),
            turf: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.34, 0.58, 0.25]),
            crimson: get_or_make_pbr_mat(cache, materials, tex, MatKind::Cloth, [0.82, 0.24, 0.20]),
            cobalt: get_or_make_pbr_mat(cache, materials, tex, MatKind::Cloth, [0.22, 0.50, 0.82]),
            saffron: get_or_make_pbr_mat(cache, materials, tex, MatKind::Cloth, [0.90, 0.70, 0.22]),
            rust_ore: get_or_make_pbr_mat(cache, materials, tex, MatKind::Stone, [0.58, 0.32, 0.24]),
            coal_black: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.16, 0.16, 0.19]),
            slate: get_or_make_pbr_mat(cache, materials, tex, MatKind::Shingle, [0.34, 0.38, 0.42]),
            sand: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.85, 0.78, 0.60]),
            wine: get_or_make_pbr_mat(cache, materials, tex, MatKind::Cloth, [0.42, 0.25, 0.37]),
            leaf_dark: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.22, 0.36, 0.20]),
            coffee_brown: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.36, 0.23, 0.15]),
            verdigris: get_or_make_pbr_mat(cache, materials, tex, MatKind::Copper, [0.44, 0.63, 0.55]),
            burlap: get_or_make_pbr_mat(cache, materials, tex, MatKind::Cloth, [0.66, 0.56, 0.40]),
            soot_brick: get_or_make_pbr_mat(cache, materials, tex, MatKind::Brick, [0.56, 0.34, 0.28]),
            cast_iron: get_or_make_pbr_mat(cache, materials, tex, MatKind::Iron, [0.22, 0.24, 0.25]),
            gas_green: get_or_make_pbr_mat(cache, materials, tex, MatKind::Iron, [0.30, 0.42, 0.36]),
            tin: get_or_make_pbr_mat(cache, materials, tex, MatKind::Iron, [0.74, 0.76, 0.78]),
            terracotta: get_or_make_pbr_mat(cache, materials, tex, MatKind::Brick, [0.78, 0.40, 0.28]),
            roughcast: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.90, 0.86, 0.76]),
            faience: get_or_make_pbr_mat(cache, materials, tex, MatKind::Stone, [0.95, 0.91, 0.82]),
            tile_red: get_or_make_pbr_mat(cache, materials, tex, MatKind::Shingle, [0.64, 0.30, 0.22]),
            tram_green: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.20, 0.40, 0.30]),
            skin: get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.91, 0.76, 0.62]),
            bulb_glow: get_or_make_pbr_mat(cache, materials, tex, MatKind::WarmWindow, [1.0, 0.94, 0.66]),
            beam: get_or_make_pbr_mat(cache, materials, tex, MatKind::Beam, [1.0, 0.90, 0.62]),
        }
    }
}

fn box_part(
    p: &mut ChildSpawnerCommands,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    pos: [f32; 3],
    scale: [f32; 3],
) {
    p.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(pos[0], pos[1], pos[2]).with_scale(Vec3::from_array(scale)),
    ));
}

fn rot_box_part(
    p: &mut ChildSpawnerCommands,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    pos: [f32; 3],
    rot: Quat,
    scale: [f32; 3],
) {
    p.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(pos[0], pos[1], pos[2])
            .with_rotation(rot)
            .with_scale(Vec3::from_array(scale)),
    ));
}

fn cyl_part(
    p: &mut ChildSpawnerCommands,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    pos: [f32; 3],
    scale: [f32; 3],
) {
    box_part(p, mesh, mat, pos, scale);
}

fn gable_part(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    mat: &Handle<StandardMaterial>,
    pos: [f32; 3],
    scale: [f32; 3],
    yaw: f32,
) {
    p.spawn((
        Mesh3d(bank.gable_roof.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(pos[0], pos[1], pos[2])
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(Vec3::from_array(scale)),
    ));
}

fn hip_part(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    mat: &Handle<StandardMaterial>,
    pos: [f32; 3],
    scale: [f32; 3],
    yaw: f32,
) {
    p.spawn((
        Mesh3d(bank.hip_roof.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(pos[0], pos[1], pos[2])
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(Vec3::from_array(scale)),
    ));
}

fn spawn_chimney(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    mat: &Handle<StandardMaterial>,
    cap_mat: &Handle<StandardMaterial>,
    x: f32,
    y_base: f32,
    z: f32,
    height: f32,
    width: f32,
) {
    box_part(p, &bank.cube, mat, [x, y_base + height * 0.5, z], [width, height, width]);
    box_part(
        p,
        &bank.cube,
        cap_mat,
        [x, y_base + height + 0.03, z],
        [width * 1.28, 0.06, width * 1.28],
    );
}

fn spawn_window_grid(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    win_mat: &Handle<StandardMaterial>,
    frame_mat: &Handle<StandardMaterial>,
    z_face: f32,
    y: f32,
    xs: &[f32],
    w: f32,
    h: f32,
) {
    for &x in xs {
        box_part(p, &bank.cube, frame_mat, [x, y, z_face], [w + 0.04, h + 0.04, 0.04]);
        box_part(
            p,
            &bank.cube,
            win_mat,
            [x, y, z_face + if z_face >= 0.0 { 0.015 } else { -0.015 }],
            [w, h, 0.03],
        );
    }
}

fn spawn_crate_barrel_cluster(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    pal: &Palette,
    x: f32,
    y: f32,
    z: f32,
) {
    box_part(p, &bank.cube, &pal.timber, [x, y + 0.12, z], [0.24, 0.24, 0.24]);
    box_part(p, &bank.cube, &pal.dark_oak, [x + 0.25, y + 0.10, z + 0.06], [0.20, 0.20, 0.20]);
    cyl_part(p, &bank.cylinder, &pal.timber, [x - 0.22, y + 0.14, z + 0.12], [0.18, 0.28, 0.18]);
    cyl_part(p, &bank.cylinder, &pal.iron, [x - 0.22, y + 0.19, z + 0.12], [0.19, 0.04, 0.19]);
}

/// Returns the local-space chimney/smoke emitter coordinate aligned to our bespoke architecture.
pub fn building_smoke_offset(b: &BuildingEntity, def: &BuildingDef) -> Option<Vec3> {
    if let Some(ov) = def.smoke_offset {
        return Some(Vec3::new(ov[0], ov[1], ov[2]));
    }
    let w = b.width as f32 * 0.90;
    let d = b.height as f32 * 0.90;
    if b.def_id == "pioneer_house" {
        let tier = b.house.as_ref().map(|h| h.tier_id.as_str()).unwrap_or("pioneers");
        let var = b.id % 3;
        return match (tier, var) {
            ("innovators", _) => None, // Zero-emission solar/electric homes!
            ("engineers", 0) => Some(Vec3::new(0.0, 2.16, 0.0)),
            ("engineers", 1) => Some(Vec3::new(-w * 0.28, 2.40, -d * 0.22)),
            ("engineers", _) => Some(Vec3::new(-w * 0.41, 2.08, -d * 0.04)),
            ("machinists", 0) => Some(Vec3::new(0.0, 2.36, 0.0)),
            ("machinists", 1) => Some(Vec3::new(w * 0.30, 2.34, 0.0)),
            ("machinists", _) => Some(Vec3::new(-w * 0.30, 2.16, -d * 0.20)),
            ("notables", 0) => Some(Vec3::new(w * 0.30, 2.22, 0.0)),
            ("notables", 1) => Some(Vec3::new(-w * 0.26, 2.18, -d * 0.16)),
            ("notables", _) => Some(Vec3::new(w * 0.26, 2.14, -d * 0.20)),
            ("merchants", 0) => Some(Vec3::new(w * 0.24, 2.25, -d * 0.20)),
            ("merchants", 1) => Some(Vec3::new(-w * 0.22, 2.15, -d * 0.18)),
            ("merchants", _) => Some(Vec3::new(w * 0.20, 2.05, -d * 0.22)),
            ("citizens", _) => Some(Vec3::new(w * 0.20, 1.95, -d * 0.16)),
            ("settlers", _) => Some(Vec3::new(w * 0.18, 1.52, -d * 0.16)),
            _ => Some(Vec3::new(w * 0.18, 1.28, -d * 0.15)),
        };
    }
    match b.def_id.as_str() {
        "physician" => Some(Vec3::new(-w * 0.30, 2.20, -d * 0.24)),
        "bathhouse" => Some(Vec3::new(w * 0.38, 1.74, -d * 0.38)),
        "ore_smelter" => Some(Vec3::new(-w * 0.16, 2.25, -d * 0.12)),
        "metal_forge" => Some(Vec3::new(w * 0.26, 2.18, -d * 0.18)),
        "toolmaker" => Some(Vec3::new(w * 0.24, 1.68, -d * 0.20)),
        "brickworks" => Some(Vec3::new(w * 0.28, 2.18, -d * 0.18)),
        "charcoal_burner" => Some(Vec3::new(-w * 0.12, 1.15, -d * 0.05)),
        "brewery" => Some(Vec3::new(w * 0.22, 1.85, -d * 0.16)),
        "salt_works" => Some(Vec3::new(0.0, 1.38, -d * 0.10)),
        "tavern" => Some(Vec3::new(w * 0.22, 2.05, -d * 0.20)),
        "weaver" => Some(Vec3::new(-w * 0.20, 1.48, -d * 0.18)),
        "woodcutter" | "hunter" => Some(Vec3::new(w * 0.20, 1.38, -d * 0.16)),
        "glassworks" => Some(Vec3::new(-w * 0.06, 2.42, -d * 0.04)),
        "printing_house" => Some(Vec3::new(-w * 0.30, 1.90, -d * 0.20)),
        "coffee_roastery" => Some(Vec3::new(w * 0.26, 1.76, -d * 0.30)),
        "coffeehouse" => Some(Vec3::new(w * 0.26, 1.82, -d * 0.26)),
        "paper_mill" => Some(Vec3::new(-w * 0.30, 1.62, -d * 0.24)),
        "engine_works" => Some(Vec3::new(w * 0.40, 2.36, -d * 0.26)),
        "textile_mill" => Some(Vec3::new(w * 0.40, 2.76, d * 0.26)),
        "gasworks" => Some(Vec3::new(-w * 0.36, 2.02, -d * 0.36)),
        "cannery" => Some(Vec3::new(w * 0.18, 1.46, -d * 0.26)),
        "power_station" => Some(Vec3::new(-w * 0.30, 2.86, -d * 0.30)),
        "copper_mine" => Some(Vec3::new(-w * 0.44, 1.62, -d * 0.38)),
        _ => None,
    }
}

/// Height above ground surface where floating warning signs clear the building's roof peak.
pub fn building_warning_height(b: &BuildingEntity, def: &BuildingDef) -> f32 {
    if b.def_id == "pioneer_house" {
        return match b.house.as_ref().map(|h| h.tier_id.as_str()) {
            Some("innovators") => 2.85,
            Some("engineers") => 2.95,
            Some("notables") => 2.95,
            Some("machinists") => 3.05,
            Some("merchants") => 2.90,
            Some("citizens") => 2.55,
            Some("settlers") => 2.15,
            _ => 1.85,
        };
    }
    match b.def_id.as_str() {
        "chapel" => 3.35,
        "data_tower" => 4.20,
        "glassworks" => 2.75,
        "university" => 3.40,
        "observatory" => 2.85,
        "fire_watch" => 2.70,
        "well" => 1.35,
        "physician" => 2.40,
        "shade_tree" => 2.10,
        "box_hedge" => 0.75,
        "flower_bed" => 0.55,
        "fountain" => 1.55,
        "statue" => 2.60,
        "harbour_battery" => 1.85,
        "bathhouse" => 2.25,
        "guildhall" => 3.20,
        "cathedral" => match b.stage {
            0 => 1.30,
            1 => 1.30,
            2 => 2.20,
            3 => 3.10,
            _ => 5.10,
        },
        "great_lighthouse" => 4.60,
        "clockmaker" => 2.55,
        "engine_works" => 2.70,
        "textile_mill" => 3.05,
        "coal_mine" => 2.20,
        "gasworks" => 2.30,
        "copper_mine" => 2.20,
        "power_station" => 2.95,
        "lamp_works" => 2.30,
        "wireless_works" => 3.20,
        "tram_depot" => 1.95,
        "picture_house" => 2.20,
        "department_store" => 2.70,
        "airship_mast" => 3.40,
        "academy" => 2.95,
        "watchtower" => 3.10,
        "ore_mine" | "ore_smelter" | "brickworks" | "metal_forge" => 2.85,
        "marketplace" | "warehouse" | "harbor" | "barracks" | "aerodrome" => 2.65,
        "food_stall" | "cloth_stall" | "salt_stall" | "tech_stall" => 1.65,
        _ => match def.archetype.as_str() {
            "tower" => 3.10,
            "stall" => 1.65,
            _ => 2.35,
        },
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_building_visual(
    commands: &mut Commands,
    bank: &AssetBank,
    cache: &mut HashMap<(MatKind, [u8; 3]), Handle<StandardMaterial>>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    b: &BuildingEntity,
    def: &BuildingDef,
    cx: f32,
    cy: f32,
    cz: f32,
    faction_tint: Option<[f32; 3]>,
) -> Entity {
    let w = b.width as f32 * 0.90;
    let d = b.height as f32 * 0.90;

    let (wall_col, roof_col) = if let Some(house) = &b.house {
        if let Some(tier) = match house.tier_id.as_str() {
            "pioneers" => Some(([0.76, 0.64, 0.48], [0.72, 0.56, 0.34])),
            "settlers" => Some(([0.92, 0.86, 0.75], [0.74, 0.30, 0.22])),
            "citizens" => Some(([0.94, 0.91, 0.84], [0.30, 0.40, 0.56])),
            "merchants" => Some(([0.95, 0.91, 0.82], [0.20, 0.44, 0.42])),
            "notables" => Some(([0.90, 0.84, 0.70], [0.34, 0.38, 0.42])),
            "machinists" => Some(([0.52, 0.32, 0.26], [0.26, 0.27, 0.30])),
            "engineers" => Some(([0.86, 0.78, 0.64], [0.50, 0.26, 0.20])),
            "innovators" => Some(([0.94, 0.96, 0.98], [0.22, 0.28, 0.36])),
            _ => None,
        } {
            tier
        } else {
            (def.color, [0.58, 0.32, 0.22])
        }
    } else {
        (
            def.color,
            [
                (def.color[0] * 0.76).max(0.22),
                (def.color[1] * 0.54).max(0.16),
                (def.color[2] * 0.46).max(0.16),
            ],
        )
    };

    let pal = Palette::build(cache, materials, tex, wall_col, roof_col, faction_tint);

    // Slight deterministic yaw for houses on 2x2 footprints so neighborhoods look organic
    let root_yaw = if b.def_id == "pioneer_house" {
        match b.id % 4 {
            0 => 0.0,
            1 => std::f32::consts::FRAC_PI_2,
            2 => std::f32::consts::PI,
            _ => -std::f32::consts::FRAC_PI_2,
        }
    } else {
        0.0
    };

    commands
        .spawn((
            Transform::from_xyz(cx, cy, cz).with_rotation(Quat::from_rotation_y(root_yaw)),
            Visibility::default(),
        ))
        .with_children(|p| {
            // Crisp architectural plinth foundation
            let plinth_mat = if matches!(
                b.def_id.as_str(),
                "solar_plant" | "silicon_foundry" | "chip_fab" | "electronics_works" | "data_tower" | "aerodrome" | "tech_stall"
            ) || b.house.as_ref().is_some_and(|h| h.tier_id == "innovators")
            {
                &pal.dark_stone
            } else {
                &pal.stone
            };
            box_part(p, &bank.cube, plinth_mat, [0.0, 0.06, 0.0], [w, 0.12, d]);

            if b.def_id == "pioneer_house" {
                let tier = b.house.as_ref().map(|h| h.tier_id.as_str()).unwrap_or("pioneers");
                let variant = b.id % 3;
                spawn_house_variant(p, bank, &pal, tier, variant, w, d);
                return;
            }

            match b.def_id.as_str() {
                "warehouse" => spawn_contor(p, bank, &pal, w, d),
                "harbor" => spawn_shipyard(p, bank, &pal, w, d),
                "marketplace" => spawn_marketplace(p, bank, &pal, w, d),
                "woodcutter" => spawn_woodcutter(p, bank, &pal, w, d),
                "hunter" => spawn_hunter(p, bank, &pal, w, d),
                "stonemason" => spawn_stonemason(p, bank, &pal, w, d),
                "fisher" => spawn_fisher(p, bank, &pal, w, d),
                "sheep_farm" => spawn_sheep_farm(p, bank, &pal, w, d),
                "weaver" => spawn_weaver(p, bank, &pal, w, d),
                "hop_farm" => spawn_hop_farm(p, bank, &pal, w, d),
                "brewery" => spawn_brewery(p, bank, &pal, w, d),
                "charcoal_burner" => spawn_charcoal_burner(p, bank, &pal, w, d),
                "ore_mine" => spawn_ore_mine(p, bank, &pal, w, d),
                "salt_mine" => spawn_salt_mine(p, bank, &pal, w, d),
                "ore_smelter" => spawn_ore_smelter(p, bank, &pal, w, d),
                "toolmaker" => spawn_toolmaker(p, bank, &pal, w, d),
                "brickworks" => spawn_brickworks(p, bank, &pal, w, d),
                "salt_works" => spawn_salt_works(p, bank, &pal, w, d),
                "metal_forge" => spawn_metal_forge(p, bank, &pal, w, d),
                "food_stall" => spawn_stall(p, bank, &pal, "food"),
                "cloth_stall" => spawn_stall(p, bank, &pal, "cloth"),
                "salt_stall" => spawn_stall(p, bank, &pal, "salt"),
                "tech_stall" => spawn_stall(p, bank, &pal, "tech"),
                "chapel" => spawn_chapel(p, bank, &pal, w, d),
                "tavern" => spawn_tavern(p, bank, &pal, w, d),
                "academy" => spawn_academy(p, bank, &pal, w, d),
                "barracks" => spawn_barracks(p, bank, &pal, w, d),
                "archery_range" => spawn_archery_range(p, bank, &pal, w, d),
                "watchtower" => spawn_watchtower(p, bank, &pal, w, d),
                // Digital / Modern Age pack buildings
                "solar_plant" => spawn_solar_plant(p, bank, &pal, w, d),
                "silicon_foundry" => spawn_silicon_foundry(p, bank, &pal, w, d),
                "chip_fab" => spawn_chip_fab(p, bank, &pal, w, d),
                "electronics_works" => spawn_electronics_works(p, bank, &pal, w, d),
                "data_tower" => spawn_data_tower(p, bank, &pal, w, d),
                "aerodrome" => spawn_aerodrome(p, bank, &pal, w, d),
                // Age of Manufactories pack buildings
                "sand_pit" => spawn_sand_pit(p, bank, &pal, w, d),
                "glassworks" => spawn_glassworks(p, bank, &pal, w, d),
                "paper_mill" => spawn_paper_mill(p, bank, &pal, w, d),
                "printing_house" => spawn_printing_house(p, bank, &pal, w, d),
                "clockmaker" => spawn_clockmaker(p, bank, &pal, w, d),
                "coffee_plantation" => spawn_coffee_plantation(p, bank, &pal, w, d),
                "coffee_roastery" => spawn_coffee_roastery(p, bank, &pal, w, d),
                "coffeehouse" => spawn_coffeehouse(p, bank, &pal, w, d),
                "emporium" => spawn_emporium(p, bank, &pal, w, d),
                "university" => spawn_university(p, bank, &pal, w, d),
                "great_lighthouse" => spawn_great_lighthouse(p, bank, &pal, w, d),
                "observatory" => spawn_observatory(p, bank, &pal, w, d),
                "fire_watch" => spawn_fire_watch(p, bank, &pal, w, d, b.id),
                "well" => spawn_well(p, bank, &pal),
                "physician" => spawn_physician(p, bank, &pal, w, d),
                "shade_tree" => spawn_shade_tree(p, bank, &pal),
                "box_hedge" => spawn_box_hedge(p, bank, &pal),
                "flower_bed" => spawn_flower_bed(p, bank, &pal),
                "fountain" => spawn_fountain(p, bank, &pal, w, d),
                "statue" => spawn_statue(p, bank, &pal, w, d),
                "harbour_battery" => spawn_harbour_battery(p, bank, &pal, w, d, b.id),
                "bathhouse" => spawn_bathhouse(p, bank, &pal, w, d),
                "cathedral" => spawn_cathedral(p, bank, &pal, w, d, b.id, b.stage as usize, b.raising > 0.0),
                "guildhall" => spawn_guildhall(p, bank, &pal, w, d),
                // Age of Steam pack buildings
                "coal_mine" => spawn_coal_mine(p, bank, &pal, w, d),
                "engine_works" => spawn_engine_works(p, bank, &pal, w, d),
                "textile_mill" => spawn_textile_mill(p, bank, &pal, w, d),
                "gasworks" => spawn_gasworks(p, bank, &pal, w, d),
                "cannery" => spawn_cannery(p, bank, &pal, w, d),
                "market_hall" => spawn_market_hall(p, bank, &pal, w, d),
                // Electric Age pack buildings
                "copper_mine" => spawn_copper_mine(p, bank, &pal, w, d),
                "power_station" => spawn_power_station(p, bank, &pal, w, d),
                "lamp_works" => spawn_lamp_works(p, bank, &pal, w, d),
                "wireless_works" => spawn_wireless_works(p, bank, &pal, w, d),
                "tram_depot" => spawn_tram_depot(p, bank, &pal, w, d),
                "picture_house" => spawn_picture_house(p, bank, &pal, w, d),
                "department_store" => spawn_department_store(p, bank, &pal, w, d),
                "airship_mast" => spawn_airship_mast(p, bank, &pal, w, d),
                // Custom pack fallback keyed by archetype
                _ => spawn_generic_archetype(p, bank, &pal, &def.archetype, w, d),
            }
        })
        .id()
}

// =========================================================================
// HOUSES: 3 Distinct Architectural Variants per Tier (Never castles!)
// =========================================================================
fn spawn_house_variant(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    pal: &Palette,
    tier: &str,
    variant: u32,
    w: f32,
    d: f32,
) {
    match tier {
        "pioneers" => match variant {
            0 => {
                // Log cabin + thatch gable + porch & firewood
                box_part(p, &bank.cube, &pal.timber, [0.0, 0.36, -0.05], [w * 0.72, 0.48, d * 0.62]);
                gable_part(p, bank, &pal.thatch, [0.0, 0.60, -0.05], [w * 0.80, 0.44, d * 0.70], 0.0);
                // Porch awning & log posts
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.14, d * 0.30], [w * 0.56, 0.06, 0.30]);
                for px in [-w * 0.24, w * 0.24] {
                    cyl_part(p, &bank.cylinder, &pal.dark_oak, [px, 0.30, d * 0.38], [0.06, 0.32, 0.06]);
                }
                rot_box_part(
                    p,
                    &bank.cube,
                    &pal.timber,
                    [0.0, 0.46, d * 0.32],
                    Quat::from_rotation_x(0.30),
                    [w * 0.60, 0.05, 0.34],
                );
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.28, d * 0.26], [0.22, 0.32, 0.04]);
                spawn_chimney(p, bank, &pal.stone, &pal.dark_stone, w * 0.20, 0.62, -d * 0.18, 0.58, 0.16);
                cyl_part(p, &bank.cylinder, &pal.timber, [-w * 0.34, 0.20, d * 0.16], [0.16, 0.22, 0.16]);
            }
            1 => {
                // L-shaped frontier cottage + hipped thatch roof + lean-to woodshed
                box_part(p, &bank.cube, &pal.plaster, [-0.08, 0.35, 0.0], [w * 0.62, 0.46, d * 0.66]);
                hip_part(p, bank, &pal.thatch, [-0.08, 0.58, 0.0], [w * 0.72, 0.42, d * 0.74], 0.0);
                // Side wing / shed
                box_part(p, &bank.cube, &pal.timber, [w * 0.24, 0.28, d * 0.10], [w * 0.28, 0.32, d * 0.42]);
                gable_part(p, bank, &pal.thatch, [w * 0.24, 0.44, d * 0.10], [w * 0.32, 0.24, d * 0.46], std::f32::consts::FRAC_PI_2);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.33, 0.36, &[-0.18, 0.06], 0.15, 0.16);
                spawn_chimney(p, bank, &pal.stone, &pal.dark_stone, -w * 0.20, 0.60, -d * 0.18, 0.54, 0.15);
            }
            _ => {
                // Steep-pitched pioneer homestead + dormer + garden fence
                box_part(p, &bank.cube, &pal.timber, [0.0, 0.34, 0.0], [w * 0.68, 0.44, d * 0.64]);
                gable_part(p, bank, &pal.thatch, [0.0, 0.56, 0.0], [w * 0.76, 0.50, d * 0.72], std::f32::consts::FRAC_PI_2);
                box_part(p, &bank.cube, &pal.plaster, [0.0, 0.66, d * 0.18], [0.28, 0.22, 0.24]);
                box_part(p, &bank.cube, &pal.window, [0.0, 0.68, d * 0.30], [0.14, 0.14, 0.03]);
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.27, d * 0.32], [0.20, 0.30, 0.04]);
                spawn_chimney(p, bank, &pal.stone, &pal.dark_stone, w * 0.18, 0.58, -d * 0.14, 0.58, 0.15);
                // Small front picket fence
                box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.26, 0.18, d * 0.42], [0.28, 0.14, 0.04]);
                box_part(p, &bank.cube, &pal.dark_oak, [w * 0.26, 0.18, d * 0.42], [0.28, 0.14, 0.04]);
            }
        },
        "settlers" => match variant {
            0 => {
                // Classic gable-front plaster & terracotta cottage with shutters
                box_part(p, &bank.cube, &pal.fachwerk, [0.0, 0.44, 0.0], [w * 0.74, 0.64, d * 0.70]);
                gable_part(p, bank, &pal.roof, [0.0, 0.76, 0.0], [w * 0.82, 0.50, d * 0.78], 0.0);
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.30, d * 0.35], [0.22, 0.36, 0.05]);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.35, 0.56, &[-0.22, 0.22], 0.16, 0.18);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, -d * 0.35, 0.56, &[-0.22, 0.22], 0.16, 0.18);
                spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.20, 0.78, -d * 0.16, 0.62, 0.17);
            }
            1 => {
                // Cross-gabled village home with stone plinth + porch steps
                box_part(p, &bank.cube, &pal.plaster, [0.0, 0.42, -0.04], [w * 0.74, 0.60, d * 0.56]);
                gable_part(p, bank, &pal.roof, [0.0, 0.72, -0.04], [w * 0.80, 0.46, d * 0.62], std::f32::consts::FRAC_PI_2);
                // Intersecting front wing
                box_part(p, &bank.cube, &pal.fachwerk, [0.12, 0.40, d * 0.16], [w * 0.42, 0.56, d * 0.36]);
                gable_part(p, bank, &pal.roof, [0.12, 0.68, d * 0.16], [w * 0.48, 0.40, d * 0.42], 0.0);
                box_part(p, &bank.cube, &pal.dark_oak, [0.12, 0.28, d * 0.34], [0.20, 0.32, 0.04]);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.24, 0.48, &[-0.32], 0.16, 0.18);
                spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, -w * 0.22, 0.72, -d * 0.14, 0.62, 0.16);
            }
            _ => {
                // Hipped-roof timber & plaster settler house with side dormer
                box_part(p, &bank.cube, &pal.fachwerk, [0.0, 0.43, 0.0], [w * 0.72, 0.62, d * 0.68]);
                hip_part(p, bank, &pal.roof, [0.0, 0.74, 0.0], [w * 0.82, 0.48, d * 0.78], std::f32::consts::FRAC_PI_2);
                // Dormer
                box_part(p, &bank.cube, &pal.plaster, [0.0, 0.84, d * 0.20], [0.30, 0.24, 0.26]);
                gable_part(p, bank, &pal.roof, [0.0, 0.96, d * 0.20], [0.34, 0.18, 0.28], 0.0);
                box_part(p, &bank.cube, &pal.window, [0.0, 0.84, d * 0.33], [0.16, 0.14, 0.03]);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.34, 0.42, &[-0.24, 0.24], 0.15, 0.18);
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.28, d * 0.34], [0.22, 0.34, 0.05]);
                spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.22, 0.74, -d * 0.18, 0.64, 0.16);
            }
        },
        "citizens" => match variant {
            0 => {
                // 2-story overhanging Fachwerk urban townhouse
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.38, 0.0], [w * 0.74, 0.52, d * 0.70]);
                // Overhanging upper jetty story
                box_part(p, &bank.cube, &pal.fachwerk, [0.0, 0.90, 0.02], [w * 0.82, 0.54, d * 0.78]);
                gable_part(p, bank, &pal.roof, [0.0, 1.17, 0.02], [w * 0.88, 0.58, d * 0.84], 0.0);
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.30, d * 0.35], [0.24, 0.38, 0.05]);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.35, 0.40, &[-0.32, 0.32], 0.15, 0.20);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.41, 0.92, &[-0.34, 0.0, 0.34], 0.16, 0.22);
                spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.22, 1.18, -d * 0.16, 0.68, 0.18);
            }
            1 => {
                // Twin-gabled burgher townhouse with dormer & side wing
                box_part(p, &bank.cube, &pal.fachwerk, [-0.12, 0.62, 0.0], [w * 0.58, 1.00, d * 0.72]);
                gable_part(p, bank, &pal.roof, [-0.12, 1.12, 0.0], [w * 0.64, 0.52, d * 0.78], 0.0);
                box_part(p, &bank.cube, &pal.plaster, [w * 0.22, 0.50, 0.06], [w * 0.34, 0.76, d * 0.56]);
                gable_part(p, bank, &pal.roof, [w * 0.22, 0.88, 0.06], [w * 0.38, 0.40, d * 0.62], std::f32::consts::FRAC_PI_2);
                box_part(p, &bank.cube, &pal.dark_oak, [-0.12, 0.30, d * 0.36], [0.24, 0.38, 0.05]);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.36, 0.82, &[-0.34, 0.08], 0.16, 0.22);
                spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, -w * 0.24, 1.12, -d * 0.18, 0.68, 0.17);
            }
            _ => {
                // Wide double-bay Citizen townhome with central dormer & timber arcade
                box_part(p, &bank.cube, &pal.fachwerk, [0.0, 0.60, 0.0], [w * 0.82, 0.96, d * 0.68]);
                hip_part(p, bank, &pal.roof, [0.0, 1.08, 0.0], [w * 0.90, 0.54, d * 0.76], std::f32::consts::FRAC_PI_2);
                box_part(p, &bank.cube, &pal.fachwerk, [0.0, 1.18, d * 0.20], [0.42, 0.30, 0.30]);
                gable_part(p, bank, &pal.roof, [0.0, 1.33, d * 0.20], [0.48, 0.26, 0.34], 0.0);
                box_part(p, &bank.cube, &pal.window, [0.0, 1.18, d * 0.35], [0.20, 0.18, 0.03]);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.34, 0.42, &[-0.38, 0.38], 0.16, 0.22);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.34, 0.84, &[-0.38, 0.0, 0.38], 0.16, 0.22);
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.30, d * 0.34], [0.24, 0.38, 0.05]);
                spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.24, 1.10, -d * 0.14, 0.70, 0.18);
            }
        },
        "merchants" => match variant {
            0 => {
                // Hanseatic Stepped-Gable Brick Merchant Townhouse (NO CASTLES!)
                box_part(p, &bank.cube, &pal.brick, [0.0, 0.74, 0.0], [w * 0.80, 1.24, d * 0.74]);
                // Cream stone corner quoins & floor belt course
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.74, 0.0], [w * 0.83, 0.07, d * 0.77]);
                gable_part(p, bank, &pal.roof, [0.0, 1.36, 0.0], [w * 0.84, 0.62, d * 0.78], 0.0);
                // Ornate 4-step Dutch/Hanseatic front & back stepped gable wall
                for step in 0..4 {
                    let s = step as f32;
                    let sw = w * (0.78 - s * 0.17);
                    let sy = 1.40 + s * 0.16;
                    box_part(p, &bank.cube, &pal.brick, [0.0, sy, d * 0.37], [sw, 0.16, 0.08]);
                    box_part(p, &bank.cube, &pal.stone, [0.0, sy + 0.08, d * 0.37], [sw + 0.04, 0.04, 0.10]);
                }
                // Arched entrance & wrought-iron upper balcony
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.32, d * 0.37], [0.28, 0.42, 0.06]);
                box_part(p, &bank.cube, &pal.iron, [0.0, 0.78, d * 0.42], [0.54, 0.14, 0.12]);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.37, 0.46, &[-0.42, 0.42], 0.17, 0.26);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.37, 1.04, &[-0.40, 0.0, 0.40], 0.17, 0.26);
                box_part(p, &bank.cube, &pal.window, [0.0, 1.54, d * 0.41], [0.18, 0.22, 0.04]);
                spawn_chimney(p, bank, &pal.brick, &pal.stone, w * 0.24, 1.42, -d * 0.20, 0.72, 0.18);
                spawn_chimney(p, bank, &pal.brick, &pal.stone, -w * 0.24, 1.42, -d * 0.20, 0.72, 0.18);
            }
            1 => {
                // Flemish Renaissance Curved-Gable Merchant Rowhouse with Arcade Portico
                box_part(p, &bank.cube, &pal.plaster, [0.0, 0.72, 0.0], [w * 0.84, 1.20, d * 0.72]);
                hip_part(p, bank, &pal.roof, [0.0, 1.32, 0.0], [w * 0.90, 0.56, d * 0.78], std::f32::consts::FRAC_PI_2);
                // Ornate front bell-gable dormer & copper finial
                box_part(p, &bank.cube, &pal.plaster, [0.0, 1.48, d * 0.26], [0.62, 0.34, 0.28]);
                gable_part(p, bank, &pal.copper, [0.0, 1.65, d * 0.26], [0.68, 0.28, 0.32], 0.0);
                cyl_part(p, &bank.cylinder, &pal.gold_brass, [0.0, 1.98, d * 0.26], [0.05, 0.24, 0.05]);
                // Ground-floor pillared arcade porch
                for px in [-w * 0.34, -w * 0.12, w * 0.12, w * 0.34] {
                    cyl_part(p, &bank.cylinder, &pal.stone, [px, 0.38, d * 0.40], [0.10, 0.52, 0.10]);
                }
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.65, d * 0.40], [w * 0.84, 0.08, 0.16]);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.36, 1.02, &[-0.44, 0.0, 0.44], 0.18, 0.28);
                box_part(p, &bank.cube, &pal.window, [0.0, 1.48, d * 0.40], [0.20, 0.20, 0.03]);
                spawn_chimney(p, bank, &pal.brick, &pal.stone, -w * 0.22, 1.38, -d * 0.18, 0.68, 0.17);
            }
            _ => {
                // Grand Urban Courtyard Merchant Manor-House (L-shaped, pitched slate roofs)
                box_part(p, &bank.cube, &pal.plaster, [-w * 0.08, 0.70, -d * 0.10], [w * 0.72, 1.16, d * 0.56]);
                gable_part(p, bank, &pal.roof, [-w * 0.08, 1.28, -d * 0.10], [w * 0.78, 0.54, d * 0.62], std::f32::consts::FRAC_PI_2);
                // Forward street wing
                box_part(p, &bank.cube, &pal.brick, [w * 0.20, 0.64, d * 0.18], [w * 0.44, 1.04, d * 0.44]);
                gable_part(p, bank, &pal.roof, [w * 0.20, 1.16, d * 0.18], [w * 0.50, 0.44, d * 0.50], 0.0);
                // Courtyard garden hedge & paved terrace
                box_part(p, &bank.cube, &pal.turf, [-w * 0.22, 0.18, d * 0.26], [w * 0.34, 0.14, d * 0.24]);
                box_part(p, &bank.cube, &pal.dark_oak, [w * 0.20, 0.32, d * 0.40], [0.24, 0.40, 0.05]);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.40, 0.86, &[w * 0.08, w * 0.32], 0.15, 0.24);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.18, 0.90, &[-w * 0.26], 0.18, 0.26);
                spawn_chimney(p, bank, &pal.brick, &pal.stone, -w * 0.24, 1.32, -d * 0.18, 0.64, 0.17);
            }
        },
        // Engineers (Electric Age): garden-city pairs, mansion blocks and an Arts and Crafts villa
        "engineers" => match variant {
            0 => {
                // Semi-detached pair: brick below, roughcast above, two-storey bays, a tiled hip roof
                box_part(p, &bank.cube, &pal.terracotta, [0.0, 0.42, 0.0], [w * 0.84, 0.60, d * 0.64]);
                box_part(p, &bank.cube, &pal.roughcast, [0.0, 1.02, 0.0], [w * 0.84, 0.60, d * 0.64]);
                box_part(p, &bank.cube, &pal.faience, [0.0, 0.73, 0.0], [w * 0.86, 0.04, d * 0.66]);
                hip_part(p, bank, &pal.tile_red, [0.0, 1.32, 0.0], [d * 0.72, 0.50, w * 0.90], std::f32::consts::FRAC_PI_2);
                spawn_chimney(p, bank, &pal.terracotta, &pal.faience, 0.0, 1.40, 0.0, 0.62, 0.26);
                let front = d * 0.32;
                for side in [-1.0_f32, 1.0] {
                    let bx = side * w * 0.24;
                    // Bay window rising through both floors under its own little roof
                    box_part(p, &bank.cube, &pal.salt_white, [bx, 0.78, front + 0.06], [0.42, 1.10, 0.14]);
                    box_part(p, &bank.cube, &pal.window, [bx, 0.52, front + 0.135], [0.34, 0.30, 0.02]);
                    box_part(p, &bank.cube, &pal.window, [bx, 1.04, front + 0.135], [0.34, 0.30, 0.02]);
                    for mx in [bx - 0.09, bx + 0.09] {
                        box_part(p, &bank.cube, &pal.salt_white, [mx, 0.78, front + 0.14], [0.025, 1.00, 0.02]);
                    }
                    box_part(p, &bank.cube, &pal.tile_red, [bx, 1.36, front + 0.06], [0.46, 0.06, 0.18]);
                    // Front door near the party wall, under a tiled porch hood
                    let dx = side * w * 0.07;
                    box_part(p, &bank.cube, &pal.tram_green, [dx, 0.38, front + 0.005], [0.14, 0.34, 0.02]);
                    box_part(p, &bank.cube, &pal.tile_red, [dx, 0.62, front + 0.07], [0.20, 0.04, 0.14]);
                    spawn_window_grid(p, bank, &pal.window, &pal.salt_white, front, 1.04, &[dx], 0.10, 0.20);
                }
                // Privet hedge along the front gardens
                box_part(p, &bank.cube, &pal.leaf_dark, [-w * 0.24, 0.22, d * 0.46], [w * 0.30, 0.16, 0.08]);
                box_part(p, &bank.cube, &pal.leaf_dark, [w * 0.24, 0.22, d * 0.46], [w * 0.30, 0.16, 0.08]);
                spawn_aerial(p, bank, pal, w * 0.26, 1.62, -d * 0.12);
                spawn_electric_lamp(p, bank, pal, [w * 0.44, d * 0.44]);
            }
            1 => {
                // Mansion block: red brick with white bands and a domed corner turret
                box_part(p, &bank.cube, &pal.terracotta, [-w * 0.04, 1.02, -d * 0.02], [w * 0.76, 1.80, d * 0.68]);
                for y in [0.58_f32, 1.04, 1.50] {
                    box_part(p, &bank.cube, &pal.faience, [-w * 0.04, y, -d * 0.02], [w * 0.78, 0.04, d * 0.70]);
                }
                box_part(p, &bank.cube, &pal.faience, [-w * 0.04, 1.94, -d * 0.02], [w * 0.80, 0.07, d * 0.72]);
                hip_part(p, bank, &pal.tile_red, [-w * 0.04, 1.97, -d * 0.02], [d * 0.66, 0.30, w * 0.74], std::f32::consts::FRAC_PI_2);
                spawn_chimney(p, bank, &pal.terracotta, &pal.faience, -w * 0.28, 1.97, -d * 0.22, 0.38, 0.18);
                spawn_chimney(p, bank, &pal.terracotta, &pal.faience, w * 0.16, 1.97, -d * 0.22, 0.38, 0.18);
                let front = d * 0.32;
                let xs = [-w * 0.32, -w * 0.16, w * 0.0];
                spawn_window_grid(p, bank, &pal.window, &pal.faience, front, 0.82, &xs, 0.13, 0.26);
                spawn_window_grid(p, bank, &pal.window, &pal.faience, front, 1.28, &xs, 0.13, 0.26);
                spawn_window_grid(p, bank, &pal.window, &pal.faience, front, 1.72, &xs, 0.13, 0.22);
                spawn_window_grid(p, bank, &pal.window, &pal.faience, front, 0.38, &[-w * 0.32, w * 0.0], 0.13, 0.24);
                box_part(p, &bank.cube, &pal.faience, [-w * 0.16, 0.36, front + 0.005], [0.26, 0.44, 0.03]);
                box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.16, 0.34, front + 0.02], [0.18, 0.38, 0.02]);
                // Corner turret
                let tx = w * 0.32;
                let tz = d * 0.26;
                cyl_part(p, &bank.cylinder, &pal.terracotta, [tx, 1.10, tz], [0.46, 1.96, 0.46]);
                for y in [0.58_f32, 1.04, 1.50, 1.96] {
                    cyl_part(p, &bank.cylinder, &pal.faience, [tx, y, tz], [0.48, 0.04, 0.48]);
                }
                p.spawn((
                    Mesh3d(bank.dome.clone()),
                    MeshMaterial3d(pal.verdigris.clone()),
                    Transform::from_xyz(tx, 2.08, tz).with_scale(Vec3::new(0.48, 0.40, 0.48)),
                ));
                cyl_part(p, &bank.cylinder, &pal.gold_brass, [tx, 2.36, tz], [0.03, 0.16, 0.03]);
                for y in [0.82_f32, 1.28, 1.72] {
                    box_part(p, &bank.cube, &pal.window, [tx, y, tz + 0.225], [0.12, 0.22, 0.02]);
                    box_part(p, &bank.cube, &pal.window, [tx + 0.225, y, tz], [0.02, 0.22, 0.12]);
                }
                spawn_aerial(p, bank, pal, -w * 0.10, 2.20, d * 0.04);
                spawn_electric_lamp(p, bank, pal, [-w * 0.44, d * 0.44]);
            }
            _ => {
                // Arts and Crafts villa: brick below, roughcast and timbers above, a big chimney
                let x0 = -w * 0.10;
                let z0 = -d * 0.08;
                let front = z0 + d * 0.31;
                box_part(p, &bank.cube, &pal.terracotta, [x0, 0.42, z0], [w * 0.60, 0.60, d * 0.62]);
                box_part(p, &bank.cube, &pal.roughcast, [x0, 0.98, z0 + 0.02], [w * 0.62, 0.52, d * 0.64]);
                gable_part(p, bank, &pal.tile_red, [x0, 1.24, z0 + 0.02], [w * 0.70, 0.70, d * 0.72], 0.0);
                // Timbers on the upper floor and gable
                for tx in [-0.24_f32, -0.12, 0.0, 0.12, 0.24] {
                    box_part(p, &bank.cube, &pal.dark_oak, [x0 + tx, 0.98, front + 0.035], [0.035, 0.50, 0.02]);
                }
                box_part(p, &bank.cube, &pal.dark_oak, [x0, 1.23, front + 0.035], [w * 0.62, 0.04, 0.02]);
                box_part(p, &bank.cube, &pal.dark_oak, [x0, 1.46, front + 0.035], [w * 0.30, 0.035, 0.02]);
                box_part(p, &bank.cube, &pal.dark_oak, [x0, 1.40, front + 0.035], [0.035, 0.28, 0.02]);
                spawn_window_grid(p, bank, &pal.window, &pal.salt_white, front + 0.04, 0.98, &[x0 - 0.18, x0 + 0.18], 0.16, 0.18);
                spawn_window_grid(p, bank, &pal.window, &pal.salt_white, front, 0.46, &[x0 - 0.20], 0.24, 0.22);
                // Round-arched porch
                box_part(p, &bank.cube, &pal.dark_oak, [x0 + 0.18, 0.38, front + 0.005], [0.16, 0.36, 0.02]);
                gable_part(p, bank, &pal.tile_red, [x0 + 0.18, 0.62, front + 0.08], [0.30, 0.16, 0.18], 0.0);
                // Tall side chimney
                spawn_chimney(p, bank, &pal.terracotta, &pal.faience, x0 - w * 0.33, 0.12, z0 + 0.04, 1.90, 0.24);
                // Low garden wing with a catslide roof
                let gx = w * 0.30;
                box_part(p, &bank.cube, &pal.roughcast, [gx, 0.38, z0 - 0.10], [w * 0.26, 0.52, d * 0.44]);
                rot_box_part(p, &bank.cube, &pal.tile_red, [gx, 0.74, z0 - 0.10], Quat::from_rotation_z(-0.42), [w * 0.32, 0.04, d * 0.48]);
                // The family's motor car in the drive
                spawn_motor_car(p, bank, pal, [w * 0.30, 0.12, d * 0.30]);
                spawn_electric_lamp(p, bank, pal, [-w * 0.44, d * 0.44]);
            }
        },
        // Machinists (Age of Steam): soot-brick terraces, tenements and a foreman's villa
        "machinists" => match variant {
            0 => {
                // A pair of terraced houses under one roof, sharing a chimney stack
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.20, 0.0], [w * 0.84, 0.16, d * 0.70]);
                box_part(p, &bank.cube, &pal.soot_brick, [0.0, 0.90, 0.0], [w * 0.82, 1.44, d * 0.68]);
                for y in [0.66_f32, 1.14] {
                    box_part(p, &bank.cube, &pal.stone, [0.0, y, 0.0], [w * 0.84, 0.04, d * 0.70]);
                }
                gable_part(p, bank, &pal.slate, [0.0, 1.62, 0.0], [d * 0.74, 0.46, w * 0.86], std::f32::consts::FRAC_PI_2);
                box_part(p, &bank.cube, &pal.soot_brick, [0.0, 1.98, 0.0], [0.42, 0.42, 0.22]);
                box_part(p, &bank.cube, &pal.stone, [0.0, 2.20, 0.0], [0.46, 0.04, 0.26]);
                for px in [-0.15_f32, -0.05, 0.05, 0.15] {
                    cyl_part(p, &bank.cylinder, &pal.roof, [px, 2.28, 0.0], [0.06, 0.12, 0.06]);
                }
                cyl_part(p, &bank.cylinder, &pal.cast_iron, [0.0, 0.90, d * 0.35], [0.04, 1.40, 0.04]);
                for hx in [-w * 0.30, w * 0.30] {
                    box_part(p, &bank.cube, &pal.dark_oak, [hx, 0.40, d * 0.345], [0.20, 0.38, 0.04]);
                    box_part(p, &bank.cube, &pal.window, [hx, 0.62, d * 0.35], [0.18, 0.05, 0.02]);
                    box_part(p, &bank.cube, &pal.stone, [hx, 0.14, d * 0.38], [0.26, 0.06, 0.10]);
                }
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.345, 0.44, &[-w * 0.10, w * 0.10], 0.18, 0.26);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.345, 0.90, &[-w * 0.30, -w * 0.10, w * 0.10, w * 0.30], 0.15, 0.26);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.345, 1.36, &[-w * 0.30, -w * 0.10, w * 0.10, w * 0.30], 0.15, 0.20);
                // Roof lights on the front slope
                for rx in [-w * 0.22, w * 0.22] {
                    rot_box_part(p, &bank.cube, &pal.glass, [rx, 1.87, d * 0.17], Quat::from_rotation_x(0.60), [0.22, 0.03, 0.18]);
                }
                spawn_gas_lamp(p, bank, pal, [w * 0.42, d * 0.44]);
            }
            1 => {
                // Tenement block with cast-iron balconies and stone quoins
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.20, 0.0], [w * 0.84, 0.16, d * 0.72]);
                box_part(p, &bank.cube, &pal.soot_brick, [0.0, 1.00, 0.0], [w * 0.80, 1.64, d * 0.70]);
                for qx in [-w * 0.40, w * 0.40] {
                    box_part(p, &bank.cube, &pal.stone, [qx, 1.00, d * 0.35], [0.08, 1.64, 0.04]);
                }
                box_part(p, &bank.cube, &pal.stone, [0.0, 1.84, 0.0], [w * 0.84, 0.06, d * 0.74]);
                hip_part(p, bank, &pal.slate, [0.0, 1.87, 0.0], [d * 0.74, 0.34, w * 0.84], std::f32::consts::FRAC_PI_2);
                spawn_chimney(p, bank, &pal.soot_brick, &pal.stone, -w * 0.30, 1.86, 0.0, 0.42, 0.20);
                spawn_chimney(p, bank, &pal.soot_brick, &pal.stone, w * 0.30, 1.86, 0.0, 0.42, 0.20);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.355, 0.46, &[-0.46, 0.46], 0.16, 0.26);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.355, 0.94, &[-0.46, 0.0, 0.46], 0.16, 0.28);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.355, 1.40, &[-0.46, 0.0, 0.46], 0.16, 0.26);
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.40, d * 0.355], [0.22, 0.40, 0.04]);
                for by in [0.74_f32, 1.20] {
                    box_part(p, &bank.cube, &pal.stone, [0.0, by, d * 0.40], [w * 0.70, 0.04, 0.12]);
                    box_part(p, &bank.cube, &pal.cast_iron, [0.0, by + 0.08, d * 0.455], [w * 0.70, 0.12, 0.02]);
                    for ex in [-w * 0.35, w * 0.35] {
                        box_part(p, &bank.cube, &pal.cast_iron, [ex, by + 0.08, d * 0.40], [0.02, 0.12, 0.12]);
                    }
                }
            }
            _ => {
                // Foreman's villa: gable to the street, bargeboards, bay window and a glass conservatory
                let x0 = -w * 0.08;
                let front = -d * 0.04 + d * 0.32;
                box_part(p, &bank.cube, &pal.stone, [x0, 0.20, -d * 0.04], [w * 0.62, 0.16, d * 0.66]);
                box_part(p, &bank.cube, &pal.soot_brick, [x0, 0.80, -d * 0.04], [w * 0.60, 1.20, d * 0.64]);
                box_part(p, &bank.cube, &pal.stone, [x0, 0.64, -d * 0.04], [w * 0.62, 0.04, d * 0.66]);
                gable_part(p, bank, &pal.slate, [x0, 1.40, -d * 0.04], [w * 0.66, 0.62, d * 0.70], 0.0);
                let half = w * 0.33;
                let edge_len = (half * half + 0.62 * 0.62).sqrt();
                let edge_ang = (0.62_f32 / half).atan();
                for side in [-1.0_f32, 1.0] {
                    rot_box_part(
                        p,
                        &bank.cube,
                        &pal.salt_white,
                        [x0 + side * half * 0.5, 1.71, front + 0.035],
                        Quat::from_rotation_z(-side * edge_ang),
                        [edge_len, 0.05, 0.03],
                    );
                }
                box_part(p, &bank.cube, &pal.stone, [x0, 0.50, front + 0.06], [0.50, 0.56, 0.16]);
                box_part(p, &bank.cube, &pal.glass, [x0, 0.50, front + 0.145], [0.42, 0.44, 0.02]);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, front + 0.005, 1.02, &[x0], 0.18, 0.28);
                box_part(p, &bank.cube, &pal.window, [x0, 1.62, front + 0.005], [0.12, 0.12, 0.02]);
                box_part(p, &bank.cube, &pal.dark_oak, [w * 0.15, 0.38, front + 0.005], [0.18, 0.36, 0.04]);
                spawn_chimney(p, bank, &pal.soot_brick, &pal.stone, -w * 0.30, 1.40, -d * 0.20, 0.70, 0.18);
                // Iron-framed conservatory on the garden side
                let cx = w * 0.34;
                let cz = d * 0.04;
                box_part(p, &bank.cube, &pal.stone, [cx, 0.18, cz], [0.34, 0.10, 0.70]);
                box_part(p, &bank.cube, &pal.glass, [cx, 0.44, cz], [0.32, 0.44, 0.66]);
                rot_box_part(p, &bank.cube, &pal.glass, [cx, 0.72, cz], Quat::from_rotation_z(-0.40), [0.38, 0.03, 0.70]);
                for mx in [cx - 0.15, cx, cx + 0.15] {
                    box_part(p, &bank.cube, &pal.cast_iron, [mx, 0.44, cz + 0.335], [0.02, 0.44, 0.02]);
                }
                box_part(p, &bank.cube, &pal.cast_iron, [cx, 0.62, cz + 0.335], [0.32, 0.02, 0.02]);
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(pal.leaf_dark.clone()),
                    Transform::from_xyz(cx, 0.42, cz).with_scale(Vec3::new(0.20, 0.24, 0.20)),
                ));
                spawn_gas_lamp(p, bank, pal, [-w * 0.42, d * 0.42]);
            }
        },
        // Notables (Age of Manufactories): taller, glassier, slate-roofed town houses
        "notables" => match variant {
            0 => {
                // Brick town house, three storeys, sash windows and a columned door case
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.20, 0.0], [w * 0.80, 0.16, d * 0.72]);
                box_part(p, &bank.cube, &pal.brick, [0.0, 0.86, 0.0], [w * 0.78, 1.36, d * 0.70]);
                for y in [0.64_f32, 1.10] {
                    box_part(p, &bank.cube, &pal.stone, [0.0, y, 0.0], [w * 0.80, 0.05, d * 0.72]);
                }
                box_part(p, &bank.cube, &pal.stone, [0.0, 1.57, 0.0], [w * 0.84, 0.08, d * 0.76]);
                hip_part(p, bank, &pal.slate, [0.0, 1.61, 0.0], [d * 0.76, 0.50, w * 0.84], std::f32::consts::FRAC_PI_2);
                spawn_chimney(p, bank, &pal.brick, &pal.stone, -w * 0.30, 1.58, 0.0, 0.56, 0.20);
                spawn_chimney(p, bank, &pal.brick, &pal.stone, w * 0.30, 1.58, 0.0, 0.56, 0.20);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.355, 0.40, &[-0.46, 0.46], 0.16, 0.26);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.355, 0.88, &[-0.46, 0.0, 0.46], 0.16, 0.28);
                spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.355, 1.33, &[-0.46, 0.0, 0.46], 0.16, 0.22);
                // Door with fanlight under a little pediment on two columns
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.38, d * 0.355], [0.24, 0.40, 0.05]);
                box_part(p, &bank.cube, &pal.window, [0.0, 0.62, d * 0.36], [0.22, 0.06, 0.03]);
                for px in [-0.17_f32, 0.17] {
                    cyl_part(p, &bank.cylinder, &pal.salt_white, [px, 0.42, d * 0.40], [0.06, 0.50, 0.06]);
                }
                gable_part(p, bank, &pal.stone, [0.0, 0.68, d * 0.40], [0.48, 0.14, 0.12], 0.0);
                // Area railings and a lantern by the door
                box_part(p, &bank.cube, &pal.iron, [-w * 0.25, 0.25, d * 0.43], [w * 0.24, 0.10, 0.02]);
                box_part(p, &bank.cube, &pal.iron, [w * 0.25, 0.25, d * 0.43], [w * 0.24, 0.10, 0.02]);
                box_part(p, &bank.cube, &pal.iron, [0.26, 0.66, d * 0.40], [0.03, 0.10, 0.03]);
                box_part(p, &bank.cube, &pal.window, [0.26, 0.58, d * 0.40], [0.06, 0.08, 0.06]);
            }
            1 => {
                // Plastered villa with a two-storey glazed bay, balcony and dormer
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.20, -0.04], [w * 0.80, 0.16, d * 0.64]);
                box_part(p, &bank.cube, &pal.plaster, [0.0, 0.84, -0.04], [w * 0.78, 1.30, d * 0.62]);
                box_part(p, &bank.cube, &pal.stone, [0.0, 1.50, -0.04], [w * 0.82, 0.06, d * 0.66]);
                hip_part(p, bank, &pal.slate, [0.0, 1.52, -0.04], [d * 0.70, 0.54, w * 0.84], std::f32::consts::FRAC_PI_2);
                // The bay window
                let bx = -w * 0.18;
                box_part(p, &bank.cube, &pal.stone, [bx, 0.62, d * 0.30], [0.58, 0.86, 0.22]);
                box_part(p, &bank.cube, &pal.glass, [bx, 0.62, d * 0.41], [0.48, 0.74, 0.02]);
                for mx in [bx - 0.12, bx + 0.12] {
                    box_part(p, &bank.cube, &pal.salt_white, [mx, 0.62, d * 0.42], [0.03, 0.76, 0.03]);
                }
                box_part(p, &bank.cube, &pal.salt_white, [bx, 0.62, d * 0.42], [0.50, 0.03, 0.03]);
                hip_part(p, bank, &pal.verdigris, [bx, 1.05, d * 0.30], [0.64, 0.14, 0.26], 0.0);
                // Door, steps, balcony
                box_part(p, &bank.cube, &pal.dark_oak, [w * 0.22, 0.36, d * 0.275], [0.22, 0.38, 0.05]);
                box_part(p, &bank.cube, &pal.stone, [w * 0.22, 0.15, d * 0.33], [0.34, 0.06, 0.14]);
                box_part(p, &bank.cube, &pal.stone, [w * 0.22, 0.78, d * 0.33], [0.40, 0.04, 0.14]);
                box_part(p, &bank.cube, &pal.iron, [w * 0.22, 0.86, d * 0.40], [0.40, 0.10, 0.02]);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.275, 0.98, &[w * 0.22], 0.16, 0.26);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.275, 1.32, &[bx, w * 0.22], 0.15, 0.18);
                box_part(p, &bank.cube, &pal.plaster, [w * 0.12, 1.66, d * 0.10], [0.26, 0.20, 0.22]);
                gable_part(p, bank, &pal.slate, [w * 0.12, 1.76, d * 0.10], [0.30, 0.14, 0.26], 0.0);
                box_part(p, &bank.cube, &pal.window, [w * 0.12, 1.66, d * 0.215], [0.12, 0.12, 0.02]);
                spawn_chimney(p, bank, &pal.brick, &pal.stone, -w * 0.26, 1.52, -d * 0.16, 0.62, 0.19);
            }
            _ => {
                // Shop-front house: glazed shop below, two plastered storeys, a clock in the gable
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.20, 0.0], [w * 0.80, 0.16, d * 0.72]);
                box_part(p, &bank.cube, &pal.brick, [0.0, 0.44, 0.0], [w * 0.78, 0.50, d * 0.70]);
                box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.44, d * 0.355], [w * 0.74, 0.42, 0.03]);
                for gx in [-w * 0.20, w * 0.20] {
                    box_part(p, &bank.cube, &pal.glass, [gx, 0.44, d * 0.365], [0.46, 0.32, 0.02]);
                }
                box_part(p, &bank.cube, &pal.window, [0.0, 0.40, d * 0.37], [0.14, 0.30, 0.02]);
                rot_box_part(
                    p,
                    &bank.cube,
                    &pal.cobalt,
                    [0.0, 0.76, d * 0.42],
                    Quat::from_rotation_x(0.42),
                    [w * 0.78, 0.04, 0.26],
                );
                box_part(p, &bank.cube, &pal.stone, [0.0, 0.71, 0.02], [w * 0.82, 0.05, d * 0.74]);
                box_part(p, &bank.cube, &pal.plaster, [0.0, 1.12, 0.02], [w * 0.80, 0.86, d * 0.72]);
                gable_part(p, bank, &pal.slate, [0.0, 1.55, 0.02], [w * 0.86, 0.62, d * 0.78], 0.0);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.375, 0.98, &[-0.44, 0.0, 0.44], 0.15, 0.24);
                spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.375, 1.36, &[-0.44, 0.44], 0.15, 0.20);
                spawn_clock_face(p, bank, pal, [0.0, 1.78, d * 0.405], 0.24);
                spawn_chimney(p, bank, &pal.brick, &pal.stone, w * 0.26, 1.50, -d * 0.20, 0.62, 0.18);
            }
        },
        // Tier 5: Digital Citizens / Innovators — Modern Eco-Urban Glass & Cedar Residences!
        _ => match variant {
            0 => {
                // Modernist Nordic Glass-and-Cedar Villa with Solar Roof
                box_part(p, &bank.cube, &pal.tech_panel, [0.0, 0.46, 0.0], [w * 0.84, 0.68, d * 0.76]);
                box_part(p, &bank.cube, &pal.timber, [-w * 0.08, 1.06, -0.04], [w * 0.68, 0.54, d * 0.64]);
                // Glass ribbon facade
                box_part(p, &bank.cube, &pal.glass, [0.0, 0.48, d * 0.385], [w * 0.72, 0.38, 0.04]);
                box_part(p, &bank.cube, &pal.window, [-w * 0.08, 1.06, d * 0.285], [w * 0.56, 0.34, 0.04]);
                // Flat overhanging roof + angled solar array
                box_part(p, &bank.cube, &pal.dark_stone, [-w * 0.08, 1.36, -0.04], [w * 0.76, 0.08, d * 0.72]);
                rot_box_part(
                    p,
                    &bank.cube,
                    &pal.solar,
                    [-w * 0.08, 1.48, -0.04],
                    Quat::from_rotation_x(0.28),
                    [w * 0.58, 0.05, d * 0.46],
                );
                // Rooftop terrace greenery
                box_part(p, &bank.cube, &pal.turf, [w * 0.30, 0.84, d * 0.20], [0.36, 0.10, 0.38]);
            }
            1 => {
                // Cantilevered Urban Eco-Townhome with glowing cyan accents
                box_part(p, &bank.cube, &pal.dark_stone, [-w * 0.10, 0.44, 0.0], [w * 0.66, 0.64, d * 0.72]);
                box_part(p, &bank.cube, &pal.tech_panel, [w * 0.06, 1.04, 0.04], [w * 0.82, 0.56, d * 0.68]);
                box_part(p, &bank.cube, &pal.window, [w * 0.06, 1.04, d * 0.385], [w * 0.68, 0.36, 0.04]);
                box_part(p, &bank.cube, &pal.cyan_glow, [w * 0.06, 0.76, d * 0.39], [w * 0.76, 0.04, 0.03]);
                box_part(p, &bank.cube, &pal.roof, [w * 0.06, 1.35, 0.04], [w * 0.86, 0.07, d * 0.74]);
                rot_box_part(
                    p,
                    &bank.cube,
                    &pal.solar,
                    [w * 0.06, 1.46, 0.04],
                    Quat::from_rotation_x(0.22),
                    [w * 0.66, 0.04, d * 0.48],
                );
            }
            _ => {
                // Dual-pitch Modern Atrium Residence with Solar Skylights & Garden Wall
                box_part(p, &bank.cube, &pal.tech_panel, [0.0, 0.58, 0.0], [w * 0.84, 0.92, d * 0.74]);
                box_part(p, &bank.cube, &pal.glass, [0.0, 0.58, d * 0.375], [w * 0.42, 0.74, 0.04]);
                box_part(p, &bank.cube, &pal.turf, [-w * 0.32, 0.54, d * 0.375], [0.22, 0.68, 0.05]);
                box_part(p, &bank.cube, &pal.turf, [w * 0.32, 0.54, d * 0.375], [0.22, 0.68, 0.05]);
                gable_part(p, bank, &pal.roof, [0.0, 1.04, 0.0], [w * 0.90, 0.42, d * 0.80], 0.0);
                rot_box_part(
                    p,
                    &bank.cube,
                    &pal.solar,
                    [-w * 0.22, 1.28, 0.0],
                    Quat::from_rotation_z(0.62),
                    [0.44, 0.04, d * 0.62],
                );
            }
        },
    }
}

// =========================================================================
// INFRASTRUCTURE & MARITIME (Contor vs Shipyard vs Marketplace)
// =========================================================================
fn spawn_contor(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Timber harbor dock deck
    box_part(p, &bank.cube, &pal.timber, [0.0, 0.16, 0.0], [w * 0.96, 0.10, d * 0.96]);
    // 2-story Fachwerk guild storehouse on left
    box_part(p, &bank.cube, &pal.stone, [-w * 0.16, 0.42, -d * 0.06], [w * 0.54, 0.42, d * 0.70]);
    box_part(p, &bank.cube, &pal.fachwerk, [-w * 0.16, 0.86, -d * 0.06], [w * 0.58, 0.48, d * 0.74]);
    gable_part(p, bank, &pal.roof, [-w * 0.16, 1.10, -d * 0.06], [w * 0.62, 0.46, d * 0.78], 0.0);
    // Loading dormer hoist beam
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.16, 1.24, d * 0.38], [0.12, 0.10, 0.30]);
    // Tall timber dock crane on right
    cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.28, 0.82, d * 0.12], [0.16, 1.24, 0.16]);
    rot_box_part(
        p,
        &bank.cube,
        &pal.dark_oak,
        [w * 0.36, 1.40, d * 0.12],
        Quat::from_rotation_z(-0.42),
        [0.88, 0.10, 0.10],
    );
    box_part(p, &bank.cube, &pal.timber, [w * 0.46, 0.95, d * 0.12], [0.24, 0.24, 0.24]);
    // Guild flag & cargo stacks
    cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.32, 0.95, -d * 0.26], [0.05, 1.50, 0.05]);
    box_part(p, &bank.cube, &pal.cobalt, [w * 0.42, 1.54, -d * 0.26], [0.34, 0.22, 0.04]);
    spawn_crate_barrel_cluster(p, bank, pal, w * 0.18, 0.21, d * 0.26);
}

fn spawn_shipyard(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Timber dock pier + sloped slipway rails extending forward
    box_part(p, &bank.cube, &pal.timber, [-w * 0.24, 0.16, 0.0], [w * 0.48, 0.10, d * 0.94]);
    // Workshop & sail-loft on left
    box_part(p, &bank.cube, &pal.timber, [-w * 0.28, 0.50, -d * 0.08], [w * 0.38, 0.58, d * 0.68]);
    gable_part(p, bank, &pal.roof, [-w * 0.28, 0.79, -d * 0.08], [w * 0.42, 0.38, d * 0.74], 0.0);
    // Drydock slipway beams + ship keel & curved ribs under construction on right!
    for rx in [w * 0.06, w * 0.32] {
        rot_box_part(
            p,
            &bank.cube,
            &pal.dark_oak,
            [rx, 0.18, 0.06],
            Quat::from_rotation_x(0.08),
            [0.10, 0.10, d * 0.88],
        );
    }
    // Ship keel & wooden hull ribs
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.19, 0.28, 0.04], [0.14, 0.14, d * 0.74]);
    for rz in [-0.45_f32, -0.18, 0.09, 0.36] {
        box_part(p, &bank.cube, &pal.timber, [w * 0.19, 0.42, rz], [0.64, 0.12, 0.08]);
        box_part(p, &bank.cube, &pal.timber, [w * 0.19 - 0.30, 0.56, rz], [0.08, 0.32, 0.08]);
        box_part(p, &bank.cube, &pal.timber, [w * 0.19 + 0.30, 0.56, rz], [0.08, 0.32, 0.08]);
    }
    // Twin gantry crane posts + crossbeam over the slipway
    for gx in [-0.02_f32, w * 0.40] {
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [gx, 0.88, -0.08], [0.10, 1.48, 0.10]);
    }
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.19, 1.56, -0.08], [w * 0.48, 0.10, 0.10]);
    // Rolled white canvas sails & anchor props
    cyl_part(p, &bank.cylinder, &pal.salt_white, [-w * 0.14, 0.28, d * 0.34], [0.14, 0.42, 0.14]);
}

fn spawn_marketplace(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Paved plaza + central guild market hall with belfry
    box_part(p, &bank.cube, &pal.fachwerk, [0.0, 0.56, -d * 0.24], [w * 0.78, 0.88, d * 0.36]);
    gable_part(p, bank, &pal.roof, [0.0, 1.00, -d * 0.24], [w * 0.84, 0.52, d * 0.42], std::f32::consts::FRAC_PI_2);
    // Belfry clock turret
    box_part(p, &bank.cube, &pal.fachwerk, [0.0, 1.44, -d * 0.24], [0.42, 0.44, 0.42]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.copper.clone()),
        Transform::from_xyz(0.0, 1.88, -d * 0.24).with_scale(Vec3::new(0.54, 0.46, 0.54)),
    ));
    // 3 colorful striped market stalls across the front square
    let awnings = [&pal.crimson, &pal.cobalt, &pal.saffron];
    for (i, awn) in awnings.iter().enumerate() {
        let sx = (i as f32 - 1.0) * (w * 0.30);
        box_part(p, &bank.cube, &pal.dark_oak, [sx, 0.26, d * 0.24], [0.58, 0.28, 0.46]);
        rot_box_part(
            p,
            &bank.cube,
            awn,
            [sx, 0.54, d * 0.24],
            Quat::from_rotation_x(0.24),
            [0.66, 0.08, 0.56],
        );
    }
    // Central stone town fountain / well
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 0.24, 0.02], [0.56, 0.24, 0.56]);
    cyl_part(p, &bank.cylinder, &pal.brine_aqua, [0.0, 0.34, 0.02], [0.42, 0.08, 0.42]);
}

// =========================================================================
// GATHERING & FOOD
// =========================================================================
fn spawn_woodcutter(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.timber, [-w * 0.14, 0.42, -d * 0.10], [w * 0.54, 0.60, d * 0.56]);
    gable_part(p, bank, &pal.thatch, [-w * 0.14, 0.72, -d * 0.10], [w * 0.62, 0.42, d * 0.64], 0.0);
    spawn_chimney(p, bank, &pal.stone, &pal.dark_stone, w * 0.04, 0.74, -d * 0.22, 0.48, 0.15);
    // Neat stacked log pile on right
    for row in 0..3 {
        let cnt = 3 - row;
        for c in 0..cnt {
            let lx = w * 0.24 + (c as f32 - (cnt - 1) as f32 * 0.5) * 0.15;
            let ly = 0.20 + row as f32 * 0.13;
            p.spawn((
                Mesh3d(bank.cylinder.clone()),
                MeshMaterial3d(pal.dark_oak.clone()),
                Transform::from_xyz(lx, ly, 0.04)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.13, 0.66, 0.13)),
            ));
        }
    }
    // Chopping stump & sawbuck in front
    cyl_part(p, &bank.cylinder, &pal.timber, [w * 0.16, 0.22, d * 0.32], [0.22, 0.22, 0.22]);
    box_part(p, &bank.cube, &pal.iron, [w * 0.16, 0.38, d * 0.32], [0.05, 0.16, 0.12]);
}

fn spawn_hunter(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.10, 0.42, -d * 0.08], [w * 0.56, 0.60, d * 0.58]);
    gable_part(p, bank, &pal.roof, [-w * 0.10, 0.72, -d * 0.08], [w * 0.64, 0.46, d * 0.66], std::f32::consts::FRAC_PI_2);
    spawn_chimney(p, bank, &pal.stone, &pal.dark_stone, w * 0.08, 0.74, -d * 0.20, 0.50, 0.15);
    // Pelt-drying rack + archery target outside
    box_part(p, &bank.cube, &pal.timber, [w * 0.28, 0.44, -0.08], [0.08, 0.64, 0.52]);
    box_part(p, &bank.cube, &pal.saffron, [w * 0.28, 0.46, -0.08], [0.04, 0.38, 0.34]);
    cyl_part(p, &bank.cylinder, &pal.thatch, [w * 0.24, 0.34, d * 0.28], [0.26, 0.26, 0.08]);
    cyl_part(p, &bank.cylinder, &pal.crimson, [w * 0.24, 0.34, d * 0.33], [0.14, 0.14, 0.04]);
}

fn spawn_stonemason(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Stone quarry shed
    box_part(p, &bank.cube, &pal.stone, [-w * 0.18, 0.42, -d * 0.08], [w * 0.50, 0.60, d * 0.56]);
    gable_part(p, bank, &pal.roof, [-w * 0.18, 0.72, -d * 0.08], [w * 0.56, 0.38, d * 0.62], 0.0);
    // Quarry jib crane for lifting stone blocks
    cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.22, 0.68, -0.08], [0.12, 1.12, 0.12]);
    rot_box_part(
        p,
        &bank.cube,
        &pal.dark_oak,
        [w * 0.28, 1.14, 0.02],
        Quat::from_rotation_z(-0.40),
        [0.68, 0.09, 0.09],
    );
    // Stacked chiseled pale-grey ashlar stone blocks
    box_part(p, &bank.cube, &pal.stone, [w * 0.24, 0.24, d * 0.22], [0.34, 0.24, 0.26]);
    box_part(p, &bank.cube, &pal.dark_stone, [w * 0.22, 0.46, d * 0.22], [0.26, 0.20, 0.22]);
    box_part(p, &bank.cube, &pal.stone, [-w * 0.05, 0.22, d * 0.30], [0.28, 0.20, 0.22]);
}

fn spawn_fisher(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Wooden pier stilts & boardwalk deck
    box_part(p, &bank.cube, &pal.timber, [0.0, 0.20, 0.0], [w * 0.92, 0.10, d * 0.88]);
    box_part(p, &bank.cube, &pal.timber, [-w * 0.14, 0.50, -d * 0.10], [w * 0.52, 0.52, d * 0.52]);
    gable_part(p, bank, &pal.cobalt, [-w * 0.14, 0.76, -d * 0.10], [w * 0.58, 0.38, d * 0.58], 0.0);
    // Wooden A-frame net-drying rack
    for nz in [-0.14_f32, 0.22] {
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.26, 0.52, nz], [0.06, 0.62, 0.06]);
    }
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.26, 0.82, 0.04], [0.06, 0.06, 0.46]);
    box_part(p, &bank.cube, &pal.brine_aqua, [w * 0.26, 0.58, 0.04], [0.04, 0.42, 0.38]);
    // Moored wooden skiff + fish barrels
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.16, 0.26, d * 0.34], [0.56, 0.14, 0.22]);
    cyl_part(p, &bank.cylinder, &pal.timber, [-w * 0.24, 0.32, d * 0.28], [0.18, 0.24, 0.18]);
}

fn spawn_sheep_farm(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Barn on left
    box_part(p, &bank.cube, &pal.fachwerk, [-w * 0.26, 0.46, 0.0], [w * 0.38, 0.68, d * 0.72]);
    gable_part(p, bank, &pal.thatch, [-w * 0.26, 0.80, 0.0], [w * 0.44, 0.42, d * 0.78], 0.0);
    // Green pasture paddock + wooden split-rail fence on right
    box_part(p, &bank.cube, &pal.turf, [w * 0.20, 0.14, 0.0], [w * 0.48, 0.06, d * 0.78]);
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.20, 0.26, d * 0.38], [w * 0.48, 0.05, 0.04]);
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.20, 0.26, -d * 0.38], [w * 0.48, 0.05, 0.04]);
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.44, 0.26, 0.0], [0.04, 0.05, d * 0.78]);
    // Three woolly sheep that wander and graze inside the fold
    let fold_centre = Vec3::new(w * 0.20, 0.17, 0.0);
    for (k, &(sx, sz)) in [(w * 0.14, -d * 0.16), (w * 0.30, 0.06), (w * 0.16, d * 0.20)]
        .iter()
        .enumerate()
    {
        p.spawn((
            Transform::from_xyz(sx, 0.17, sz),
            Visibility::default(),
            Grazer {
                centre: fold_centre,
                reach: Vec2::new(w * 0.17, d * 0.27),
                phase: k as f32 * 2.3 + w * 0.7,
                clock: k as f32 * 4.1,
            },
        ))
        .with_children(|sheep| {
            // Fleece, dark face, four short legs (the sheep faces +Z)
            sheep.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(pal.salt_white.clone()),
                Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(0.22, 0.19, 0.30)),
            ));
            sheep.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(pal.coal_black.clone()),
                Transform::from_xyz(0.0, 0.14, 0.16).with_scale(Vec3::splat(0.10)),
                GrazerHead,
            ));
            for (lx, lz) in [(-0.06, -0.09), (0.06, -0.09), (-0.06, 0.09), (0.06, 0.09)] {
                sheep.spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(pal.coal_black.clone()),
                    Transform::from_xyz(lx, 0.03, lz).with_scale(Vec3::new(0.035, 0.09, 0.035)),
                ));
            }
        });
    }
}

/// An animal that ambles around a small enclosure, stopping now and then to graze.
#[derive(Component)]
pub struct Grazer {
    /// Centre of the enclosure in the building's local space
    pub centre: Vec3,
    /// How far from the centre it may roam along local X and Z
    pub reach: Vec2,
    pub phase: f32,
    /// Advances only while the animal is walking, so pauses hold its place
    pub clock: f32,
}

/// Marks the head of a [`Grazer`], which dips while it grazes.
#[derive(Component)]
pub struct GrazerHead;

pub fn animate_grazers(
    time: Res<Time>,
    mut grazers: Query<(&mut Transform, &mut Grazer, &Children), Without<GrazerHead>>,
    mut heads: Query<&mut Transform, With<GrazerHead>>,
) {
    let dt = time.delta_secs().min(0.1);
    let now = time.elapsed_secs();
    for (mut tf, mut g, children) in &mut grazers {
        // Walk for a while, then stand and graze for a while
        let walking = (now * 0.23 + g.phase).sin() > -0.15;
        if walking {
            g.clock += dt;
        }
        let at = |t: f32| -> Vec3 {
            Vec3::new(
                g.centre.x + (t * 0.31 + g.phase).sin() * g.reach.x,
                g.centre.y,
                g.centre.z + (t * 0.23 + g.phase * 1.7).sin() * g.reach.y,
            )
        };
        let pos = at(g.clock);
        let ahead = at(g.clock + 0.4) - pos;
        tf.translation = pos;
        if walking && ahead.length_squared() > 1e-6 {
            let yaw = ahead.x.atan2(ahead.z);
            tf.rotation = tf.rotation.slerp(Quat::from_rotation_y(yaw), (dt * 4.0).min(1.0));
        }
        // Head down to the grass while standing, with a slow chewing nod
        let dip = if walking { 0.0 } else { 0.07 + (now * 3.0 + g.phase).sin() * 0.012 };
        for child in children.iter() {
            if let Ok(mut head) = heads.get_mut(child) {
                let target = Vec3::new(0.0, 0.14 - dip, 0.16 + dip * 0.4);
                head.translation = head.translation.lerp(target, (dt * 5.0).min(1.0));
            }
        }
    }
}

fn spawn_hop_farm(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Oast house barn with conical hop-drying cowl on left
    box_part(p, &bank.cube, &pal.brick, [-w * 0.26, 0.46, 0.0], [w * 0.38, 0.68, d * 0.68]);
    gable_part(p, bank, &pal.roof, [-w * 0.26, 0.80, 0.0], [w * 0.42, 0.38, d * 0.74], 0.0);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.roof.clone()),
        Transform::from_xyz(-w * 0.26, 1.24, -d * 0.12).with_scale(Vec3::new(0.42, 0.44, 0.42)),
    ));
    // 3 rows of tall wooden hop trellises covered in green vines on right!
    for row in 0..3 {
        let rz = (row as f32 - 1.0) * (d * 0.25);
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.04, 0.46, rz], [0.06, 0.72, 0.06]);
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.38, 0.46, rz], [0.06, 0.72, 0.06]);
        box_part(p, &bank.cube, &pal.turf, [w * 0.21, 0.48, rz], [w * 0.38, 0.46, 0.16]);
    }
}

// =========================================================================
// PROCESSING & HEAVY INDUSTRY (Each 100% Unmistakable!)
// =========================================================================
fn spawn_weaver(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.fachwerk, [-w * 0.12, 0.46, -0.04], [w * 0.58, 0.68, d * 0.62]);
    gable_part(p, bank, &pal.crimson, [-w * 0.12, 0.80, -0.04], [w * 0.64, 0.42, d * 0.68], 0.0);
    spawn_chimney(p, bank, &pal.brick, &pal.stone, -w * 0.22, 0.82, -d * 0.16, 0.48, 0.15);
    // Colorful outdoor dye & cloth-drying rack (crimson, cobalt, saffron bolts!)
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.28, 0.74, 0.0], [0.06, 0.06, d * 0.68]);
    cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.28, 0.44, -d * 0.30], [0.06, 0.62, 0.06]);
    cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.28, 0.44, d * 0.30], [0.06, 0.62, 0.06]);
    box_part(p, &bank.cube, &pal.crimson, [w * 0.28, 0.50, -d * 0.16], [0.04, 0.44, 0.18]);
    box_part(p, &bank.cube, &pal.cobalt, [w * 0.28, 0.50, 0.02], [0.04, 0.44, 0.18]);
    box_part(p, &bank.cube, &pal.saffron, [w * 0.28, 0.50, d * 0.20], [0.04, 0.44, 0.18]);
}

fn spawn_brewery(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.brick, [-w * 0.10, 0.48, 0.0], [w * 0.60, 0.72, d * 0.68]);
    gable_part(p, bank, &pal.roof, [-w * 0.10, 0.84, 0.0], [w * 0.66, 0.44, d * 0.74], 0.0);
    // Gleaming copper brew kettle vat on side
    cyl_part(p, &bank.cylinder, &pal.copper, [w * 0.28, 0.48, -d * 0.10], [0.46, 0.66, 0.46]);
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.copper.clone()),
        Transform::from_xyz(w * 0.28, 0.81, -d * 0.10).with_scale(Vec3::new(0.46, 0.36, 0.46)),
    ));
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.22, 0.92, -d * 0.16, 0.72, 0.18);
    // Stacked oak ale barrels in front
    for bx in [w * 0.16, w * 0.32] {
        cyl_part(p, &bank.cylinder, &pal.timber, [bx, 0.24, d * 0.26], [0.20, 0.26, 0.20]);
        cyl_part(p, &bank.cylinder, &pal.iron, [bx, 0.28, d * 0.26], [0.21, 0.04, 0.21]);
    }
}

fn spawn_charcoal_burner(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Domed earthen charcoal kiln mound (Meiler) with glowing orange ember vents!
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.coal_black.clone()),
        Transform::from_xyz(-w * 0.12, 0.12, -d * 0.04).with_scale(Vec3::new(w * 0.68, 1.45, d * 0.68)),
    ));
    // Glowing kiln draft vents
    box_part(p, &bank.cube, &pal.fire_glow, [-w * 0.12, 0.24, d * 0.28], [0.22, 0.16, 0.06]);
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [-w * 0.12, 0.90, -d * 0.04], [0.22, 0.36, 0.22]);
    // Cordwood stack + black charcoal heap on right
    box_part(p, &bank.cube, &pal.timber, [w * 0.30, 0.24, -d * 0.16], [0.30, 0.26, 0.42]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.coal_black.clone()),
        Transform::from_xyz(w * 0.28, 0.26, d * 0.22).with_scale(Vec3::new(0.42, 0.32, 0.42)),
    ));
}

fn spawn_ore_mine(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Rock outcrop & dark timbered mine tunnel portal
    box_part(p, &bank.cube, &pal.dark_stone, [-w * 0.14, 0.48, -d * 0.16], [w * 0.58, 0.72, d * 0.46]);
    box_part(p, &bank.cube, &pal.coal_black, [-w * 0.14, 0.34, d * 0.08], [0.46, 0.46, 0.12]);
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.14, 0.56, d * 0.10], [0.54, 0.08, 0.14]);
    // Tall unmistakable timber mining HEADFRAME (gallows tower) + pulley wheel!
    for hx in [-w * 0.28, w * 0.02] {
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [hx, 1.05, d * 0.06], [0.10, 1.85, 0.10]);
    }
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.13, 1.94, d * 0.06], [0.64, 0.10, 0.14]);
    cyl_part(p, &bank.cylinder, &pal.iron, [-w * 0.13, 1.98, d * 0.06], [0.34, 0.08, 0.34]);
    // Iron minecart rails + rust-red iron ore cart & heap
    for rx in [-0.22_f32, -0.04] {
        box_part(p, &bank.cube, &pal.iron, [rx, 0.14, d * 0.28], [0.05, 0.04, 0.56]);
    }
    box_part(p, &bank.cube, &pal.iron, [-0.13, 0.26, d * 0.32], [0.28, 0.18, 0.32]);
    box_part(p, &bank.cube, &pal.rust_ore, [-0.13, 0.36, d * 0.32], [0.22, 0.10, 0.26]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.rust_ore.clone()),
        Transform::from_xyz(w * 0.28, 0.32, d * 0.14).with_scale(Vec3::new(0.46, 0.42, 0.46)),
    ));
}

fn spawn_salt_mine(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // White-and-turquoise crystalline salt mound + wooden brine well!
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.salt_white.clone()),
        Transform::from_xyz(-w * 0.18, 0.42, -d * 0.14).with_scale(Vec3::new(0.68, 0.64, 0.68)),
    ));
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.brine_aqua.clone()),
        Transform::from_xyz(-w * 0.32, 0.30, 0.04).with_scale(Vec3::new(0.38, 0.40, 0.38)),
    ));
    // Wooden A-frame brine derrick & rocker pump beam
    for dx in [-0.04_f32, 0.24] {
        cyl_part(p, &bank.cylinder, &pal.timber, [dx, 0.72, -0.04], [0.09, 1.20, 0.09]);
    }
    rot_box_part(
        p,
        &bank.cube,
        &pal.dark_oak,
        [0.10, 1.28, -0.04],
        Quat::from_rotation_z(-0.22),
        [0.92, 0.09, 0.10],
    );
    // Open brine vat & wooden sluice trough + salt barrels
    box_part(p, &bank.cube, &pal.timber, [w * 0.22, 0.26, d * 0.22], [0.56, 0.24, 0.42]);
    box_part(p, &bank.cube, &pal.brine_aqua, [w * 0.22, 0.36, d * 0.22], [0.46, 0.08, 0.32]);
    cyl_part(p, &bank.cylinder, &pal.salt_white, [-w * 0.10, 0.24, d * 0.30], [0.20, 0.26, 0.20]);
}

fn spawn_ore_smelter(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Tall tapering dark-stone blast furnace stack + glowing molten hearth
    box_part(p, &bank.cube, &pal.dark_stone, [-w * 0.16, 0.68, -d * 0.10], [w * 0.48, 1.12, d * 0.52]);
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [-w * 0.16, 1.56, -d * 0.10], [0.36, 1.15, 0.36]);
    box_part(p, &bank.cube, &pal.fire_glow, [-w * 0.16, 0.34, d * 0.17], [0.34, 0.30, 0.06]);
    // Charging shed & stacked iron ingots on right
    box_part(p, &bank.cube, &pal.brick, [w * 0.22, 0.42, 0.02], [w * 0.38, 0.56, d * 0.62]);
    gable_part(p, bank, &pal.roof, [w * 0.22, 0.70, 0.02], [w * 0.42, 0.34, d * 0.68], 0.0);
    // Iron ingot bars
    for i in 0..3 {
        box_part(p, &bank.cube, &pal.iron, [w * 0.20, 0.16 + i as f32 * 0.09, d * 0.34], [0.34, 0.08, 0.18]);
    }
}

fn spawn_toolmaker(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Neat Fachwerk smithy workshop
    box_part(p, &bank.cube, &pal.fachwerk, [-w * 0.12, 0.46, -0.04], [w * 0.62, 0.68, d * 0.64]);
    gable_part(p, bank, &pal.cobalt, [-w * 0.12, 0.80, -0.04], [w * 0.68, 0.46, d * 0.70], 0.0);
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.24, 0.78, -d * 0.20, 0.78, 0.22);
    // Outdoor spinning stone grindstone + iron anvil on oak stump!
    cyl_part(p, &bank.cylinder, &pal.timber, [w * 0.28, 0.22, d * 0.24], [0.22, 0.22, 0.22]);
    box_part(p, &bank.cube, &pal.iron, [w * 0.28, 0.38, d * 0.24], [0.22, 0.12, 0.12]);
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.stone.clone()),
        Transform::from_xyz(-w * 0.24, 0.34, d * 0.34)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(0.28, 0.08, 0.28)),
    ));
}

fn spawn_brickworks(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Vaulted red-brick kiln + tall square brick chimney
    box_part(p, &bank.cube, &pal.brick, [-w * 0.16, 0.46, 0.0], [w * 0.52, 0.68, d * 0.72]);
    cyl_part(p, &bank.cylinder, &pal.brick, [-w * 0.16, 0.80, 0.0], [w * 0.46, 0.70, 0.46]);
    box_part(p, &bank.cube, &pal.fire_glow, [-w * 0.16, 0.30, d * 0.36], [0.28, 0.26, 0.05]);
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.28, 0.12, -d * 0.18, 1.88, 0.26);
    // Drying rack & bright orange-red stacked brick pallets!
    for py in [0.18_f32, 0.32] {
        box_part(p, &bank.cube, &pal.brick, [w * 0.24, py, d * 0.22], [0.38, 0.11, 0.28]);
    }
}

fn spawn_salt_works(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Low timber-and-stone evaporation pan shed with louvered steam roof monitor
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.36, -d * 0.16], [w * 0.88, 0.48, d * 0.44]);
    gable_part(p, bank, &pal.roof, [0.0, 0.60, -d * 0.16], [w * 0.92, 0.36, d * 0.48], std::f32::consts::FRAC_PI_2);
    // Raised louvered steam vent monitor on roof ridge
    box_part(p, &bank.cube, &pal.timber, [0.0, 1.00, -d * 0.16], [w * 0.46, 0.18, 0.24]);
    gable_part(p, bank, &pal.salt_white, [0.0, 1.09, -d * 0.16], [w * 0.50, 0.14, 0.28], std::f32::consts::FRAC_PI_2);
    // Two open glistening shallow white/aqua brine evaporation pans in front!
    for px in [-w * 0.22, w * 0.22] {
        box_part(p, &bank.cube, &pal.timber, [px, 0.18, d * 0.24], [w * 0.38, 0.10, d * 0.34]);
        box_part(p, &bank.cube, &pal.brine_aqua, [px, 0.24, d * 0.24], [w * 0.32, 0.04, d * 0.28]);
    }
    // Conical white salt mounds
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.salt_white.clone()),
        Transform::from_xyz(0.0, 0.30, d * 0.28).with_scale(Vec3::new(0.28, 0.34, 0.28)),
    ));
}

fn spawn_metal_forge(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Grand stone-and-brick industrial steel forge hall
    box_part(p, &bank.cube, &pal.dark_stone, [-w * 0.08, 0.56, 0.0], [w * 0.72, 0.88, d * 0.72]);
    gable_part(p, bank, &pal.roof, [-w * 0.08, 1.00, 0.0], [w * 0.76, 0.48, d * 0.78], std::f32::consts::FRAC_PI_2);
    // Tall industrial stone smokestack + glowing hearth
    spawn_chimney(p, bank, &pal.brick, &pal.iron, w * 0.26, 0.12, -d * 0.18, 1.94, 0.28);
    box_part(p, &bank.cube, &pal.fire_glow, [-w * 0.08, 0.36, d * 0.365], [0.46, 0.36, 0.05]);
    // Gleaming stacked steel bars outside
    for i in 0..3 {
        box_part(p, &bank.cube, &pal.glass, [w * 0.28, 0.18 + i as f32 * 0.09, d * 0.26], [0.40, 0.08, 0.20]);
    }
}

// =========================================================================
// MARKET STALLS (1x1 — Instant Visual Color + Displayed Goods!)
// =========================================================================
fn spawn_stall(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, kind: &str) {
    let awning = match kind {
        "food" => &pal.crimson,
        "cloth" => &pal.cobalt,
        "salt" => &pal.salt_white,
        _ => &pal.cyan_glow,
    };
    if kind == "tech" {
        box_part(p, &bank.cube, &pal.tech_panel, [0.0, 0.34, 0.0], [0.74, 0.44, 0.66]);
        box_part(p, &bank.cube, &pal.cyan_glow, [0.0, 0.46, 0.34], [0.56, 0.22, 0.04]);
        box_part(p, &bank.cube, &pal.dark_stone, [0.0, 0.62, 0.0], [0.84, 0.08, 0.76]);
        return;
    }
    // 4 timber corner posts + wooden counter + slanted awning
    for &(px, pz) in &[(-0.30, -0.26), (0.30, -0.26), (-0.30, 0.26), (0.30, 0.26)] {
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [px, 0.42, pz], [0.06, 0.60, 0.06]);
    }
    box_part(p, &bank.cube, &pal.timber, [0.0, 0.26, 0.0], [0.68, 0.28, 0.56]);
    rot_box_part(
        p,
        &bank.cube,
        awning,
        [0.0, 0.72, 0.0],
        Quat::from_rotation_x(0.22),
        [0.84, 0.07, 0.74],
    );
    match kind {
        "food" => {
            // Fresh blue fish + red meat platter
            box_part(p, &bank.cube, &pal.cobalt, [-0.14, 0.43, 0.04], [0.22, 0.08, 0.14]);
            box_part(p, &bank.cube, &pal.crimson, [0.14, 0.43, 0.04], [0.20, 0.10, 0.16]);
        }
        "cloth" => {
            // Colorful rolled cloth bolts
            cyl_part(p, &bank.cylinder, &pal.crimson, [-0.16, 0.44, 0.0], [0.12, 0.32, 0.12]);
            cyl_part(p, &bank.cylinder, &pal.saffron, [0.0, 0.44, 0.0], [0.12, 0.32, 0.12]);
            cyl_part(p, &bank.cylinder, &pal.cobalt, [0.16, 0.44, 0.0], [0.12, 0.32, 0.12]);
        }
        _ => {
            // Conical white salt mounds & sacks
            p.spawn((
                Mesh3d(bank.cone.clone()),
                MeshMaterial3d(pal.salt_white.clone()),
                Transform::from_xyz(-0.10, 0.48, 0.02).with_scale(Vec3::new(0.20, 0.24, 0.20)),
            ));
            p.spawn((
                Mesh3d(bank.cone.clone()),
                MeshMaterial3d(pal.salt_white.clone()),
                Transform::from_xyz(0.14, 0.46, 0.04).with_scale(Vec3::new(0.16, 0.20, 0.16)),
            ));
        }
    }
}

// =========================================================================
// CIVIC & MILITARY
// =========================================================================
fn spawn_chapel(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.56, 0.12], [w * 0.72, 0.88, d * 0.66]);
    gable_part(p, bank, &pal.roof, [0.0, 1.00, 0.12], [w * 0.78, 0.54, d * 0.72], 0.0);
    // Tall steeple belltower at back/front + pointed spire + golden cross
    box_part(p, &bank.cube, &pal.stone, [0.0, 1.18, -d * 0.22], [0.64, 1.48, 0.64]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.roof.clone()),
        Transform::from_xyz(0.0, 2.34, -d * 0.22).with_scale(Vec3::new(0.76, 0.92, 0.76)),
    ));
    cyl_part(p, &bank.cylinder, &pal.gold_brass, [0.0, 2.88, -d * 0.22], [0.05, 0.28, 0.05]);
    box_part(p, &bank.cube, &pal.gold_brass, [0.0, 2.94, -d * 0.22], [0.18, 0.04, 0.04]);
    // Glowing stained-glass arched windows
    spawn_window_grid(p, bank, &pal.window, &pal.dark_stone, d * 0.45, 0.58, &[0.0], 0.24, 0.42);
}

fn spawn_tavern(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.34, 0.0], [w * 0.76, 0.44, d * 0.68]);
    box_part(p, &bank.cube, &pal.fachwerk, [0.0, 0.78, 0.0], [w * 0.82, 0.48, d * 0.72]);
    gable_part(p, bank, &pal.roof, [0.0, 1.02, 0.0], [w * 0.88, 0.54, d * 0.78], 0.0);
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.22, 1.04, -d * 0.20, 0.62, 0.18);
    // Warm glowing tavern windows + hanging golden signboard
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.36, 0.36, &[-0.36, 0.36], 0.18, 0.22);
    box_part(p, &bank.cube, &pal.iron, [w * 0.44, 0.78, d * 0.26], [0.28, 0.05, 0.05]);
    box_part(p, &bank.cube, &pal.gold_brass, [w * 0.52, 0.64, d * 0.26], [0.18, 0.20, 0.04]);
    // Outdoor ale kegs & wooden bench
    cyl_part(p, &bank.cylinder, &pal.timber, [-w * 0.30, 0.24, d * 0.40], [0.22, 0.24, 0.22]);
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.20, 0.22, d * 0.40], [0.46, 0.14, 0.22]);
}

fn spawn_academy(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Neoclassical Cream-Stone & Slate Scholarly Hall with Copper Observatory Dome (NOT a castle!)
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.58, -0.06], [w * 0.82, 0.92, d * 0.68]);
    hip_part(p, bank, &pal.roof, [0.0, 1.04, -0.06], [w * 0.86, 0.44, d * 0.74], std::f32::consts::FRAC_PI_2);
    // Classical pillared front portico
    for px in [-w * 0.26, -w * 0.09, w * 0.09, w * 0.26] {
        cyl_part(p, &bank.cylinder, &pal.salt_white, [px, 0.52, d * 0.34], [0.12, 0.76, 0.12]);
    }
    gable_part(p, bank, &pal.stone, [0.0, 0.92, d * 0.30], [w * 0.62, 0.28, 0.28], 0.0);
    // Copper astronomical observatory dome on roof!
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 1.38, -0.06], [0.92, 0.36, 0.92]);
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.copper.clone()),
        Transform::from_xyz(0.0, 1.56, -0.06).with_scale(Vec3::new(0.90, 0.85, 0.90)),
    ));
    spawn_window_grid(p, bank, &pal.window, &pal.dark_stone, d * 0.28, 0.68, &[-w * 0.32, w * 0.32], 0.16, 0.26);
}

fn spawn_barracks(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Training yard with stone garrison hall + wooden palisade + training dummies & weapon rack
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.52, -d * 0.20], [w * 0.80, 0.80, d * 0.40]);
    gable_part(p, bank, &pal.crimson, [0.0, 0.92, -d * 0.20], [w * 0.84, 0.44, d * 0.44], std::f32::consts::FRAC_PI_2);
    // Yard walls
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.42, 0.34, d * 0.16], [0.10, 0.44, d * 0.52]);
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.42, 0.34, d * 0.16], [0.10, 0.44, d * 0.52]);
    // Two straw training dummies + crimson guild banner
    for dx in [-w * 0.18, w * 0.18] {
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [dx, 0.36, d * 0.22], [0.07, 0.48, 0.07]);
        box_part(p, &bank.cube, &pal.thatch, [dx, 0.46, d * 0.22], [0.30, 0.18, 0.12]);
    }
    cyl_part(p, &bank.cylinder, &pal.dark_oak, [-w * 0.36, 0.95, -d * 0.24], [0.06, 1.65, 0.06]);
    box_part(p, &bank.cube, &pal.crimson, [-w * 0.26, 1.56, -d * 0.24], [0.36, 0.24, 0.04]);
}

fn spawn_archery_range(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Covered shooting pavilion on left
    box_part(p, &bank.cube, &pal.timber, [-w * 0.28, 0.44, 0.0], [w * 0.34, 0.64, d * 0.72]);
    gable_part(p, bank, &pal.cobalt, [-w * 0.28, 0.76, 0.0], [w * 0.38, 0.36, d * 0.78], 0.0);
    // 3 painted bullseye archery targets downrange on right!
    for i in 0..3 {
        let tz = (i as f32 - 1.0) * (d * 0.26);
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.34, 0.24, tz], [0.06, 0.28, 0.06]);
        cyl_part(p, &bank.cylinder, &pal.thatch, [w * 0.34, 0.46, tz], [0.10, 0.36, 0.36]);
        box_part(p, &bank.cube, &pal.crimson, [w * 0.28, 0.46, tz], [0.04, 0.22, 0.22]);
        box_part(p, &bank.cube, &pal.saffron, [w * 0.26, 0.46, tz], [0.03, 0.10, 0.10]);
    }
}

fn spawn_watchtower(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, _w: f32, _d: f32) {
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 0.98, 0.0], [0.64, 1.78, 0.64]);
    box_part(p, &bank.cube, &pal.dark_oak, [0.0, 1.88, 0.0], [0.80, 0.24, 0.80]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.crimson.clone()),
        Transform::from_xyz(0.0, 2.26, 0.0).with_scale(Vec3::new(0.92, 0.56, 0.92)),
    ));
    box_part(p, &bank.cube, &pal.fire_glow, [0.0, 2.02, 0.42], [0.14, 0.14, 0.14]);
}

// =========================================================================
// DIGITAL / MODERN AGE PACK BUILDINGS (Sleek Glass, Solar & Aerospace!)
// =========================================================================
fn spawn_solar_plant(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // 2 rows of angled photovoltaic solar panels + white battery inverter unit
    for rz in [-d * 0.22, d * 0.18] {
        for px in [-w * 0.24, w * 0.10] {
            cyl_part(p, &bank.cylinder, &pal.iron, [px, 0.26, rz], [0.08, 0.30, 0.08]);
            rot_box_part(
                p,
                &bank.cube,
                &pal.solar,
                [px, 0.44, rz],
                Quat::from_rotation_x(0.42),
                [w * 0.30, 0.05, d * 0.32],
            );
        }
    }
    box_part(p, &bank.cube, &pal.tech_panel, [w * 0.36, 0.38, 0.0], [0.34, 0.52, d * 0.66]);
    box_part(p, &bank.cube, &pal.cyan_glow, [w * 0.36, 0.52, d * 0.335], [0.22, 0.08, 0.03]);
}

fn spawn_silicon_foundry(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.tech_panel, [-w * 0.08, 0.52, 0.0], [w * 0.72, 0.80, d * 0.72]);
    box_part(p, &bank.cube, &pal.glass, [-w * 0.08, 0.94, 0.0], [w * 0.48, 0.14, d * 0.48]);
    box_part(p, &bank.cube, &pal.cyan_glow, [-w * 0.08, 0.62, d * 0.365], [w * 0.54, 0.10, 0.03]);
    // Rooftop HVAC units + silvery silicon ingot pallets outside
    for hx in [-w * 0.22, w * 0.06] {
        cyl_part(p, &bank.cylinder, &pal.iron, [hx, 1.02, -d * 0.14], [0.26, 0.18, 0.26]);
    }
    box_part(p, &bank.cube, &pal.glass, [w * 0.34, 0.26, d * 0.18], [0.28, 0.28, 0.34]);
}

fn spawn_chip_fab(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.tech_panel, [-w * 0.10, 0.56, 0.0], [w * 0.70, 0.88, d * 0.76]);
    box_part(p, &bank.cube, &pal.glass, [-w * 0.10, 0.58, d * 0.385], [w * 0.56, 0.42, 0.04]);
    box_part(p, &bank.cube, &pal.cyan_glow, [-w * 0.10, 0.96, d * 0.385], [w * 0.62, 0.08, 0.04]);
    // Twin cleanroom cooling towers on right
    for cz in [-d * 0.18, d * 0.18] {
        cyl_part(p, &bank.cylinder, &pal.iron, [w * 0.32, 0.66, cz], [0.36, 1.08, 0.36]);
        cyl_part(p, &bank.cylinder, &pal.cyan_glow, [w * 0.32, 1.22, cz], [0.26, 0.05, 0.26]);
    }
}

fn spawn_electronics_works(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.tech_panel, [0.0, 0.50, 0.0], [w * 0.82, 0.76, d * 0.70]);
    box_part(p, &bank.cube, &pal.glass, [0.0, 0.54, d * 0.355], [w * 0.66, 0.36, 0.04]);
    rot_box_part(
        p,
        &bank.cube,
        &pal.solar,
        [0.0, 0.96, 0.0],
        Quat::from_rotation_x(0.18),
        [w * 0.86, 0.06, d * 0.74],
    );
    box_part(p, &bank.cube, &pal.cyan_glow, [0.0, 0.26, d * 0.36], [w * 0.32, 0.20, 0.03]);
}

fn spawn_data_tower(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.tech_panel, [0.0, 0.40, 0.0], [w * 0.66, 0.56, d * 0.66]);
    box_part(p, &bank.cube, &pal.cyan_glow, [0.0, 0.44, d * 0.335], [w * 0.46, 0.14, 0.03]);
    // Tall steel lattice telecom spire + glowing antenna beacon + dish
    cyl_part(p, &bank.cylinder, &pal.iron, [0.0, 1.85, 0.0], [0.26, 2.40, 0.26]);
    cyl_part(p, &bank.cylinder, &pal.tech_panel, [0.0, 2.45, 0.0], [0.64, 0.12, 0.64]);
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.cyan_glow.clone()),
        Transform::from_xyz(0.0, 3.22, 0.0).with_scale(Vec3::splat(0.24)),
    ));
}

fn spawn_aerodrome(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Landing pad with yellow/saffron helipad ring + hangar bay on left + radar dish
    box_part(p, &bank.cube, &pal.dark_stone, [w * 0.18, 0.13, 0.0], [w * 0.56, 0.04, d * 0.82]);
    box_part(p, &bank.cube, &pal.saffron, [w * 0.18, 0.155, 0.0], [0.56, 0.02, 0.12]);
    box_part(p, &bank.cube, &pal.saffron, [w * 0.02, 0.155, 0.0], [0.12, 0.02, 0.56]);
    box_part(p, &bank.cube, &pal.saffron, [w * 0.34, 0.155, 0.0], [0.12, 0.02, 0.56]);
    // Curved aircraft hangar on left
    box_part(p, &bank.cube, &pal.tech_panel, [-w * 0.26, 0.46, 0.0], [w * 0.38, 0.68, d * 0.78]);
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.iron.clone()),
        Transform::from_xyz(-w * 0.26, 0.80, 0.0)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(w * 0.36, d * 0.78, 0.36)),
    ));
    // Control radar mast
    cyl_part(p, &bank.cylinder, &pal.iron, [-w * 0.26, 1.24, -d * 0.24], [0.08, 0.56, 0.08]);
    box_part(p, &bank.cube, &pal.cyan_glow, [-w * 0.26, 1.54, -d * 0.24], [0.42, 0.10, 0.08]);
}

// =========================================================================
// AGE OF MANUFACTORIES (glass, paper, print, clocks, coffee)
// =========================================================================

/// A clock face whose hands turn: a parchment dial in a brass ring, facing local +Z.
fn spawn_clock_face(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, pos: [f32; 3], size: f32) {
    let face = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.gold_brass.clone()),
        Transform::from_xyz(pos[0], pos[1], pos[2] - 0.006)
            .with_rotation(face)
            .with_scale(Vec3::new(size * 1.16, 0.02, size * 1.16)),
    ));
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.salt_white.clone()),
        Transform::from_xyz(pos[0], pos[1], pos[2])
            .with_rotation(face)
            .with_scale(Vec3::new(size, 0.024, size)),
    ));
    // The pivot's local Y points out of the dial, so the hands sweep across its face.
    p.spawn((
        Transform::from_xyz(pos[0], pos[1], pos[2] + 0.016).with_rotation(face),
        Visibility::default(),
    ))
    .with_children(|pivot| {
        for (len, width, speed, phase) in [(0.44_f32, 0.026_f32, 0.35_f32, 0.0_f32), (0.30, 0.036, 0.03, 2.1)] {
            pivot
                .spawn((
                    Transform::from_rotation(Quat::from_rotation_y(phase)),
                    Visibility::default(),
                    RotorSpin { speed: -speed },
                ))
                .with_children(|hand| {
                    hand.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(pal.coal_black.clone()),
                        Transform::from_xyz(size * len * 0.5, 0.0, 0.0)
                            .with_scale(Vec3::new(size * len, 0.012, width)),
                    ));
                });
        }
    });
}

fn spawn_sand_pit(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Dug-out pit floor with two sand heaps
    box_part(p, &bank.cube, &pal.sand, [w * 0.10, 0.14, d * 0.06], [w * 0.64, 0.04, d * 0.64]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.sand.clone()),
        Transform::from_xyz(w * 0.20, 0.32, -d * 0.12).with_scale(Vec3::new(0.62, 0.38, 0.62)),
    ));
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.sand.clone()),
        Transform::from_xyz(w * 0.30, 0.24, d * 0.22).with_scale(Vec3::new(0.40, 0.24, 0.40)),
    ));
    // Tool shed with a shingle roof
    box_part(p, &bank.cube, &pal.timber, [-w * 0.26, 0.36, -d * 0.24], [0.56, 0.46, 0.46]);
    gable_part(p, bank, &pal.roof, [-w * 0.26, 0.59, -d * 0.24], [0.52, 0.30, 0.64], std::f32::consts::FRAC_PI_2);
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.26, 0.32, -d * 0.24 + 0.235], [0.18, 0.30, 0.03]);
    // Inclined riddle screen on trestles: the dig's signature
    for sx in [-w * 0.34, -w * 0.10] {
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [sx, 0.30, d * 0.24], [0.05, 0.36, 0.05]);
    }
    rot_box_part(
        p,
        &bank.cube,
        &pal.iron,
        [-w * 0.22, 0.42, d * 0.20],
        Quat::from_rotation_x(-0.70),
        [0.52, 0.03, 0.40],
    );
    // Barrow of sand and a shovel left in the heap
    box_part(p, &bank.cube, &pal.dark_oak, [w * 0.02, 0.22, d * 0.36], [0.28, 0.10, 0.18]);
    box_part(p, &bank.cube, &pal.sand, [w * 0.02, 0.28, d * 0.36], [0.22, 0.04, 0.14]);
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.timber.clone()),
        Transform::from_xyz(w * 0.24, 0.52, -d * 0.10)
            .with_rotation(Quat::from_rotation_z(0.5))
            .with_scale(Vec3::new(0.03, 0.50, 0.03)),
    ));
}

fn spawn_glassworks(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // The glass cone: a tall brick cone over the furnace, read from across the island
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.brick.clone()),
        Transform::from_xyz(-w * 0.06, 1.06, -d * 0.04).with_scale(Vec3::new(1.22, 1.92, 1.22)),
    ));
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [-w * 0.06, 2.06, -d * 0.04], [0.26, 0.40, 0.26]);
    // Glowing furnace mouths at the foot of the cone
    box_part(p, &bank.cube, &pal.fire_glow, [-w * 0.06, 0.30, -d * 0.04 + 0.50], [0.24, 0.24, 0.06]);
    box_part(p, &bank.cube, &pal.fire_glow, [-w * 0.06 - 0.50, 0.30, -d * 0.04], [0.06, 0.22, 0.20]);
    box_part(p, &bank.cube, &pal.dark_stone, [-w * 0.06, 0.45, -d * 0.04 + 0.52], [0.32, 0.05, 0.08]);
    // Packing shed on the side
    box_part(p, &bank.cube, &pal.brick, [w * 0.34, 0.36, d * 0.06], [0.42, 0.48, 0.82]);
    gable_part(p, bank, &pal.slate, [w * 0.34, 0.60, d * 0.06], [0.48, 0.28, 0.88], 0.0);
    // Panes leaning in the yard and a crate of green bottles
    for (k, gx) in [w * 0.06, w * 0.18].iter().enumerate() {
        rot_box_part(
            p,
            &bank.cube,
            &pal.glass,
            [*gx, 0.30, d * 0.40 - k as f32 * 0.04],
            Quat::from_rotation_x(-0.22),
            [0.24, 0.32, 0.02],
        );
    }
    box_part(p, &bank.cube, &pal.timber, [-w * 0.34, 0.20, d * 0.36], [0.26, 0.14, 0.20]);
    for (bx, bz) in [(-0.07_f32, -0.04_f32), (0.0, 0.04), (0.07, -0.03)] {
        cyl_part(p, &bank.cylinder, &pal.glass, [-w * 0.34 + bx, 0.32, d * 0.36 + bz], [0.05, 0.12, 0.05]);
    }
}

fn spawn_paper_mill(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Stone ground floor, timber-framed drying loft above
    box_part(p, &bank.cube, &pal.stone, [-w * 0.08, 0.32, -d * 0.06], [w * 0.62, 0.40, d * 0.66]);
    box_part(p, &bank.cube, &pal.fachwerk, [-w * 0.08, 0.78, -d * 0.06], [w * 0.64, 0.52, d * 0.68]);
    gable_part(p, bank, &pal.roof, [-w * 0.08, 1.04, -d * 0.06], [w * 0.70, 0.50, d * 0.74], 0.0);
    // Louvred loft where the sheets hang to dry
    for i in 0..4 {
        box_part(
            p,
            &bank.cube,
            &pal.dark_oak,
            [-w * 0.08 - 0.36 + i as f32 * 0.24, 0.80, -d * 0.06 + d * 0.345],
            [0.14, 0.30, 0.02],
        );
    }
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.20, 0.30, -d * 0.06 + d * 0.335], [0.20, 0.30, 0.04]);
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, -w * 0.30, 1.04, -d * 0.24, 0.52, 0.15);
    // Mill race and the turning water wheel: the building's signature
    let wx = w * 0.37;
    box_part(p, &bank.cube, &pal.stone, [wx, 0.10, -d * 0.02], [0.36, 0.08, d * 0.96]);
    box_part(p, &bank.cube, &pal.brine_aqua, [wx, 0.14, -d * 0.02], [0.26, 0.04, d * 0.94]);
    // The pivot turns the wheel's axle onto the building's X axis.
    p.spawn((
        Transform::from_xyz(wx, 0.54, -d * 0.02).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        Visibility::default(),
    ))
    .with_children(|pivot| {
        pivot
            .spawn((Transform::default(), Visibility::default(), RotorSpin { speed: 1.1 }))
            .with_children(|wheel| {
                for ry in [-0.10_f32, 0.10] {
                    wheel.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(pal.timber.clone()),
                        Transform::from_xyz(0.0, ry, 0.0).with_scale(Vec3::new(0.92, 0.04, 0.92)),
                    ));
                }
                wheel.spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(pal.dark_oak.clone()),
                    Transform::from_scale(Vec3::new(0.16, 0.34, 0.16)),
                ));
                for k in 0..8 {
                    let th = k as f32 * std::f32::consts::TAU / 8.0;
                    wheel.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(pal.dark_oak.clone()),
                        Transform::from_xyz(th.cos() * 0.42, 0.0, th.sin() * 0.42)
                            .with_rotation(Quat::from_rotation_y(-th))
                            .with_scale(Vec3::new(0.14, 0.26, 0.03)),
                    ));
                }
                for k in 0..4 {
                    let th = k as f32 * std::f32::consts::PI / 4.0;
                    wheel.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(pal.timber.clone()),
                        Transform::from_rotation(Quat::from_rotation_y(-th)).with_scale(Vec3::new(0.86, 0.04, 0.04)),
                    ));
                }
            });
    });
    // Bales of finished paper at the door
    box_part(p, &bank.cube, &pal.salt_white, [-w * 0.34, 0.20, d * 0.38], [0.30, 0.16, 0.20]);
    box_part(p, &bank.cube, &pal.salt_white, [-w * 0.34, 0.33, d * 0.38], [0.26, 0.10, 0.18]);
}

fn spawn_printing_house(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    let x0 = -w * 0.06;
    box_part(p, &bank.cube, &pal.brick, [x0, 0.42, -0.02], [w * 0.66, 0.60, d * 0.66]);
    box_part(p, &bank.cube, &pal.fachwerk, [x0, 1.04, 0.0], [w * 0.70, 0.64, d * 0.70]);
    gable_part(p, bank, &pal.slate, [x0, 1.36, 0.0], [w * 0.74, 0.62, d * 0.74], 0.0);
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, -w * 0.30, 1.36, -d * 0.20, 0.50, 0.16);
    // Hoist beam from the gable with a bale of paper on the rope
    box_part(p, &bank.cube, &pal.dark_oak, [x0, 1.70, d * 0.42], [0.08, 0.08, 0.30]);
    cyl_part(p, &bank.cylinder, &pal.iron, [x0, 1.45, d * 0.55], [0.02, 0.48, 0.02]);
    box_part(p, &bank.cube, &pal.salt_white, [x0, 1.18, d * 0.55], [0.18, 0.11, 0.13]);
    // The press seen through the wide ground-floor window
    box_part(p, &bank.cube, &pal.dark_oak, [x0, 0.42, d * 0.335], [0.62, 0.40, 0.03]);
    box_part(p, &bank.cube, &pal.window, [x0, 0.42, d * 0.345], [0.54, 0.32, 0.02]);
    box_part(p, &bank.cube, &pal.iron, [x0, 0.40, d * 0.30], [0.08, 0.30, 0.08]);
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.355, 1.04, &[x0 - 0.30, x0 + 0.30], 0.15, 0.24);
    // Hanging sign in the wine of learning, a book painted on it
    box_part(p, &bank.cube, &pal.iron, [w * 0.30, 0.82, d * 0.36], [0.26, 0.03, 0.03]);
    box_part(p, &bank.cube, &pal.wine, [w * 0.38, 0.70, d * 0.36], [0.18, 0.18, 0.03]);
    box_part(p, &bank.cube, &pal.salt_white, [w * 0.38, 0.70, d * 0.375], [0.10, 0.07, 0.01]);
    // Ink barrels and stacked paper in the yard
    for bz in [-d * 0.26, -d * 0.08] {
        cyl_part(p, &bank.cylinder, &pal.coal_black, [w * 0.34, 0.24, bz], [0.18, 0.24, 0.18]);
    }
    box_part(p, &bank.cube, &pal.salt_white, [w * 0.32, 0.18, d * 0.14], [0.26, 0.12, 0.20]);
    box_part(p, &bank.cube, &pal.salt_white, [w * 0.32, 0.29, d * 0.14], [0.22, 0.10, 0.18]);
}

fn spawn_clockmaker(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Workshop with a glazed shop window
    let x0 = -w * 0.14;
    box_part(p, &bank.cube, &pal.stone, [x0, 0.40, -0.02], [w * 0.56, 0.56, d * 0.64]);
    box_part(p, &bank.cube, &pal.plaster, [x0, 0.92, -0.02], [w * 0.58, 0.48, d * 0.66]);
    gable_part(p, bank, &pal.slate, [x0, 1.16, -0.02], [d * 0.70, 0.46, w * 0.62], std::f32::consts::FRAC_PI_2);
    box_part(p, &bank.cube, &pal.gold_brass, [x0 + 0.08, 0.42, d * 0.305], [0.50, 0.34, 0.02]);
    box_part(p, &bank.cube, &pal.glass, [x0 + 0.08, 0.42, d * 0.315], [0.44, 0.28, 0.02]);
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.38, 0.34, d * 0.305], [0.18, 0.36, 0.04]);
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, d * 0.32, 0.92, &[-w * 0.30, -w * 0.02], 0.14, 0.20);
    // Slender clock tower with a copper cupola: the signature
    let tx = w * 0.30;
    let tz = -d * 0.10;
    box_part(p, &bank.cube, &pal.brick, [tx, 0.92, tz], [0.42, 1.60, 0.42]);
    box_part(p, &bank.cube, &pal.stone, [tx, 1.74, tz], [0.48, 0.06, 0.48]);
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.verdigris.clone()),
        Transform::from_xyz(tx, 1.77, tz).with_scale(Vec3::new(0.46, 0.56, 0.46)),
    ));
    cyl_part(p, &bank.cylinder, &pal.gold_brass, [tx, 2.12, tz], [0.04, 0.18, 0.04]);
    spawn_clock_face(p, bank, pal, [tx, 1.42, tz + 0.225], 0.30);
    // A sign in woad blue for the craft, with a brass wheel on it
    box_part(p, &bank.cube, &pal.iron, [x0 - 0.10, 0.78, d * 0.36], [0.22, 0.03, 0.03]);
    box_part(p, &bank.cube, &pal.cobalt, [x0 - 0.18, 0.66, d * 0.36], [0.16, 0.16, 0.03]);
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.gold_brass.clone()),
        Transform::from_xyz(x0 - 0.18, 0.66, d * 0.375)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(0.09, 0.01, 0.09)),
    ));
}

fn spawn_coffee_plantation(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Planter's lodge with a shady veranda
    let lx = -w * 0.34;
    let lz = -d * 0.12;
    box_part(p, &bank.cube, &pal.plaster, [lx, 0.38, lz], [0.62, 0.52, 0.70]);
    hip_part(p, bank, &pal.roof, [lx, 0.64, lz], [0.82, 0.34, 0.90], 0.0);
    for px in [lx - 0.30, lx + 0.30] {
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [px, 0.36, lz + 0.42], [0.05, 0.48, 0.05]);
    }
    box_part(p, &bank.cube, &pal.dark_oak, [lx, 0.32, lz + 0.355], [0.18, 0.32, 0.03]);
    // Drying floor with beans spread in the sun
    box_part(p, &bank.cube, &pal.stone, [lx, 0.13, d * 0.34], [0.72, 0.03, 0.40]);
    box_part(p, &bank.cube, &pal.coffee_brown, [lx, 0.15, d * 0.34], [0.62, 0.02, 0.32]);
    // Rows of glossy shrubs heavy with red cherries
    for row in 0..3 {
        let sz = (row as f32 - 1.0) * d * 0.28;
        for k in 0..4 {
            let sx = w * 0.0 + k as f32 * 0.30;
            box_part(p, &bank.cube, &pal.dark_oak, [sx, 0.14, sz], [0.04, 0.06, 0.04]);
            p.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(pal.leaf_dark.clone()),
                Transform::from_xyz(sx, 0.30, sz).with_scale(Vec3::new(0.26, 0.30, 0.26)),
            ));
            for (cx, cz) in [(0.08_f32, 0.10_f32), (-0.09, 0.06)] {
                p.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(pal.crimson.clone()),
                    Transform::from_xyz(sx + cx, 0.32, sz + cz).with_scale(Vec3::splat(0.05)),
                ));
            }
        }
    }
    // A tall shade tree over the rows
    cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.44, 0.50, -d * 0.36], [0.07, 0.78, 0.07]);
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.turf.clone()),
        Transform::from_xyz(w * 0.44, 0.98, -d * 0.36).with_scale(Vec3::new(0.60, 0.36, 0.60)),
    ));
    // Sacks of picked cherries
    for (bx, bz) in [(-w * 0.12, d * 0.40), (-w * 0.06, d * 0.36)] {
        p.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(pal.burlap.clone()),
            Transform::from_xyz(bx, 0.22, bz).with_scale(Vec3::new(0.16, 0.20, 0.16)),
        ));
    }
}

fn spawn_coffee_roastery(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    box_part(p, &bank.cube, &pal.brick, [-w * 0.14, 0.44, -d * 0.08], [w * 0.56, 0.64, d * 0.60]);
    gable_part(p, bank, &pal.roof, [-w * 0.14, 0.76, -d * 0.08], [w * 0.62, 0.42, d * 0.66], 0.0);
    box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.14, 0.34, -d * 0.08 + d * 0.305], [0.22, 0.38, 0.04]);
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, -d * 0.08 + d * 0.305, 0.50, &[-w * 0.34], 0.14, 0.18);
    // Open lean-to over the roasting drum
    rot_box_part(
        p,
        &bank.cube,
        &pal.roof,
        [w * 0.27, 0.78, 0.04],
        Quat::from_rotation_z(-0.24),
        [0.66, 0.04, d * 0.70],
    );
    for pz in [-d * 0.26, d * 0.34] {
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [w * 0.44, 0.42, pz], [0.05, 0.62, 0.05]);
    }
    // The drum turns slowly over its fire box
    box_part(p, &bank.cube, &pal.dark_stone, [w * 0.26, 0.16, 0.04], [0.30, 0.10, 0.54]);
    box_part(p, &bank.cube, &pal.fire_glow, [w * 0.26, 0.20, 0.04 + 0.275], [0.18, 0.06, 0.02]);
    p.spawn((
        Transform::from_xyz(w * 0.26, 0.40, 0.04).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        Visibility::default(),
    ))
    .with_children(|pivot| {
        pivot
            .spawn((Transform::default(), Visibility::default(), RotorSpin { speed: 0.9 }))
            .with_children(|drum| {
                drum.spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(pal.iron.clone()),
                    Transform::from_scale(Vec3::new(0.34, 0.48, 0.34)),
                ));
                drum.spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(pal.gold_brass.clone()),
                    Transform::from_xyz(0.17, 0.0, 0.0).with_scale(Vec3::new(0.03, 0.18, 0.10)),
                ));
            });
    });
    // Flue with a copper cowl
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.26, 0.82, -d * 0.30, 0.74, 0.16);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.copper.clone()),
        Transform::from_xyz(w * 0.26, 1.66, -d * 0.30).with_scale(Vec3::new(0.28, 0.20, 0.28)),
    ));
    // Sacks of beans
    for (k, bx) in [-w * 0.30, -w * 0.18, -w * 0.06].iter().enumerate() {
        p.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(pal.burlap.clone()),
            Transform::from_xyz(*bx, 0.22, d * 0.36 + (k % 2) as f32 * 0.05).with_scale(Vec3::new(0.15, 0.19, 0.15)),
        ));
    }
}

fn spawn_coffeehouse(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    let z0 = -d * 0.08;
    let front = z0 + d * 0.30;
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.20, z0], [w * 0.80, 0.16, d * 0.62]);
    box_part(p, &bank.cube, &pal.plaster, [0.0, 0.68, z0], [w * 0.78, 0.96, d * 0.60]);
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.66, z0], [w * 0.80, 0.05, d * 0.62]);
    hip_part(p, bank, &pal.slate, [0.0, 1.16, z0], [w * 0.84, 0.50, d * 0.66], 0.0);
    spawn_chimney(p, bank, &pal.brick, &pal.stone, w * 0.26, 1.20, -d * 0.26, 0.58, 0.17);
    // Tall windows on the street and a glazed door
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, front + 0.005, 0.42, &[-0.46, 0.46], 0.20, 0.32);
    box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.40, front + 0.005], [0.26, 0.42, 0.05]);
    box_part(p, &bank.cube, &pal.window, [0.0, 0.48, front + 0.03], [0.14, 0.20, 0.02]);
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, front + 0.005, 0.92, &[-0.46, 0.0, 0.46], 0.16, 0.24);
    // Ochre awning over the terrace, tables set out beneath it
    rot_box_part(
        p,
        &bank.cube,
        &pal.saffron,
        [0.0, 0.64, front + 0.14],
        Quat::from_rotation_x(0.36),
        [w * 0.80, 0.04, 0.30],
    );
    for tx in [-0.50_f32, 0.0, 0.50] {
        let tz = front + 0.42;
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [tx, 0.25, tz], [0.24, 0.03, 0.24]);
        cyl_part(p, &bank.cylinder, &pal.dark_oak, [tx, 0.18, tz], [0.04, 0.12, 0.04]);
        cyl_part(p, &bank.cylinder, &pal.salt_white, [tx + 0.04, 0.29, tz], [0.04, 0.04, 0.04]);
        for cx in [-0.17_f32, 0.17] {
            box_part(p, &bank.cube, &pal.timber, [tx + cx, 0.17, tz], [0.08, 0.10, 0.08]);
        }
    }
    // Lantern on a post at the corner and a sign with a cup
    cyl_part(p, &bank.cylinder, &pal.iron, [w * 0.42, 0.48, front + 0.40], [0.04, 0.72, 0.04]);
    box_part(p, &bank.cube, &pal.window, [w * 0.42, 0.90, front + 0.40], [0.09, 0.12, 0.09]);
    box_part(p, &bank.cube, &pal.iron, [w * 0.42, 0.98, front + 0.40], [0.12, 0.03, 0.12]);
    box_part(p, &bank.cube, &pal.iron, [-w * 0.36, 0.98, front + 0.08], [0.03, 0.03, 0.20]);
    box_part(p, &bank.cube, &pal.saffron, [-w * 0.36, 0.86, front + 0.16], [0.03, 0.16, 0.16]);
    cyl_part(p, &bank.cylinder, &pal.coffee_brown, [-w * 0.36 + 0.02, 0.86, front + 0.16], [0.06, 0.06, 0.06]);
}

fn spawn_emporium(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    let z0 = -0.04;
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.20, z0], [w * 0.78, 0.16, d * 0.66]);
    box_part(p, &bank.cube, &pal.brick, [0.0, 0.66, z0], [w * 0.76, 0.92, d * 0.64]);
    gable_part(p, bank, &pal.slate, [0.0, 1.12, z0], [w * 0.80, 0.54, d * 0.70], 0.0);
    // Brass-framed shop window: the larger glass of the new age
    box_part(p, &bank.cube, &pal.gold_brass, [0.0, 0.46, d * 0.30], [w * 0.70, 0.50, 0.10]);
    box_part(p, &bank.cube, &pal.glass, [0.0, 0.46, d * 0.355], [w * 0.64, 0.42, 0.02]);
    // Wares in the window: books, a clock and bottles
    box_part(p, &bank.cube, &pal.wine, [-0.40, 0.36, d * 0.33], [0.10, 0.16, 0.06]);
    box_part(p, &bank.cube, &pal.cobalt, [-0.30, 0.35, d * 0.33], [0.08, 0.14, 0.06]);
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.gold_brass.clone()),
        Transform::from_xyz(0.0, 0.46, d * 0.335)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(0.16, 0.02, 0.16)),
    ));
    for bx in [0.30_f32, 0.38, 0.46] {
        cyl_part(p, &bank.cylinder, &pal.glass, [bx, 0.34, d * 0.33], [0.05, 0.14, 0.05]);
    }
    // Striped awning in woad blue and cream
    let stripes = 6;
    let sw = w * 0.76 / stripes as f32;
    for i in 0..stripes {
        let mat = if i % 2 == 0 { &pal.cobalt } else { &pal.salt_white };
        rot_box_part(
            p,
            &bank.cube,
            mat,
            [-w * 0.38 + sw * (i as f32 + 0.5), 0.80, d * 0.39],
            Quat::from_rotation_x(0.50),
            [sw, 0.03, 0.26],
        );
    }
    spawn_window_grid(p, bank, &pal.window, &pal.stone, d * 0.29, 0.96, &[-0.40, 0.0, 0.40], 0.15, 0.22);
    box_part(p, &bank.cube, &pal.gold_brass, [0.0, 1.30, d * 0.31], [0.40, 0.12, 0.03]);
    // A street lantern by the door
    cyl_part(p, &bank.cylinder, &pal.iron, [w * 0.42, 0.48, d * 0.42], [0.04, 0.72, 0.04]);
    box_part(p, &bank.cube, &pal.window, [w * 0.42, 0.90, d * 0.42], [0.09, 0.12, 0.09]);
    box_part(p, &bank.cube, &pal.iron, [w * 0.42, 0.98, d * 0.42], [0.12, 0.03, 0.12]);
}

fn spawn_university(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Quadrangle lawn with a statue at its centre
    box_part(p, &bank.cube, &pal.turf, [0.0, 0.13, d * 0.08], [w * 0.46, 0.02, d * 0.44]);
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 0.24, d * 0.10], [0.18, 0.22, 0.18]);
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.verdigris.clone()),
        Transform::from_xyz(0.0, 0.44, d * 0.10).with_scale(Vec3::new(0.12, 0.22, 0.12)),
    ));
    // Three stone ranges with slate roofs
    let back_z = -d * 0.32;
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.52, back_z], [w * 0.86, 0.80, d * 0.24]);
    gable_part(p, bank, &pal.slate, [0.0, 0.92, back_z], [d * 0.28, 0.40, w * 0.90], std::f32::consts::FRAC_PI_2);
    for side in [-1.0_f32, 1.0] {
        let sx = side * w * 0.32;
        box_part(p, &bank.cube, &pal.stone, [sx, 0.48, d * 0.06], [w * 0.22, 0.72, d * 0.56]);
        gable_part(p, bank, &pal.slate, [sx, 0.84, d * 0.06], [w * 0.26, 0.36, d * 0.60], 0.0);
        spawn_window_grid(p, bank, &pal.window, &pal.dark_stone, d * 0.345, 0.50, &[sx], 0.16, 0.30);
    }
    spawn_window_grid(
        p,
        bank,
        &pal.window,
        &pal.dark_stone,
        back_z + d * 0.125,
        0.52,
        &[-w * 0.18, -w * 0.06, w * 0.06, w * 0.18],
        0.14,
        0.32,
    );
    // Gate between the two front wings
    for gx in [-w * 0.13, w * 0.13] {
        box_part(p, &bank.cube, &pal.stone, [gx, 0.36, d * 0.40], [0.14, 0.48, 0.14]);
    }
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.62, d * 0.40], [w * 0.30, 0.10, 0.14]);
    // Clock tower over the back range, crowned with a verdigris spire
    box_part(p, &bank.cube, &pal.stone, [0.0, 1.30, back_z], [0.48, 1.00, 0.48]);
    box_part(p, &bank.cube, &pal.dark_stone, [0.0, 1.83, back_z], [0.54, 0.06, 0.54]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.verdigris.clone()),
        Transform::from_xyz(0.0, 2.28, back_z).with_scale(Vec3::new(0.52, 0.86, 0.52)),
    ));
    cyl_part(p, &bank.cylinder, &pal.gold_brass, [0.0, 2.80, back_z], [0.04, 0.20, 0.04]);
    spawn_clock_face(p, bank, pal, [0.0, 1.50, back_z + 0.245], 0.30);
}

// =========================================================================
// AGE OF STEAM (coal, engines, power looms, gas light, tins, iron and glass)
// =========================================================================

/// A cast-iron street lamp with a lit lantern, standing at `xz` on the plinth.
fn spawn_gas_lamp(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, xz: [f32; 2]) {
    cyl_part(p, &bank.cylinder, &pal.cast_iron, [xz[0], 0.50, xz[1]], [0.04, 0.76, 0.04]);
    box_part(p, &bank.cube, &pal.cast_iron, [xz[0], 0.84, xz[1]], [0.10, 0.03, 0.10]);
    box_part(p, &bank.cube, &pal.window, [xz[0], 0.93, xz[1]], [0.08, 0.14, 0.08]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.cast_iron.clone()),
        Transform::from_xyz(xz[0], 1.04, xz[1]).with_scale(Vec3::new(0.14, 0.08, 0.14)),
    ));
}

/// Rim segments and spokes of a wheel in the local XZ plane (its axle is local Y).
fn spawn_spoked_wheel(
    w: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    rim: &Handle<StandardMaterial>,
    spoke: &Handle<StandardMaterial>,
    radius: f32,
    thickness: f32,
) {
    let segments = 14;
    let seg_len = std::f32::consts::TAU * radius / segments as f32 * 1.08;
    for k in 0..segments {
        let th = k as f32 * std::f32::consts::TAU / segments as f32;
        w.spawn((
            Mesh3d(bank.cube.clone()),
            MeshMaterial3d(rim.clone()),
            Transform::from_xyz(th.cos() * radius, 0.0, th.sin() * radius)
                .with_rotation(Quat::from_rotation_y(-th))
                .with_scale(Vec3::new(thickness * 1.4, thickness, seg_len)),
        ));
    }
    for k in 0..3 {
        let th = k as f32 * std::f32::consts::PI / 3.0;
        w.spawn((
            Mesh3d(bank.cube.clone()),
            MeshMaterial3d(spoke.clone()),
            Transform::from_rotation(Quat::from_rotation_y(-th)).with_scale(Vec3::new(radius * 2.0, thickness * 0.7, thickness * 0.7)),
        ));
    }
    w.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(spoke.clone()),
        Transform::from_scale(Vec3::new(radius * 0.30, thickness * 1.6, radius * 0.30)),
    ));
}

/// A turning wheel whose axle runs along the building's X axis.
fn spawn_turning_wheel_x(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    rim: &Handle<StandardMaterial>,
    spoke: &Handle<StandardMaterial>,
    pos: [f32; 3],
    radius: f32,
    speed: f32,
) {
    p.spawn((
        Transform::from_xyz(pos[0], pos[1], pos[2]).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        Visibility::default(),
    ))
    .with_children(|pivot| {
        pivot
            .spawn((Transform::default(), Visibility::default(), RotorSpin { speed }))
            .with_children(|wheel| spawn_spoked_wheel(wheel, bank, rim, spoke, radius, 0.04));
    });
}

/// A round brick factory chimney rising from the plinth, with a dark cap.
fn spawn_round_chimney(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, x: f32, z: f32, top: f32, radius: f32) {
    let h = top - 0.12;
    cyl_part(p, &bank.cylinder, &pal.soot_brick, [x, 0.12 + h * 0.5, z], [radius * 2.0, h, radius * 2.0]);
    cyl_part(p, &bank.cylinder, &pal.soot_brick, [x, 0.22, z], [radius * 2.6, 0.20, radius * 2.6]);
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [x, top, z], [radius * 2.5, 0.08, radius * 2.5]);
}

fn spawn_coal_mine(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Engine house with its own chimney
    let ex = -w * 0.24;
    let ez = -d * 0.18;
    box_part(p, &bank.cube, &pal.soot_brick, [ex, 0.48, ez], [0.62, 0.72, 0.62]);
    gable_part(p, bank, &pal.slate, [ex, 0.84, ez], [0.68, 0.32, 0.68], 0.0);
    box_part(p, &bank.cube, &pal.window, [ex, 0.52, ez + 0.315], [0.14, 0.24, 0.02]);
    spawn_round_chimney(p, bank, pal, ex - 0.20, ez - 0.20, 1.62, 0.08);
    // Headframe over the shaft: two iron legs, cross braces and back stays
    let sx = w * 0.18;
    let sz = d * 0.10;
    box_part(p, &bank.cube, &pal.dark_stone, [sx, 0.16, sz], [0.56, 0.06, 0.44]);
    for lx in [sx - 0.22, sx + 0.22] {
        box_part(p, &bank.cube, &pal.cast_iron, [lx, 0.92, sz], [0.06, 1.60, 0.06]);
        rot_box_part(p, &bank.cube, &pal.cast_iron, [lx, 0.90, sz - 0.37], Quat::from_rotation_x(0.45), [0.05, 1.66, 0.05]);
    }
    for by in [0.60_f32, 1.20] {
        box_part(p, &bank.cube, &pal.cast_iron, [sx, by, sz], [0.50, 0.04, 0.04]);
    }
    box_part(p, &bank.cube, &pal.cast_iron, [sx, 1.66, sz], [0.56, 0.05, 0.10]);
    // The winding wheel turns as the cage goes down
    spawn_turning_wheel_x(p, bank, &pal.rust_ore, &pal.cast_iron, [sx, 1.70, sz], 0.30, 1.4);
    cyl_part(p, &bank.cylinder, &pal.coal_black, [sx, 0.95, sz + 0.30], [0.012, 1.48, 0.012]);
    // Coal heaps, rails and a loaded tub
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.coal_black.clone()),
        Transform::from_xyz(w * 0.32, 0.30, -d * 0.30).with_scale(Vec3::new(0.56, 0.36, 0.56)),
    ));
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.coal_black.clone()),
        Transform::from_xyz(-w * 0.34, 0.22, d * 0.34).with_scale(Vec3::new(0.38, 0.22, 0.38)),
    ));
    for rx in [sx - 0.08, sx + 0.08] {
        box_part(p, &bank.cube, &pal.iron, [rx, 0.135, d * 0.36], [0.02, 0.02, 0.62]);
    }
    box_part(p, &bank.cube, &pal.cast_iron, [sx, 0.22, d * 0.36], [0.22, 0.14, 0.28]);
    box_part(p, &bank.cube, &pal.coal_black, [sx, 0.30, d * 0.36], [0.18, 0.03, 0.24]);
}

fn spawn_engine_works(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    let x0 = -w * 0.06;
    let z0 = -d * 0.02;
    let shed_w = w * 0.76;
    box_part(p, &bank.cube, &pal.soot_brick, [x0, 0.52, z0], [shed_w, 0.80, d * 0.74]);
    // North-light roof: slate slopes with upright glazing, the works' signature
    let teeth = 4;
    let tw = shed_w / teeth as f32;
    let rise = 0.32;
    let ang = (rise / tw).atan();
    let len = (rise * rise + tw * tw).sqrt();
    for i in 0..teeth {
        let tx = x0 - shed_w * 0.5 + tw * (i as f32 + 0.5);
        rot_box_part(p, &bank.cube, &pal.slate, [tx, 0.92 + rise * 0.5, z0], Quat::from_rotation_z(ang), [len, 0.03, d * 0.76]);
        box_part(p, &bank.cube, &pal.glass, [tx + tw * 0.5 - 0.015, 0.92 + rise * 0.5, z0], [0.03, rise, d * 0.72]);
    }
    let front = z0 + d * 0.37;
    box_part(p, &bank.cube, &pal.dark_oak, [x0, 0.40, front], [0.50, 0.54, 0.04]);
    box_part(p, &bank.cube, &pal.cast_iron, [x0, 0.40, front + 0.01], [0.03, 0.54, 0.02]);
    spawn_window_grid(p, bank, &pal.window, &pal.stone, front, 0.58, &[x0 - w * 0.28, x0 - w * 0.16, x0 + w * 0.16, x0 + w * 0.28], 0.14, 0.30);
    // Tall chimney behind
    spawn_round_chimney(p, bank, pal, w * 0.40, -d * 0.26, 2.28, 0.11);
    // Flywheel turning in the yard and a boiler waiting to be fitted
    box_part(p, &bank.cube, &pal.dark_stone, [w * 0.40, 0.20, d * 0.22], [0.16, 0.16, 0.30]);
    spawn_turning_wheel_x(p, bank, &pal.cast_iron, &pal.crimson, [w * 0.40, 0.46, d * 0.22], 0.30, 1.8);
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.iron.clone()),
        Transform::from_xyz(-w * 0.30, 0.30, d * 0.40)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(0.30, 0.70, 0.30)),
    ));
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.copper.clone()),
        Transform::from_xyz(-w * 0.30, 0.44, d * 0.40).with_scale(Vec3::splat(0.14)),
    ));
}

fn spawn_textile_mill(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    let x0 = -w * 0.08;
    let z0 = -d * 0.04;
    let mill_w = w * 0.70;
    box_part(p, &bank.cube, &pal.soot_brick, [x0, 1.04, z0], [mill_w, 1.84, d * 0.66]);
    for y in [0.62_f32, 1.06, 1.50] {
        box_part(p, &bank.cube, &pal.stone, [x0, y, z0], [mill_w + 0.02, 0.03, d * 0.68]);
    }
    gable_part(p, bank, &pal.slate, [x0, 1.96, z0], [d * 0.70, 0.30, mill_w + 0.08], std::f32::consts::FRAC_PI_2);
    // Four storeys of tall windows, the mill's signature
    let front = z0 + d * 0.33;
    let cols = 6;
    let xs: Vec<f32> = (0..cols)
        .map(|i| x0 - mill_w * 0.5 + mill_w * (i as f32 + 0.5) / cols as f32)
        .collect();
    for y in [0.40_f32, 0.84, 1.28, 1.72] {
        spawn_window_grid(p, bank, &pal.window, &pal.stone, front, y, &xs, 0.14, 0.26);
    }
    // Stair tower with a slate cap and a water tank
    let tx = -w * 0.38;
    let tz = d * 0.30;
    box_part(p, &bank.cube, &pal.soot_brick, [tx, 1.20, tz], [0.36, 2.16, 0.36]);
    hip_part(p, bank, &pal.slate, [tx, 2.28, tz], [0.42, 0.26, 0.42], 0.0);
    box_part(p, &bank.cube, &pal.dark_oak, [tx, 0.36, tz + 0.185], [0.16, 0.34, 0.02]);
    // Engine house, chimney and bales in the yard
    let ex = w * 0.38;
    box_part(p, &bank.cube, &pal.soot_brick, [ex, 0.52, -d * 0.14], [0.46, 0.80, 0.70]);
    gable_part(p, bank, &pal.slate, [ex, 0.92, -d * 0.14], [0.52, 0.30, 0.76], 0.0);
    box_part(p, &bank.cube, &pal.window, [ex, 0.62, -d * 0.14 + 0.355], [0.12, 0.30, 0.02]);
    spawn_round_chimney(p, bank, pal, ex + 0.02, d * 0.26, 2.68, 0.11);
    for (bx, bz) in [(w * 0.14, d * 0.42), (w * 0.24, d * 0.40)] {
        box_part(p, &bank.cube, &pal.burlap, [bx, 0.22, bz], [0.24, 0.18, 0.18]);
    }
    for (k, mat) in [&pal.crimson, &pal.cobalt].iter().enumerate() {
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d((*mat).clone()),
            Transform::from_xyz(-w * 0.10 + k as f32 * 0.16, 0.20, d * 0.44)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.14, 0.34, 0.14)),
        ));
    }
}

fn spawn_gasworks(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // The gasholder: a green iron tank inside a ring of columns and girders
    let cx = w * 0.12;
    let cz = d * 0.08;
    cyl_part(p, &bank.cylinder, &pal.gas_green, [cx, 0.62, cz], [1.04, 0.96, 1.04]);
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.gas_green.clone()),
        Transform::from_xyz(cx, 1.10, cz).with_scale(Vec3::new(1.04, 0.14, 1.04)),
    ));
    let cols = 8;
    let r = 0.60;
    for k in 0..cols {
        let a = k as f32 * std::f32::consts::TAU / cols as f32;
        cyl_part(p, &bank.cylinder, &pal.cast_iron, [cx + a.cos() * r, 0.84, cz + a.sin() * r], [0.05, 1.44, 0.05]);
        let m = a + std::f32::consts::PI / cols as f32;
        let chord = 2.0 * r * (std::f32::consts::PI / cols as f32).sin();
        let mr = r * (std::f32::consts::PI / cols as f32).cos();
        for gy in [1.02_f32, 1.52] {
            p.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(pal.cast_iron.clone()),
                Transform::from_xyz(cx + m.cos() * mr, gy, cz + m.sin() * mr)
                    .with_rotation(Quat::from_rotation_y(-m))
                    .with_scale(Vec3::new(0.04, 0.05, chord)),
            ));
        }
    }
    // Retort house with its fires and chimney
    let rx = -w * 0.30;
    let rz = -d * 0.24;
    box_part(p, &bank.cube, &pal.soot_brick, [rx, 0.42, rz], [0.56, 0.60, 0.70]);
    gable_part(p, bank, &pal.slate, [rx, 0.72, rz], [0.62, 0.30, 0.76], 0.0);
    box_part(p, &bank.cube, &pal.fire_glow, [rx, 0.30, rz + 0.355], [0.16, 0.14, 0.02]);
    spawn_round_chimney(p, bank, pal, -w * 0.36, -d * 0.36, 1.95, 0.08);
    // Main between retorts and holder, and a lamp to show what it is all for
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.cast_iron.clone()),
        Transform::from_xyz(-w * 0.10, 0.24, -d * 0.10)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(0.07, 0.46, 0.07)),
    ));
    spawn_gas_lamp(p, bank, pal, [-w * 0.38, d * 0.38]);
}

fn spawn_cannery(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    let x0 = -w * 0.10;
    let z0 = -d * 0.10;
    box_part(p, &bank.cube, &pal.soot_brick, [x0, 0.42, z0], [w * 0.62, 0.60, d * 0.60]);
    gable_part(p, bank, &pal.slate, [x0, 0.72, z0], [d * 0.66, 0.34, w * 0.68], std::f32::consts::FRAC_PI_2);
    // Louvred ventilator along the ridge
    box_part(p, &bank.cube, &pal.salt_white, [x0, 1.10, z0], [0.30, 0.12, 0.18]);
    gable_part(p, bank, &pal.slate, [x0, 1.16, z0], [0.24, 0.08, 0.36], std::f32::consts::FRAC_PI_2);
    let front = z0 + d * 0.30;
    box_part(p, &bank.cube, &pal.dark_oak, [x0 - 0.20, 0.36, front], [0.26, 0.40, 0.04]);
    spawn_window_grid(p, bank, &pal.window, &pal.stone, front, 0.48, &[x0 + 0.16, x0 + 0.40], 0.14, 0.22);
    // Steam kettle vent
    cyl_part(p, &bank.cylinder, &pal.iron, [w * 0.18, 1.06, -d * 0.26], [0.07, 0.80, 0.07]);
    // Pallet of tins with red labels
    box_part(p, &bank.cube, &pal.timber, [w * 0.26, 0.17, d * 0.34], [0.42, 0.06, 0.32]);
    for layer in 0..2 {
        for ix in 0..3 {
            for iz in 0..2 {
                let tx = w * 0.26 - 0.12 + ix as f32 * 0.12;
                let tz = d * 0.34 - 0.06 + iz as f32 * 0.12;
                let ty = 0.25 + layer as f32 * 0.11;
                cyl_part(p, &bank.cylinder, &pal.tin, [tx, ty, tz], [0.09, 0.10, 0.09]);
                cyl_part(p, &bank.cylinder, &pal.crimson, [tx, ty, tz], [0.094, 0.045, 0.094]);
            }
        }
    }
    // Crates of fish waiting by the door
    for (k, fx) in [-w * 0.34, -w * 0.22].iter().enumerate() {
        box_part(p, &bank.cube, &pal.timber, [*fx, 0.20, d * 0.38 - k as f32 * 0.04], [0.20, 0.12, 0.16]);
        box_part(p, &bank.cube, &pal.brine_aqua, [*fx, 0.27, d * 0.38 - k as f32 * 0.04], [0.16, 0.02, 0.12]);
    }
}

fn spawn_market_hall(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    let hall_w = w * 0.80;
    let ez = d * 0.34;
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.14, 0.0], [w * 0.84, 0.04, d * 0.74]);
    // Cast-iron colonnade on both long sides
    let cols = 6;
    let col_xs: Vec<f32> = (0..cols)
        .map(|i| -hall_w * 0.45 + hall_w * 0.90 * i as f32 / (cols - 1) as f32)
        .collect();
    for &cx in &col_xs {
        for cz in [-ez, ez] {
            cyl_part(p, &bank.cylinder, &pal.cast_iron, [cx, 0.52, cz], [0.06, 0.76, 0.06]);
        }
    }
    for cz in [-ez, ez] {
        box_part(p, &bank.cube, &pal.cast_iron, [0.0, 0.92, cz], [hall_w, 0.05, 0.05]);
    }
    // Glass roof on iron ribs, with a glazed lantern along the ridge
    let rise = 0.44;
    let ang = (rise / ez).atan();
    let len = (rise * rise + ez * ez).sqrt();
    for side in [-1.0_f32, 1.0] {
        let q = Quat::from_rotation_x(side * ang);
        rot_box_part(p, &bank.cube, &pal.glass, [0.0, 0.92 + rise * 0.5, side * ez * 0.5], q, [hall_w, 0.025, len]);
        for &cx in &col_xs {
            rot_box_part(p, &bank.cube, &pal.cast_iron, [cx, 0.935 + rise * 0.5, side * ez * 0.5], q, [0.03, 0.035, len + 0.02]);
        }
    }
    box_part(p, &bank.cube, &pal.glass, [0.0, 1.42, 0.0], [hall_w * 0.70, 0.12, 0.20]);
    gable_part(p, bank, &pal.slate, [0.0, 1.48, 0.0], [0.30, 0.10, hall_w * 0.72], std::f32::consts::FRAC_PI_2);
    // Brick gable ends with round fanlights
    for side in [-1.0_f32, 1.0] {
        let gx = side * w * 0.41;
        box_part(p, &bank.cube, &pal.soot_brick, [gx, 0.52, 0.0], [0.12, 0.80, d * 0.72]);
        gable_part(p, bank, &pal.soot_brick, [gx, 0.92, 0.0], [d * 0.72, rise, 0.12], std::f32::consts::FRAC_PI_2);
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.window.clone()),
            Transform::from_xyz(gx + side * 0.065, 0.98, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.28, 0.02, 0.28)),
        ));
        box_part(p, &bank.cube, &pal.dark_oak, [gx + side * 0.065, 0.42, 0.0], [0.02, 0.50, 0.36]);
    }
    // Stalls under the glass: tins, coal and cloth
    for (k, sx) in [-0.72_f32, 0.0, 0.72].iter().enumerate() {
        box_part(p, &bank.cube, &pal.timber, [*sx, 0.30, 0.0], [0.40, 0.05, 0.30]);
        for lx in [*sx - 0.17, *sx + 0.17] {
            box_part(p, &bank.cube, &pal.dark_oak, [lx, 0.22, 0.0], [0.04, 0.16, 0.26]);
        }
        match k {
            0 => {
                for tx in [-0.10_f32, 0.0, 0.10] {
                    cyl_part(p, &bank.cylinder, &pal.tin, [*sx + tx, 0.37, 0.0], [0.08, 0.09, 0.08]);
                }
            }
            1 => {
                p.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(pal.coal_black.clone()),
                    Transform::from_xyz(*sx, 0.40, 0.0).with_scale(Vec3::new(0.28, 0.16, 0.24)),
                ));
            }
            _ => {
                for (j, mat) in [&pal.crimson, &pal.cobalt, &pal.saffron].iter().enumerate() {
                    box_part(p, &bank.cube, mat, [*sx - 0.10 + j as f32 * 0.10, 0.36, 0.0], [0.08, 0.06, 0.22]);
                }
            }
        }
    }
    // Name board and lamps at the front
    box_part(p, &bank.cube, &pal.dark_oak, [0.0, 1.02, ez + 0.02], [0.90, 0.12, 0.03]);
    box_part(p, &bank.cube, &pal.gold_brass, [0.0, 1.02, ez + 0.04], [0.60, 0.04, 0.01]);
    spawn_gas_lamp(p, bank, pal, [-w * 0.46, d * 0.44]);
    spawn_gas_lamp(p, bank, pal, [w * 0.46, d * 0.44]);
}

/// An electric street lamp: a slim pole, a curved arm and a glowing lamp.
fn spawn_electric_lamp(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, xz: [f32; 2]) {
    cyl_part(p, &bank.cylinder, &pal.tram_green, [xz[0], 0.66, xz[1]], [0.035, 1.08, 0.035]);
    cyl_part(p, &bank.cylinder, &pal.tram_green, [xz[0], 0.20, xz[1]], [0.07, 0.12, 0.07]);
    box_part(p, &bank.cube, &pal.tram_green, [xz[0] - 0.06, 1.18, xz[1]], [0.14, 0.025, 0.025]);
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.bulb_glow.clone()),
        Transform::from_xyz(xz[0] - 0.13, 1.12, xz[1]).with_scale(Vec3::new(0.08, 0.10, 0.08)),
    ));
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.tram_green.clone()),
        Transform::from_xyz(xz[0] - 0.13, 1.18, xz[1]).with_scale(Vec3::new(0.12, 0.05, 0.12)),
    ));
}

/// A wireless aerial on a roof: a mast with two crossbars.
fn spawn_aerial(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, x: f32, y: f32, z: f32) {
    cyl_part(p, &bank.cylinder, &pal.cast_iron, [x, y + 0.24, z], [0.018, 0.48, 0.018]);
    box_part(p, &bank.cube, &pal.cast_iron, [x, y + 0.40, z], [0.30, 0.015, 0.015]);
    box_part(p, &bank.cube, &pal.cast_iron, [x, y + 0.30, z], [0.20, 0.015, 0.015]);
}

/// A strut between two points, for lattices and wires.
fn strut(p: &mut ChildSpawnerCommands, bank: &AssetBank, mat: &Handle<StandardMaterial>, a: Vec3, b: Vec3, thick: f32) {
    let dir = b - a;
    let len = dir.length();
    if len < 1e-4 {
        return;
    }
    p.spawn((
        Mesh3d(bank.cube.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation((a + b) * 0.5)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, dir / len))
            .with_scale(Vec3::new(thick, len, thick)),
    ));
}

/// A tapering four-legged steel lattice mast with rings and one brace per face per bay.
#[allow(clippy::too_many_arguments)]
fn spawn_lattice_mast(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    mat: &Handle<StandardMaterial>,
    x: f32,
    z: f32,
    base_y: f32,
    height: f32,
    base_half: f32,
    top_half: f32,
) {
    let corner = |f: f32, sx: f32, sz: f32| {
        let h = base_half + (top_half - base_half) * f;
        Vec3::new(x + sx * h, base_y + height * f, z + sz * h)
    };
    let corners = [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for (sx, sz) in corners {
        strut(p, bank, mat, corner(0.0, sx, sz), corner(1.0, sx, sz), 0.04);
    }
    let bays = ((height / 0.36).round() as i32).max(2);
    for i in 1..=bays {
        let f0 = (i - 1) as f32 / bays as f32;
        let f1 = i as f32 / bays as f32;
        for k in 0..4 {
            let (ax, az) = corners[k];
            let (bx, bz) = corners[(k + 1) % 4];
            strut(p, bank, mat, corner(f1, ax, az), corner(f1, bx, bz), 0.022);
            strut(p, bank, mat, corner(f0, ax, az), corner(f1, bx, bz), 0.018);
        }
    }
}

/// An electric tram along local X: green below, cream above, a clerestory roof and trolley pole.
fn spawn_tram(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, pos: [f32; 3]) {
    let [x, y, z] = pos;
    box_part(p, &bank.cube, &pal.tram_green, [x, y + 0.14, z], [0.76, 0.16, 0.24]);
    box_part(p, &bank.cube, &pal.faience, [x, y + 0.32, z], [0.76, 0.20, 0.24]);
    box_part(p, &bank.cube, &pal.window, [x, y + 0.33, z + 0.122], [0.66, 0.11, 0.01]);
    box_part(p, &bank.cube, &pal.window, [x, y + 0.33, z - 0.122], [0.66, 0.11, 0.01]);
    box_part(p, &bank.cube, &pal.dark_stone, [x, y + 0.44, z], [0.80, 0.04, 0.26]);
    box_part(p, &bank.cube, &pal.dark_stone, [x, y + 0.48, z], [0.52, 0.04, 0.14]);
    box_part(p, &bank.cube, &pal.gold_brass, [x, y + 0.22, z + 0.122], [0.10, 0.04, 0.01]);
    strut(p, bank, &pal.cast_iron, Vec3::new(x, y + 0.50, z), Vec3::new(x - 0.34, y + 0.86, z), 0.015);
    for wx in [x - 0.24, x + 0.24] {
        box_part(p, &bank.cube, &pal.coal_black, [wx, y + 0.04, z], [0.18, 0.06, 0.20]);
    }
}

/// A small open tourer of the Electric Age, along local X.
fn spawn_motor_car(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, pos: [f32; 3]) {
    let [x, y, z] = pos;
    box_part(p, &bank.cube, &pal.wine, [x - 0.03, y + 0.11, z], [0.30, 0.08, 0.16]);
    box_part(p, &bank.cube, &pal.wine, [x + 0.16, y + 0.10, z], [0.12, 0.07, 0.12]);
    box_part(p, &bank.cube, &pal.gold_brass, [x + 0.225, y + 0.10, z], [0.01, 0.07, 0.10]);
    box_part(p, &bank.cube, &pal.dark_oak, [x - 0.06, y + 0.17, z], [0.14, 0.05, 0.14]);
    box_part(p, &bank.cube, &pal.glass, [x + 0.08, y + 0.19, z], [0.01, 0.08, 0.14]);
    box_part(p, &bank.cube, &pal.coal_black, [x - 0.17, y + 0.18, z], [0.06, 0.06, 0.15]);
    for (wx, wz) in [(x - 0.10, z - 0.085), (x - 0.10, z + 0.085), (x + 0.14, z - 0.075), (x + 0.14, z + 0.075)] {
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.coal_black.clone()),
            Transform::from_xyz(wx, y + 0.05, wz)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.10, 0.03, 0.10)),
        ));
    }
    for lz in [z - 0.05, z + 0.05] {
        p.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(pal.gold_brass.clone()),
            Transform::from_xyz(x + 0.23, y + 0.15, lz).with_scale(Vec3::splat(0.035)),
        ));
    }
}

fn spawn_copper_mine(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Winding engine house in red brick with a tall stack
    let ex = -w * 0.24;
    let ez = -d * 0.18;
    box_part(p, &bank.cube, &pal.terracotta, [ex, 0.48, ez], [0.62, 0.72, 0.62]);
    gable_part(p, bank, &pal.tile_red, [ex, 0.84, ez], [0.68, 0.30, 0.68], 0.0);
    box_part(p, &bank.cube, &pal.window, [ex, 0.52, ez + 0.315], [0.14, 0.26, 0.02]);
    spawn_round_chimney(p, bank, pal, -w * 0.44, -d * 0.38, 1.58, 0.07);
    // Steel lattice headframe with its winding wheel
    let sx = w * 0.18;
    let sz = d * 0.08;
    box_part(p, &bank.cube, &pal.dark_stone, [sx, 0.16, sz], [0.56, 0.06, 0.48]);
    spawn_lattice_mast(p, bank, &pal.iron, sx, sz, 0.18, 1.48, 0.22, 0.12);
    strut(p, bank, &pal.iron, Vec3::new(sx, 1.60, sz), Vec3::new(sx - 0.40, 0.20, sz - 0.42), 0.05);
    box_part(p, &bank.cube, &pal.iron, [sx, 1.66, sz], [0.34, 0.05, 0.12]);
    spawn_turning_wheel_x(p, bank, &pal.copper, &pal.cast_iron, [sx, 1.74, sz], 0.26, 1.2);
    cyl_part(p, &bank.cylinder, &pal.coal_black, [sx, 0.96, sz + 0.26], [0.012, 1.50, 0.012]);
    // Green-stained spoil heaps, ore tubs and copper ingots
    for (hx, hz, s) in [(w * 0.34, -d * 0.32, 0.50_f32), (-w * 0.36, d * 0.34, 0.36)] {
        p.spawn((
            Mesh3d(bank.cone.clone()),
            MeshMaterial3d(pal.verdigris.clone()),
            Transform::from_xyz(hx, 0.12 + s * 0.32, hz).with_scale(Vec3::new(s, s * 0.62, s)),
        ));
    }
    for rx in [sx - 0.08, sx + 0.08] {
        box_part(p, &bank.cube, &pal.iron, [rx, 0.135, d * 0.36], [0.02, 0.02, 0.62]);
    }
    box_part(p, &bank.cube, &pal.cast_iron, [sx, 0.22, d * 0.36], [0.22, 0.14, 0.28]);
    box_part(p, &bank.cube, &pal.verdigris, [sx, 0.30, d * 0.36], [0.18, 0.03, 0.24]);
    for k in 0..3 {
        box_part(p, &bank.cube, &pal.copper, [-w * 0.08 + k as f32 * 0.09, 0.17 + (k % 2) as f32 * 0.04, d * 0.40], [0.08, 0.04, 0.18]);
    }
}

fn spawn_power_station(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Turbine hall: red brick, tall round-headed windows, a slate roof with a lantern
    let hx = -w * 0.08;
    let hz = -d * 0.04;
    let hall_w = w * 0.66;
    box_part(p, &bank.cube, &pal.terracotta, [hx, 0.78, hz], [hall_w, 1.32, d * 0.62]);
    box_part(p, &bank.cube, &pal.faience, [hx, 1.46, hz], [hall_w + 0.04, 0.06, d * 0.64]);
    gable_part(p, bank, &pal.slate, [hx, 1.49, hz], [d * 0.66, 0.42, hall_w + 0.06], std::f32::consts::FRAC_PI_2);
    box_part(p, &bank.cube, &pal.glass, [hx, 1.86, hz], [hall_w * 0.70, 0.10, 0.18]);
    let front = hz + d * 0.31;
    for k in 0..4 {
        let wx = hx - hall_w * 0.375 + k as f32 * hall_w * 0.25;
        box_part(p, &bank.cube, &pal.faience, [wx, 0.82, front], [0.22, 0.96, 0.04]);
        box_part(p, &bank.cube, &pal.window, [wx, 0.80, front + 0.015], [0.16, 0.86, 0.03]);
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.window.clone()),
            Transform::from_xyz(wx, 1.23, front + 0.015)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.16, 0.03, 0.16)),
        ));
    }
    box_part(p, &bank.cube, &pal.faience, [hx, 1.36, front + 0.02], [0.70, 0.10, 0.02]);
    // Two tall stacks behind the boiler house
    box_part(p, &bank.cube, &pal.terracotta, [-w * 0.30, 0.56, -d * 0.34], [0.56, 0.88, 0.30]);
    spawn_round_chimney(p, bank, pal, -w * 0.30, -d * 0.30, 2.80, 0.10);
    spawn_round_chimney(p, bank, pal, -w * 0.08, -d * 0.30, 2.80, 0.10);
    // Transformer yard with insulators and a lattice pylon
    let tx = w * 0.36;
    box_part(p, &bank.cube, &pal.dark_stone, [tx, 0.14, d * 0.04], [0.60, 0.04, d * 0.80]);
    for (k, tz) in [-d * 0.22, d * 0.06].iter().enumerate() {
        box_part(p, &bank.cube, &pal.gas_green, [tx, 0.34, *tz], [0.30, 0.36, 0.24]);
        for ix in [-0.09_f32, 0.0, 0.09] {
            cyl_part(p, &bank.cylinder, &pal.salt_white, [tx + ix, 0.60 + k as f32 * 0.0, *tz], [0.04, 0.16, 0.04]);
        }
    }
    spawn_lattice_mast(p, bank, &pal.iron, tx, d * 0.34, 0.16, 1.70, 0.16, 0.05);
    box_part(p, &bank.cube, &pal.iron, [tx, 1.66, d * 0.34], [0.50, 0.03, 0.03]);
    box_part(p, &bank.cube, &pal.iron, [tx, 1.40, d * 0.34], [0.36, 0.03, 0.03]);
    for ix in [-0.24_f32, 0.0, 0.24] {
        cyl_part(p, &bank.cylinder, &pal.salt_white, [tx + ix, 1.62, d * 0.34], [0.03, 0.08, 0.03]);
    }
    box_part(p, &bank.cube, &pal.bulb_glow, [hx, 0.42, front + 0.03], [0.10, 0.06, 0.01]);
}

fn spawn_lamp_works(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Brick works with a glass roof
    box_part(p, &bank.cube, &pal.terracotta, [0.0, 0.48, -d * 0.06], [w * 0.78, 0.72, d * 0.62]);
    box_part(p, &bank.cube, &pal.faience, [0.0, 0.86, -d * 0.06], [w * 0.80, 0.05, d * 0.64]);
    let ez = d * 0.31;
    let rise = 0.28;
    let ang = (rise / ez).atan();
    let len = (rise * rise + ez * ez).sqrt();
    for side in [-1.0_f32, 1.0] {
        rot_box_part(p, &bank.cube, &pal.glass, [0.0, 0.88 + rise * 0.5, -d * 0.06 + side * ez * 0.5], Quat::from_rotation_x(side * ang), [w * 0.78, 0.025, len]);
    }
    let front = -d * 0.06 + d * 0.31;
    spawn_window_grid(p, bank, &pal.window, &pal.faience, front, 0.52, &[-w * 0.26, w * 0.26], 0.18, 0.30);
    box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.38, front + 0.005], [0.24, 0.44, 0.03]);
    // The great bulb on the roof, the works' sign
    cyl_part(p, &bank.cylinder, &pal.gold_brass, [w * 0.24, 1.26, -d * 0.18], [0.20, 0.18, 0.20]);
    for y in [1.20_f32, 1.26, 1.32] {
        cyl_part(p, &bank.cylinder, &pal.iron, [w * 0.24, y, -d * 0.18], [0.215, 0.02, 0.215]);
    }
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.bulb_glow.clone()),
        Transform::from_xyz(w * 0.24, 1.56, -d * 0.18).with_scale(Vec3::new(0.46, 0.52, 0.46)),
    ));
    box_part(p, &bank.cube, &pal.iron, [w * 0.24, 1.14, -d * 0.18], [0.36, 0.04, 0.36]);
    // Crates of finished bulbs by the door
    for (k, cx) in [-w * 0.32, -w * 0.18].iter().enumerate() {
        box_part(p, &bank.cube, &pal.timber, [*cx, 0.20 + k as f32 * 0.0, d * 0.40], [0.20, 0.14, 0.16]);
        for bx in [-0.05_f32, 0.05] {
            p.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(pal.bulb_glow.clone()),
                Transform::from_xyz(*cx + bx, 0.30, d * 0.40).with_scale(Vec3::splat(0.07)),
            ));
        }
    }
    spawn_electric_lamp(p, bank, pal, [w * 0.44, d * 0.44]);
}

fn spawn_wireless_works(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Two-storey works in cream faience with a flat roof and a lit name band
    let x0 = -w * 0.14;
    box_part(p, &bank.cube, &pal.faience, [x0, 0.68, -d * 0.04], [w * 0.62, 1.12, d * 0.64]);
    box_part(p, &bank.cube, &pal.terracotta, [x0, 0.22, -d * 0.04], [w * 0.64, 0.20, d * 0.66]);
    box_part(p, &bank.cube, &pal.faience, [x0, 1.27, -d * 0.04], [w * 0.66, 0.06, d * 0.68]);
    let front = -d * 0.04 + d * 0.32;
    spawn_window_grid(p, bank, &pal.window, &pal.terracotta, front, 0.58, &[x0 - 0.30, x0 + 0.30], 0.20, 0.24);
    spawn_window_grid(p, bank, &pal.window, &pal.terracotta, front, 1.00, &[x0 - 0.30, x0, x0 + 0.30], 0.18, 0.22);
    box_part(p, &bank.cube, &pal.dark_oak, [x0, 0.40, front + 0.005], [0.20, 0.40, 0.03]);
    box_part(p, &bank.cube, &pal.bulb_glow, [x0, 0.74, front + 0.02], [0.50, 0.06, 0.01]);
    // The tall aerial mast with a red lamp, and a wire down to the roof
    let mx = w * 0.32;
    let mz = -d * 0.22;
    box_part(p, &bank.cube, &pal.dark_stone, [mx, 0.16, mz], [0.36, 0.06, 0.36]);
    spawn_lattice_mast(p, bank, &pal.iron, mx, mz, 0.18, 2.70, 0.14, 0.03);
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.fire_glow.clone()),
        Transform::from_xyz(mx, 2.92, mz).with_scale(Vec3::splat(0.08)),
    ));
    strut(p, bank, &pal.coal_black, Vec3::new(mx, 2.80, mz), Vec3::new(x0 - 0.20, 1.32, -d * 0.04), 0.012);
    strut(p, bank, &pal.coal_black, Vec3::new(mx, 2.40, mz), Vec3::new(mx + 0.30, 0.16, d * 0.30), 0.010);
    // Wireless sets crated for the store
    for k in 0..2 {
        let cx = w * 0.28 + k as f32 * 0.16 - 0.08;
        box_part(p, &bank.cube, &pal.coffee_brown, [cx, 0.22, d * 0.36], [0.14, 0.14, 0.10]);
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.burlap.clone()),
            Transform::from_xyz(cx, 0.24, d * 0.36 + 0.051)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.08, 0.01, 0.08)),
        ));
    }
}

fn spawn_tram_depot(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Long brick shed with three arched bays and a slate roof
    let z0 = -d * 0.14;
    box_part(p, &bank.cube, &pal.terracotta, [0.0, 0.52, z0], [w * 0.86, 0.80, d * 0.52]);
    box_part(p, &bank.cube, &pal.faience, [0.0, 0.94, z0], [w * 0.88, 0.05, d * 0.54]);
    gable_part(p, bank, &pal.slate, [0.0, 0.96, z0], [d * 0.56, 0.34, w * 0.90], std::f32::consts::FRAC_PI_2);
    let front = z0 + d * 0.26;
    for k in 0..3 {
        let bx = -w * 0.28 + k as f32 * w * 0.28;
        box_part(p, &bank.cube, &pal.coal_black, [bx, 0.40, front + 0.005], [0.40, 0.52, 0.03]);
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.coal_black.clone()),
            Transform::from_xyz(bx, 0.66, front + 0.005)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.40, 0.03, 0.40)),
        ));
        box_part(p, &bank.cube, &pal.faience, [bx, 0.88, front + 0.02], [0.10, 0.08, 0.02]);
        // Rails out of each bay
        for rx in [bx - 0.08, bx + 0.08] {
            box_part(p, &bank.cube, &pal.iron, [rx, 0.13, d * 0.30], [0.02, 0.015, d * 0.42]);
        }
    }
    // A tram waiting at the front, under its wire
    p.spawn((
        Transform::from_xyz(w * 0.0, 0.12, d * 0.36).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        Visibility::default(),
    ))
    .with_children(|t| spawn_tram(t, bank, pal, [0.0, 0.0, 0.0]));
    for px in [-w * 0.44, w * 0.44] {
        cyl_part(p, &bank.cylinder, &pal.tram_green, [px, 0.62, d * 0.44], [0.04, 1.00, 0.04]);
    }
    box_part(p, &bank.cube, &pal.coal_black, [0.0, 1.08, d * 0.44], [w * 0.88, 0.012, 0.012]);
    box_part(p, &bank.cube, &pal.gold_brass, [0.0, 0.88, front + 0.025], [0.50, 0.04, 0.01]);
}

fn spawn_picture_house(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Auditorium behind, a stepped cream front with a lit canopy and a tall sign
    box_part(p, &bank.cube, &pal.terracotta, [0.0, 0.60, -d * 0.12], [w * 0.74, 0.96, d * 0.56]);
    hip_part(p, bank, &pal.slate, [0.0, 1.08, -d * 0.12], [d * 0.58, 0.20, w * 0.76], std::f32::consts::FRAC_PI_2);
    let front = d * 0.20;
    box_part(p, &bank.cube, &pal.faience, [0.0, 0.76, front], [w * 0.80, 1.28, 0.16]);
    box_part(p, &bank.cube, &pal.faience, [0.0, 1.46, front], [w * 0.52, 0.14, 0.16]);
    box_part(p, &bank.cube, &pal.faience, [0.0, 1.58, front], [w * 0.26, 0.12, 0.16]);
    for fx in [-w * 0.30, -w * 0.10, w * 0.10, w * 0.30] {
        box_part(p, &bank.cube, &pal.saffron, [fx, 1.06, front + 0.085], [0.03, 0.56, 0.01]);
    }
    // Canopy over the doors, lined with bulbs
    let cz = front + 0.20;
    box_part(p, &bank.cube, &pal.cast_iron, [0.0, 0.66, cz], [w * 0.72, 0.06, 0.30]);
    for k in 0..7 {
        let bx = -w * 0.33 + k as f32 * w * 0.11;
        p.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(pal.bulb_glow.clone()),
            Transform::from_xyz(bx, 0.62, cz + 0.15).with_scale(Vec3::splat(0.05)),
        ));
    }
    for dx in [-0.18_f32, 0.0, 0.18] {
        box_part(p, &bank.cube, &pal.gold_brass, [dx, 0.36, front + 0.085], [0.14, 0.40, 0.02]);
        box_part(p, &bank.cube, &pal.glass, [dx, 0.40, front + 0.095], [0.10, 0.20, 0.01]);
    }
    // Posters either side of the doors
    for (k, px) in [-w * 0.32, w * 0.32].iter().enumerate() {
        let mat = if k == 0 { &pal.cobalt } else { &pal.crimson };
        box_part(p, &bank.cube, mat, [*px, 0.38, front + 0.085], [0.16, 0.24, 0.01]);
    }
    // Tall vertical sign with a column of lights
    let sx = w * 0.28;
    box_part(p, &bank.cube, &pal.crimson, [sx, 1.30, front + 0.16], [0.06, 0.70, 0.16]);
    for k in 0..5 {
        p.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(pal.bulb_glow.clone()),
            Transform::from_xyz(sx + 0.035, 1.04 + k as f32 * 0.13, front + 0.16).with_scale(Vec3::splat(0.04)),
        ));
    }
}

fn spawn_department_store(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Three floors of cream stone, big shop windows under awnings, a domed corner
    let x0 = -w * 0.06;
    let body_w = w * 0.74;
    box_part(p, &bank.cube, &pal.faience, [x0, 0.96, -d * 0.02], [body_w, 1.68, d * 0.68]);
    for y in [0.70_f32, 1.20, 1.70] {
        box_part(p, &bank.cube, &pal.faience, [x0, y, -d * 0.02], [body_w + 0.04, 0.05, d * 0.72]);
    }
    hip_part(p, bank, &pal.slate, [x0, 1.80, -d * 0.02], [d * 0.62, 0.24, body_w - 0.04], std::f32::consts::FRAC_PI_2);
    let front = -d * 0.02 + d * 0.34;
    let n = 4;
    let xs: Vec<f32> = (0..n).map(|i| x0 - body_w * 0.5 + body_w * (i as f32 + 0.5) / n as f32).collect();
    for &x in &xs {
        // Plate-glass shop window with goods behind and a striped awning
        box_part(p, &bank.cube, &pal.window, [x, 0.42, front + 0.015], [body_w / n as f32 - 0.10, 0.44, 0.03]);
        rot_box_part(p, &bank.cube, &pal.tram_green, [x, 0.72, front + 0.10], Quat::from_rotation_x(0.45), [body_w / n as f32 - 0.06, 0.02, 0.22]);
        box_part(p, &bank.cube, &pal.salt_white, [x, 0.665, front + 0.19], [body_w / n as f32 - 0.06, 0.05, 0.02]);
    }
    spawn_window_grid(p, bank, &pal.window, &pal.terracotta, front, 0.96, &xs, 0.20, 0.30);
    spawn_window_grid(p, bank, &pal.window, &pal.terracotta, front, 1.44, &xs, 0.20, 0.28);
    box_part(p, &bank.cube, &pal.tram_green, [x0, 1.76, front + 0.04], [body_w * 0.60, 0.10, 0.02]);
    box_part(p, &bank.cube, &pal.gold_brass, [x0, 1.76, front + 0.055], [body_w * 0.50, 0.04, 0.01]);
    // Corner rotunda with a green dome, a flag and a clock
    let rx = w * 0.36;
    let rz = d * 0.22;
    cyl_part(p, &bank.cylinder, &pal.faience, [rx, 1.02, rz], [0.58, 1.80, 0.58]);
    for y in [0.70_f32, 1.20, 1.70] {
        cyl_part(p, &bank.cylinder, &pal.faience, [rx, y, rz], [0.62, 0.05, 0.62]);
    }
    for y in [0.96_f32, 1.44] {
        box_part(p, &bank.cube, &pal.window, [rx, y, rz + 0.29], [0.16, 0.28, 0.02]);
        box_part(p, &bank.cube, &pal.window, [rx + 0.29, y, rz], [0.02, 0.28, 0.16]);
    }
    box_part(p, &bank.cube, &pal.dark_oak, [rx + 0.20, 0.38, rz + 0.20], [0.20, 0.40, 0.02]);
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.verdigris.clone()),
        Transform::from_xyz(rx, 1.92, rz).with_scale(Vec3::new(0.62, 0.52, 0.62)),
    ));
    cyl_part(p, &bank.cylinder, &pal.cast_iron, [rx, 2.40, rz], [0.02, 0.44, 0.02]);
    box_part(p, &bank.cube, &pal.crimson, [rx + 0.10, 2.52, rz], [0.18, 0.12, 0.01]);
    spawn_clock_face(p, bank, pal, [rx + 0.21, 1.70, rz + 0.21], 0.16);
    spawn_electric_lamp(p, bank, pal, [-w * 0.46, d * 0.44]);
}

fn spawn_airship_mast(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // The mooring mast: a tall tapering lattice with a platform and the mooring cone on top
    let mx = w * 0.06;
    let mz = -d * 0.04;
    box_part(p, &bank.cube, &pal.dark_stone, [mx, 0.15, mz], [0.70, 0.06, 0.70]);
    spawn_lattice_mast(p, bank, &pal.iron, mx, mz, 0.18, 2.70, 0.30, 0.10);
    cyl_part(p, &bank.cylinder, &pal.iron, [mx, 2.90, mz], [0.40, 0.04, 0.40]);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        cyl_part(p, &bank.cylinder, &pal.cast_iron, [mx + a.cos() * 0.19, 2.98, mz + a.sin() * 0.19], [0.015, 0.14, 0.015]);
    }
    cyl_part(p, &bank.cylinder, &pal.iron, [mx, 3.04, mz], [0.10, 0.24, 0.10]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.gold_brass.clone()),
        Transform::from_xyz(mx, 3.22, mz).with_scale(Vec3::new(0.14, 0.14, 0.14)),
    ));
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.fire_glow.clone()),
        Transform::from_xyz(mx, 3.32, mz).with_scale(Vec3::splat(0.06)),
    ));
    // Lift cage inside the lattice
    box_part(p, &bank.cube, &pal.tram_green, [mx, 1.20, mz], [0.14, 0.20, 0.14]);
    cyl_part(p, &bank.cylinder, &pal.coal_black, [mx, 2.0, mz], [0.01, 1.60, 0.01]);
    // Booking office and winch house at the foot
    let ox = -w * 0.30;
    let oz = d * 0.24;
    box_part(p, &bank.cube, &pal.faience, [ox, 0.36, oz], [0.46, 0.48, 0.40]);
    hip_part(p, bank, &pal.tile_red, [ox, 0.60, oz], [0.50, 0.18, 0.44], 0.0);
    box_part(p, &bank.cube, &pal.window, [ox, 0.40, oz + 0.205], [0.24, 0.16, 0.02]);
    box_part(p, &bank.cube, &pal.terracotta, [w * 0.34, 0.28, d * 0.30], [0.30, 0.32, 0.26]);
    cyl_part(p, &bank.cylinder, &pal.cast_iron, [w * 0.34, 0.50, d * 0.30], [0.16, 0.12, 0.16]);
    // Mooring cables to the ground anchors and a windsock
    for (ax, az) in [(-w * 0.42, -d * 0.40), (w * 0.42, -d * 0.40)] {
        strut(p, bank, &pal.coal_black, Vec3::new(mx, 2.86, mz), Vec3::new(ax, 0.16, az), 0.010);
        box_part(p, &bank.cube, &pal.dark_stone, [ax, 0.16, az], [0.08, 0.08, 0.08]);
    }
    cyl_part(p, &bank.cylinder, &pal.cast_iron, [-w * 0.42, 0.62, -d * 0.10], [0.02, 1.00, 0.02]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.saffron.clone()),
        Transform::from_xyz(-w * 0.34, 1.06, -d * 0.10)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(0.10, 0.20, 0.10)),
    ));
}

fn spawn_generic_archetype(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    pal: &Palette,
    archetype: &str,
    w: f32,
    d: f32,
) {
    let wall = if matches!(archetype, "cabin" | "dock_hut") {
        &pal.timber
    } else {
        &pal.fachwerk
    };
    box_part(p, &bank.cube, wall, [0.0, 0.46, 0.0], [w * 0.78, 0.68, d * 0.74]);
    gable_part(p, bank, &pal.roof, [0.0, 0.80, 0.0], [w * 0.84, 0.48, d * 0.80], 0.0);
}

#[derive(Component)]
pub struct FireWatchBell {
    pub building_id: u32,
    pub clock: f32,
}

#[derive(Component)]
pub struct FireWatchYardPump {
    pub building_id: u32,
    pub clock: f32,
}

fn spawn_fire_watch(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32, building_id: u32) {
    use std::f32::consts::FRAC_PI_2;
    // A cobbled yard (stepped cleanly above the 0.12 plinth)
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.08, 0.0], [w * 0.94, 0.10, d * 0.94]);
    // The engine house: timber-framed plaster under red tiles, with wide red doors
    let (hx, hz) = (-w * 0.14, -d * 0.12);
    box_part(p, &bank.cube, &pal.fachwerk, [hx, 0.50, hz], [w * 0.60, 0.74, d * 0.56]);
    gable_part(p, bank, &pal.tile_red, [hx, 0.87, hz], [w * 0.66, 0.40, d * 0.62], FRAC_PI_2);
    for side in [-1.0_f32, 1.0] {
        box_part(p, &bank.cube, &pal.crimson, [hx + side * 0.15, 0.40, hz + d * 0.285], [0.27, 0.52, 0.03]);
    }
    box_part(p, &bank.cube, &pal.dark_oak, [hx, 0.68, hz + d * 0.285], [0.62, 0.05, 0.04]);
    // Leather buckets hung along the side wall
    for k in 0..4 {
        let z = hz - d * 0.16 + k as f32 * 0.17;
        cyl_part(p, &bank.cylinder, &pal.coffee_brown, [hx - w * 0.31, 0.55, z], [0.09, 0.11, 0.09]);
    }
    // The bell tower: four posts, a railed platform, a swinging alarm bell and a pyramid roof
    let (tx, tz) = (w * 0.27, -d * 0.24);
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        box_part(p, &bank.cube, &pal.dark_oak, [tx + sx * 0.16, 0.95, tz + sz * 0.16], [0.06, 1.75, 0.06]);
    }
    for y in [0.62_f32, 1.22] {
        box_part(p, &bank.cube, &pal.timber, [tx, y, tz], [0.40, 0.04, 0.40]);
    }
    box_part(p, &bank.cube, &pal.timber, [tx, 1.82, tz], [0.42, 0.05, 0.42]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.tile_red.clone()),
        Transform::from_xyz(tx, 2.02, tz).with_scale(Vec3::new(0.56, 0.38, 0.56)),
    ));
    p.spawn((
        Transform::from_xyz(tx, 1.76, tz),
        Visibility::default(),
        FireWatchBell { building_id, clock: 0.0 },
    ))
    .with_children(|bell| {
        bell.spawn((
            Mesh3d(bank.cone.clone()),
            MeshMaterial3d(pal.gold_brass.clone()),
            Transform::from_xyz(0.0, -0.14, 0.0).with_scale(Vec3::new(0.22, 0.24, 0.22)),
        ));
        bell.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(pal.gold_brass.clone()),
            Transform::from_xyz(0.0, -0.26, 0.0).with_scale(Vec3::splat(0.07)),
        ));
    });
    // A ladder leaning on the engine house
    let lx = hx + w * 0.10;
    for side in [-0.09_f32, 0.09] {
        rot_box_part(p, &bank.cube, &pal.timber, [lx + side, 0.50, hz + d * 0.33], Quat::from_rotation_x(-0.22), [0.03, 0.86, 0.03]);
    }
    for k in 0..5 {
        let y = 0.18 + k as f32 * 0.16;
        let z = hz + d * 0.33 + (0.50 - y) * 0.22;
        box_part(p, &bank.cube, &pal.timber, [lx, y, z], [0.20, 0.02, 0.02]);
    }
    // The red pump cart in the yard: a tank, a brass pump, a rocking handle, a coiled hose and two wheels
    let (cx, cz) = (w * 0.22, d * 0.26);
    box_part(p, &bank.cube, &pal.crimson, [cx, 0.36, cz], [0.30, 0.20, 0.50]);
    cyl_part(p, &bank.cylinder, &pal.gold_brass, [cx, 0.56, cz - 0.08], [0.10, 0.22, 0.10]);
    p.spawn((
        Transform::from_xyz(cx, 0.68, cz - 0.08),
        Visibility::default(),
        FireWatchYardPump { building_id, clock: 0.0 },
    ))
    .with_children(|pump| {
        box_part(pump, &bank.cube, &pal.dark_oak, [0.0, 0.0, 0.0], [0.38, 0.035, 0.035]);
    });
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.coal_black.clone()),
        Transform::from_xyz(cx, 0.50, cz + 0.14).with_scale(Vec3::new(0.18, 0.06, 0.18)),
    ));
    for side in [-1.0_f32, 1.0] {
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.dark_oak.clone()),
            Transform::from_xyz(cx + side * 0.17, 0.26, cz)
                .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                .with_scale(Vec3::new(0.30, 0.04, 0.30)),
        ));
    }
    box_part(p, &bank.cube, &pal.dark_oak, [cx, 0.32, cz + 0.38], [0.04, 0.04, 0.34]);
    // On-duty watchman in crimson brigade tunic and brass-crested helmet
    let (wx, wz) = (hx - 0.04, d * 0.34);
    for sx in [-0.05_f32, 0.05] {
        box_part(p, &bank.cube, &pal.coal_black, [wx + sx, 0.24, wz], [0.065, 0.22, 0.075]);
    }
    box_part(p, &bank.cube, &pal.crimson, [wx, 0.45, wz], [0.20, 0.23, 0.135]);
    box_part(p, &bank.cube, &pal.skin, [wx, 0.63, wz], [0.13, 0.13, 0.13]);
    box_part(p, &bank.cube, &pal.coal_black, [wx, 0.70, wz], [0.16, 0.05, 0.17]);
    box_part(p, &bank.cube, &pal.gold_brass, [wx, 0.735, wz], [0.03, 0.04, 0.14]);
    // Water barrels by the door
    for (bx, bz) in [(hx + w * 0.28, hz + d * 0.36), (hx + w * 0.36, hz + d * 0.30)] {
        cyl_part(p, &bank.cylinder, &pal.timber, [bx, 0.28, bz], [0.16, 0.26, 0.16]);
        cyl_part(p, &bank.cylinder, &pal.iron, [bx, 0.34, bz], [0.165, 0.025, 0.165]);
    }
}

/// Rings the Fire Watch's tower bell and rocks its yard pump whenever its brigade is fighting a fire.
pub fn animate_fire_watches(
    time: Res<Time>,
    game: Res<crate::state::GameSim>,
    mut set: ParamSet<(
        Query<(&mut Transform, &mut FireWatchBell)>,
        Query<(&mut Transform, &mut FireWatchYardPump)>,
    )>,
) {
    let dt = if game.sim.paused { 0.0 } else { time.delta_secs().min(0.1) };
    let is_fighting = |watch_id: u32| -> bool {
        let Some(w) = game.sim.buildings.iter().find(|b| b.id == watch_id) else {
            return false;
        };
        if w.paused || w.owner_culture_id.is_some() {
            return false;
        }
        let r = game
            .sim
            .registry
            .buildings
            .get(&w.def_id)
            .map(|d| d.influence_radius)
            .unwrap_or(11.0);
        let r2 = r * r;
        let (wx, wy) = w.center();
        game.sim.buildings.iter().any(|b| {
            b.burning > 0.0 && {
                let (bx, by) = b.center();
                (bx - wx).powi(2) + (by - wy).powi(2) <= r2
            }
        })
    };

    for (mut tf, mut bell) in &mut set.p0() {
        if is_fighting(bell.building_id) {
            bell.clock += dt;
            tf.rotation = Quat::from_rotation_z((bell.clock * 11.0).sin() * 0.52);
        } else {
            tf.rotation = tf.rotation.slerp(Quat::IDENTITY, (dt * 6.0).min(1.0));
        }
    }
    for (mut tf, mut pump) in &mut set.p1() {
        if is_fighting(pump.building_id) {
            pump.clock += dt;
            tf.rotation = Quat::from_rotation_z((pump.clock * 12.0).sin() * 0.36);
        } else {
            tf.rotation = tf.rotation.slerp(Quat::IDENTITY, (dt * 6.0).min(1.0));
        }
    }
}

fn spawn_well(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette) {
    use std::f32::consts::FRAC_PI_2;
    // A round stone curb with dark water inside
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 0.28, 0.0], [0.56, 0.34, 0.56]);
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [0.0, 0.46, 0.0], [0.60, 0.04, 0.60]);
    cyl_part(p, &bank.cylinder, &pal.brine_aqua, [0.0, 0.45, 0.0], [0.42, 0.02, 0.42]);
    // Two posts, a winch and a little tiled roof
    for side in [-1.0_f32, 1.0] {
        box_part(p, &bank.cube, &pal.dark_oak, [side * 0.27, 0.72, 0.0], [0.05, 0.60, 0.05]);
    }
    p.spawn((
        Mesh3d(bank.cylinder.clone()),
        MeshMaterial3d(pal.timber.clone()),
        Transform::from_xyz(0.0, 0.84, 0.0)
            .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
            .with_scale(Vec3::new(0.07, 0.56, 0.07)),
    ));
    box_part(p, &bank.cube, &pal.dark_oak, [0.31, 0.84, 0.06], [0.02, 0.02, 0.14]);
    gable_part(p, bank, &pal.tile_red, [0.0, 1.06, 0.0], [0.72, 0.26, 0.50], 0.0);
    // The bucket on its rope
    box_part(p, &bank.cube, &pal.burlap, [0.0, 0.70, 0.0], [0.012, 0.26, 0.012]);
    cyl_part(p, &bank.cylinder, &pal.coffee_brown, [0.0, 0.54, 0.0], [0.12, 0.10, 0.12]);
}

fn sphere_part(p: &mut ChildSpawnerCommands, bank: &AssetBank, mat: &Handle<StandardMaterial>, pos: [f32; 3], scale: [f32; 3]) {
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_xyz(pos[0], pos[1], pos[2]).with_scale(Vec3::from_array(scale)),
    ));
}

fn spawn_shade_tree(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette) {
    // A ring of stones, a straight trunk and a rounded crown of three lobes
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 0.07, 0.0], [0.62, 0.10, 0.62]);
    cyl_part(p, &bank.cylinder, &pal.turf, [0.0, 0.10, 0.0], [0.52, 0.06, 0.52]);
    cyl_part(p, &bank.cylinder, &pal.coffee_brown, [0.0, 0.62, 0.0], [0.12, 1.10, 0.12]);
    rot_box_part(p, &bank.cube, &pal.coffee_brown, [0.10, 1.08, 0.02], Quat::from_rotation_z(-0.6), [0.06, 0.36, 0.06]);
    sphere_part(p, bank, &pal.leaf_dark, [0.0, 1.52, 0.0], [0.86, 0.70, 0.86]);
    sphere_part(p, bank, &pal.leaf_dark, [0.20, 1.40, 0.14], [0.56, 0.50, 0.56]);
    sphere_part(p, bank, &pal.turf, [-0.16, 1.74, -0.06], [0.54, 0.46, 0.54]);
    sphere_part(p, bank, &pal.turf, [0.10, 1.86, 0.10], [0.36, 0.30, 0.36]);
}

fn spawn_box_hedge(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette) {
    // A clipped hedge filling the tile with a round topiary ball rising from it
    box_part(p, &bank.cube, &pal.dark_stone, [0.0, 0.05, 0.0], [0.86, 0.06, 0.86]);
    box_part(p, &bank.cube, &pal.leaf_dark, [0.0, 0.26, 0.0], [0.80, 0.40, 0.80]);
    box_part(p, &bank.cube, &pal.turf, [0.0, 0.47, 0.0], [0.72, 0.04, 0.72]);
    cyl_part(p, &bank.cylinder, &pal.coffee_brown, [0.0, 0.52, 0.0], [0.05, 0.10, 0.05]);
    sphere_part(p, bank, &pal.leaf_dark, [0.0, 0.66, 0.0], [0.30, 0.28, 0.30]);
}

fn spawn_flower_bed(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette) {
    // A low timber edge round dark earth, planted in rows of colour
    box_part(p, &bank.cube, &pal.timber, [0.0, 0.10, 0.0], [0.86, 0.14, 0.86]);
    box_part(p, &bank.cube, &pal.coffee_brown, [0.0, 0.16, 0.0], [0.78, 0.04, 0.78]);
    let colours = [&pal.saffron, &pal.wine, &pal.crimson, &pal.salt_white, &pal.cobalt];
    for row in 0..3 {
        for col in 0..3 {
            let x = -0.24 + col as f32 * 0.24;
            let z = -0.24 + row as f32 * 0.24;
            sphere_part(p, bank, &pal.leaf_dark, [x, 0.22, z], [0.16, 0.10, 0.16]);
            let mat = colours[(row * 3 + col * 2) % colours.len()];
            sphere_part(p, bank, mat, [x, 0.30, z], [0.12, 0.10, 0.12]);
        }
    }
}

fn spawn_fountain(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // A paved square, a round carved basin of water and a column with two bowls
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.06, 0.0], [w * 0.96, 0.08, d * 0.96]);
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [0.0, 0.16, 0.0], [1.56, 0.12, 1.56]);
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 0.28, 0.0], [1.46, 0.30, 1.46]);
    // The water sits just above the drum, leaving a ring of stone round it
    cyl_part(p, &bank.cylinder, &pal.brine_aqua, [0.0, 0.435, 0.0], [1.28, 0.02, 1.28]);
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 0.68, 0.0], [0.16, 0.56, 0.16]);
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 0.92, 0.0], [0.62, 0.08, 0.62]);
    cyl_part(p, &bank.cylinder, &pal.brine_aqua, [0.0, 0.96, 0.0], [0.52, 0.03, 0.52]);
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 1.10, 0.0], [0.10, 0.30, 0.10]);
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 1.24, 0.0], [0.30, 0.05, 0.30]);
    sphere_part(p, bank, &pal.copper, [0.0, 1.32, 0.0], [0.10, 0.10, 0.10]);
    // Water spilling from the bowls: rings of drops that turn slowly, so the water seems to fall
    p.spawn((Transform::default(), Visibility::default(), RotorSpin { speed: 0.9 }))
        .with_children(|spray| {
            for k in 0..10 {
                let a = k as f32 * std::f32::consts::TAU / 10.0;
                let (s, c) = a.sin_cos();
                spray.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(pal.glass.clone()),
                    Transform::from_xyz(s * 0.34, 0.76 + (k % 2) as f32 * 0.07, c * 0.34)
                        .with_scale(Vec3::new(0.06, 0.16, 0.06)),
                ));
            }
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::TAU / 6.0 + 0.3;
                let (s, c) = a.sin_cos();
                spray.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(pal.glass.clone()),
                    Transform::from_xyz(s * 0.17, 1.14, c * 0.17).with_scale(Vec3::new(0.04, 0.10, 0.04)),
                ));
            }
        });
    sphere_part(p, bank, &pal.glass, [0.0, 1.44, 0.0], [0.05, 0.14, 0.05]);
    // Benches facing the water
    for (x, z, yaw) in [(0.0_f32, 0.88_f32, 0.0_f32), (0.0, -0.88, 0.0), (0.88, 0.0, std::f32::consts::FRAC_PI_2)] {
        rot_box_part(p, &bank.cube, &pal.timber, [x, 0.22, z], Quat::from_rotation_y(yaw), [0.46, 0.04, 0.12]);
    }
}

fn spawn_statue(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // Steps, a stone plinth with a brass plaque, and the governor in green bronze
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.06, 0.0], [w * 0.96, 0.08, d * 0.96]);
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.16, 0.0], [1.10, 0.14, 1.10]);
    box_part(p, &bank.cube, &pal.dark_stone, [0.0, 0.26, 0.0], [0.86, 0.08, 0.86]);
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.62, 0.0], [0.62, 0.66, 0.62]);
    box_part(p, &bank.cube, &pal.dark_stone, [0.0, 0.98, 0.0], [0.72, 0.08, 0.72]);
    box_part(p, &bank.cube, &pal.gold_brass, [0.0, 0.62, 0.315], [0.30, 0.16, 0.02]);
    let bronze = &pal.verdigris;
    // Legs, a long coat, the torso, a head with a tricorn, one arm raised toward the harbour
    for side in [-1.0_f32, 1.0] {
        box_part(p, &bank.cube, bronze, [side * 0.08, 1.20, 0.0], [0.10, 0.36, 0.12]);
    }
    box_part(p, &bank.cube, bronze, [0.0, 1.36, 0.0], [0.32, 0.36, 0.20]);
    box_part(p, &bank.cube, bronze, [0.0, 1.62, 0.0], [0.28, 0.30, 0.18]);
    sphere_part(p, bank, bronze, [0.0, 1.86, 0.0], [0.15, 0.17, 0.15]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(bronze.clone()),
        Transform::from_xyz(0.0, 1.96, 0.0).with_scale(Vec3::new(0.24, 0.08, 0.24)),
    ));
    rot_box_part(p, &bank.cube, bronze, [0.20, 1.86, 0.06], Quat::from_rotation_z(-0.5) * Quat::from_rotation_x(-0.5), [0.07, 0.34, 0.07]);
    rot_box_part(p, &bank.cube, bronze, [-0.17, 1.52, 0.04], Quat::from_rotation_z(0.15), [0.07, 0.30, 0.07]);
    box_part(p, &bank.cube, &pal.salt_white, [-0.19, 1.36, 0.08], [0.06, 0.16, 0.06]);
    // Clipped box at the plinth's four corners
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        sphere_part(p, bank, &pal.leaf_dark, [sx * 0.66, 0.30, sz * 0.66], [0.24, 0.22, 0.24]);
    }
}

/// The gun deck of a harbour battery: it turns to bear on a pirate ship in reach, or else on
/// the open water nearest the battery.
#[derive(Component)]
pub struct BatteryGuns {
    pub building_id: u32,
    /// The bearing of open water from the battery, found once.
    pub sea_yaw: Option<f32>,
    pub yaw: f32,
}

fn spawn_harbour_battery(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32, building_id: u32) {
    use std::f32::consts::{FRAC_PI_2, TAU};
    // A stone platform and a low round breastwork with gaps for the guns
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.08, 0.0], [w * 0.94, 0.14, d * 0.94]);
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [0.0, 0.20, 0.0], [1.62, 0.10, 1.62]);
    for k in 0..12 {
        if k % 3 == 0 {
            continue;
        }
        let a = k as f32 * TAU / 12.0;
        let (s, c) = a.sin_cos();
        rot_box_part(p, &bank.cube, &pal.stone, [s * 0.76, 0.34, c * 0.76], Quat::from_rotation_y(a), [0.36, 0.22, 0.16]);
    }
    // The gun deck: two cannon on timber carriages, a rammer and a pile of shot
    p.spawn((
        Transform::default(),
        Visibility::default(),
        BatteryGuns {
            building_id,
            sea_yaw: None,
            yaw: 0.0,
        },
    ))
    .with_children(|g| {
        cyl_part(g, &bank.cylinder, &pal.timber, [0.0, 0.27, 0.0], [1.22, 0.04, 1.22]);
        for x in [-0.28_f32, 0.28] {
            box_part(g, &bank.cube, &pal.dark_oak, [x, 0.38, -0.04], [0.22, 0.13, 0.40]);
            for (wx, wz) in [(-0.13_f32, -0.17_f32), (0.13, -0.17), (-0.13, 0.11), (0.13, 0.11)] {
                g.spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(pal.timber.clone()),
                    Transform::from_xyz(x + wx, 0.35, wz)
                        .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                        .with_scale(Vec3::new(0.15, 0.04, 0.15)),
                ));
            }
            // The barrel, thicker at the breech, raised a little toward the sea
            let lay = Quat::from_rotation_x(FRAC_PI_2 - 0.08);
            for (z, len, r) in [(0.16_f32, 0.62_f32, 0.11_f32), (-0.10, 0.24, 0.15)] {
                g.spawn((
                    Mesh3d(bank.cylinder.clone()),
                    MeshMaterial3d(pal.cast_iron.clone()),
                    Transform::from_xyz(x, 0.52 + z * 0.08, z).with_rotation(lay).with_scale(Vec3::new(r, len, r)),
                ));
            }
            // A flared muzzle with a dark bore, and a round knob at the breech
            g.spawn((
                Mesh3d(bank.cylinder.clone()),
                MeshMaterial3d(pal.cast_iron.clone()),
                Transform::from_xyz(x, 0.556, 0.46).with_rotation(lay).with_scale(Vec3::new(0.16, 0.07, 0.16)),
            ));
            g.spawn((
                Mesh3d(bank.cylinder.clone()),
                MeshMaterial3d(pal.coal_black.clone()),
                Transform::from_xyz(x, 0.559, 0.496).with_rotation(lay).with_scale(Vec3::new(0.085, 0.012, 0.085)),
            ));
            sphere_part(g, bank, &pal.cast_iron, [x, 0.50, -0.25], [0.15, 0.15, 0.15]);
            sphere_part(g, bank, &pal.cast_iron, [x, 0.50, -0.34], [0.07, 0.07, 0.07]);
        }
        for (sx, sy, sz) in [(-0.07_f32, 0.33_f32, -0.44_f32), (0.07, 0.33, -0.44), (0.0, 0.33, -0.32), (0.0, 0.41, -0.40)] {
            sphere_part(g, bank, &pal.coal_black, [sx, sy, sz], [0.08, 0.08, 0.08]);
        }
        rot_box_part(g, &bank.cube, &pal.timber, [0.0, 0.31, 0.30], Quat::from_rotation_y(0.4), [0.03, 0.03, 0.50]);
    });
    // The powder store in one corner, the flagstaff in another
    let (mx, mz) = (-w * 0.36, -d * 0.36);
    box_part(p, &bank.cube, &pal.dark_stone, [mx, 0.36, mz], [0.30, 0.42, 0.30]);
    gable_part(p, bank, &pal.slate, [mx, 0.64, mz], [0.36, 0.18, 0.36], 0.0);
    box_part(p, &bank.cube, &pal.dark_oak, [mx, 0.30, mz + 0.155], [0.12, 0.22, 0.02]);
    let (fx, fz) = (w * 0.38, -d * 0.38);
    cyl_part(p, &bank.cylinder, &pal.dark_oak, [fx, 0.95, fz], [0.05, 1.70, 0.05]);
    sphere_part(p, bank, &pal.gold_brass, [fx, 1.82, fz], [0.06, 0.06, 0.06]);
    box_part(p, &bank.cube, &pal.crimson, [fx - 0.20, 1.62, fz], [0.36, 0.22, 0.02]);
    box_part(p, &bank.cube, &pal.salt_white, [fx - 0.20, 1.62, fz], [0.36, 0.05, 0.025]);
}

/// Turns each battery's gun deck to bear on a pirate ship in reach, or else on open water.
pub fn aim_battery_guns(
    game: Res<crate::state::GameSim>,
    time: Res<Time>,
    mut q: Query<(&mut Transform, &GlobalTransform, &mut BatteryGuns)>,
) {
    let dt = time.delta_secs();
    let pirate = game.sim.pirate_ship().map(|u| (u.x, u.y));
    for (mut tf, gt, mut guns) in &mut q {
        let here = gt.translation();
        if guns.sea_yaw.is_none() {
            if let Some(b) = game.sim.buildings.iter().find(|b| b.id == guns.building_id) {
                let (wx, wy) = game.sim.map.find_water_near(b.tile_x, b.tile_y);
                let (cx, cy) = b.center();
                guns.sea_yaw = Some((wx as f32 + 0.5 - cx).atan2(wy as f32 + 0.5 - cy));
            }
        }
        let radius = game
            .sim
            .buildings
            .iter()
            .find(|b| b.id == guns.building_id)
            .and_then(|b| game.sim.registry.buildings.get(&b.def_id))
            .map(|d| d.influence_radius)
            .unwrap_or(10.0);
        let target = match pirate {
            Some((px, pz)) if (px - here.x).powi(2) + (pz - here.z).powi(2) <= (radius + 3.0).powi(2) => {
                Some((px - here.x).atan2(pz - here.z))
            }
            _ => guns.sea_yaw,
        };
        let Some(want) = target else {
            continue;
        };
        let mut diff = (want - guns.yaw) % std::f32::consts::TAU;
        if diff > std::f32::consts::PI {
            diff -= std::f32::consts::TAU;
        } else if diff < -std::f32::consts::PI {
            diff += std::f32::consts::TAU;
        }
        // The crews haul the guns round slowly
        guns.yaw += diff.clamp(-0.9 * dt, 0.9 * dt);
        tf.rotation = Quat::from_rotation_y(guns.yaw);
    }
}

fn spawn_physician(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    use std::f32::consts::FRAC_PI_2;
    // A flagged path and a narrow, tall plaster house set back from the street
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.06, 0.0], [w * 0.92, 0.08, d * 0.92]);
    let (hx, hz) = (-w * 0.12, -d * 0.14);
    let front = hz + d * 0.26;
    box_part(p, &bank.cube, &pal.stone, [hx, 0.18, hz], [w * 0.60, 0.20, d * 0.54]);
    box_part(p, &bank.cube, &pal.plaster, [hx, 0.92, hz], [w * 0.56, 1.32, d * 0.52]);
    for y in [0.70_f32, 1.20] {
        box_part(p, &bank.cube, &pal.stone, [hx, y, hz], [w * 0.58, 0.04, d * 0.54]);
    }
    gable_part(p, bank, &pal.tile_red, [hx, 1.58, hz], [w * 0.62, 0.52, d * 0.58], FRAC_PI_2);
    spawn_chimney(p, bank, &pal.brick, &pal.stone, hx - w * 0.18, 1.50, hz - d * 0.10, 0.62, 0.16);
    // Sash windows on three floors and a green door with a brass plate
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, front + 0.005, 0.48, &[hx - 0.24], 0.18, 0.26);
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, front + 0.005, 0.96, &[hx - 0.24, hx + 0.24], 0.18, 0.28);
    spawn_window_grid(p, bank, &pal.window, &pal.dark_oak, front + 0.005, 1.40, &[hx - 0.24, hx + 0.24], 0.16, 0.20);
    box_part(p, &bank.cube, &pal.stone, [hx + 0.24, 0.66, front + 0.02], [0.30, 0.05, 0.06]);
    box_part(p, &bank.cube, &pal.tram_green, [hx + 0.24, 0.43, front + 0.01], [0.24, 0.42, 0.04]);
    box_part(p, &bank.cube, &pal.gold_brass, [hx + 0.24, 0.44, front + 0.04], [0.03, 0.03, 0.02]);
    box_part(p, &bank.cube, &pal.gold_brass, [hx + 0.42, 0.50, front + 0.02], [0.08, 0.10, 0.02]);
    box_part(p, &bank.cube, &pal.stone, [hx + 0.24, 0.13, front + 0.10], [0.32, 0.06, 0.16]);
    // The sign on an iron bracket: a white board with a brass mortar and its pestle
    let (sx, sz) = (hx + w * 0.30, front - 0.04);
    box_part(p, &bank.cube, &pal.iron, [sx, 1.08, sz], [0.03, 0.03, 0.30]);
    box_part(p, &bank.cube, &pal.salt_white, [sx, 0.92, sz + 0.10], [0.03, 0.24, 0.24]);
    cyl_part(p, &bank.cylinder, &pal.gold_brass, [sx + 0.03, 0.90, sz + 0.10], [0.10, 0.07, 0.10]);
    rot_box_part(p, &bank.cube, &pal.dark_oak, [sx + 0.03, 0.98, sz + 0.13], Quat::from_rotation_x(0.5), [0.025, 0.16, 0.025]);
    // A lantern by the door for callers at night
    box_part(p, &bank.cube, &pal.iron, [hx + 0.02, 0.74, front + 0.06], [0.02, 0.02, 0.10]);
    box_part(p, &bank.cube, &pal.window, [hx + 0.02, 0.66, front + 0.11], [0.07, 0.10, 0.07]);
    // The herb garden: two raised beds of green, lavender and marigold
    for (bx, bz) in [(w * 0.30, -d * 0.16), (w * 0.30, d * 0.20)] {
        box_part(p, &bank.cube, &pal.timber, [bx, 0.14, bz], [0.40, 0.12, 0.50]);
        box_part(p, &bank.cube, &pal.turf, [bx, 0.21, bz], [0.36, 0.03, 0.46]);
        for (k, (ox, oz)) in [(-0.09_f32, -0.15_f32), (0.09, -0.05), (-0.09, 0.06), (0.09, 0.16)].iter().enumerate() {
            let mat = match k % 3 {
                0 => &pal.leaf_dark,
                1 => &pal.wine,
                _ => &pal.saffron,
            };
            p.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(bx + ox, 0.27, bz + oz).with_scale(Vec3::splat(0.10)),
            ));
        }
    }
    // A bench by the door with the physician's bag
    box_part(p, &bank.cube, &pal.timber, [hx - 0.30, 0.20, front + 0.22], [0.40, 0.04, 0.12]);
    box_part(p, &bank.cube, &pal.coffee_brown, [hx - 0.36, 0.27, front + 0.22], [0.14, 0.09, 0.08]);
}

fn spawn_bathhouse(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // A stone terrace, a long hall, a drum and a low verdigris dome
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.08, 0.0], [w * 0.94, 0.12, d * 0.94]);
    let hz = -d * 0.12;
    let front = hz + d * 0.29;
    box_part(p, &bank.cube, &pal.roughcast, [0.0, 0.56, hz], [w * 0.80, 0.84, d * 0.58]);
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.20, hz], [w * 0.82, 0.12, d * 0.60]);
    box_part(p, &bank.cube, &pal.stone, [0.0, 1.00, hz], [w * 0.84, 0.07, d * 0.62]);
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, 1.14, hz], [0.96, 0.24, 0.96]);
    for a in 0..8 {
        let ang = a as f32 * std::f32::consts::TAU / 8.0;
        box_part(p, &bank.cube, &pal.window, [ang.sin() * 0.485, 1.14, hz + ang.cos() * 0.485], [0.08, 0.12, 0.08]);
    }
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.verdigris.clone()),
        Transform::from_xyz(0.0, 1.26, hz).with_scale(Vec3::new(0.98, 0.62, 0.98)),
    ));
    cyl_part(p, &bank.cylinder, &pal.copper, [0.0, 1.88, hz], [0.16, 0.12, 0.16]);
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.gold_brass.clone()),
        Transform::from_xyz(0.0, 1.98, hz).with_scale(Vec3::splat(0.08)),
    ));
    // Tall arched windows along the front
    for x in [-w * 0.32, -w * 0.18, w * 0.18, w * 0.32] {
        box_part(p, &bank.cube, &pal.stone, [x, 0.60, front + 0.005], [0.22, 0.48, 0.04]);
        box_part(p, &bank.cube, &pal.window, [x, 0.58, front + 0.02], [0.15, 0.38, 0.02]);
        cyl_part(p, &bank.cylinder, &pal.window, [x, 0.77, front + 0.02], [0.15, 0.02, 0.15]);
    }
    // The portico: four columns, a pediment and the doors
    for x in [-0.36_f32, -0.12, 0.12, 0.36] {
        cyl_part(p, &bank.cylinder, &pal.salt_white, [x, 0.56, front + 0.26], [0.09, 0.72, 0.09]);
    }
    box_part(p, &bank.cube, &pal.salt_white, [0.0, 0.94, front + 0.17], [0.92, 0.07, 0.34]);
    gable_part(p, bank, &pal.salt_white, [0.0, 0.97, front + 0.17], [0.94, 0.24, 0.36], 0.0);
    box_part(p, &bank.cube, &pal.dark_oak, [0.0, 0.46, front + 0.01], [0.30, 0.52, 0.04]);
    // The boiler house behind, with its tall brick chimney
    box_part(p, &bank.cube, &pal.brick, [w * 0.30, 0.42, -d * 0.36], [0.56, 0.56, 0.34]);
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, w * 0.38, 0.70, -d * 0.38, 0.96, 0.16);
    // The cold plunge pool in front, with a stone rim
    box_part(p, &bank.cube, &pal.stone, [-w * 0.26, 0.17, d * 0.33], [0.84, 0.08, 0.44]);
    box_part(p, &bank.cube, &pal.brine_aqua, [-w * 0.26, 0.21, d * 0.33], [0.72, 0.02, 0.32]);
    box_part(p, &bank.cube, &pal.stone, [w * 0.27, 0.17, d * 0.33], [0.62, 0.08, 0.40]);
    for x in [w * 0.18, w * 0.36] {
        cyl_part(p, &bank.cylinder, &pal.terracotta, [x, 0.30, d * 0.33], [0.16, 0.20, 0.16]);
        p.spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(pal.leaf_dark.clone()),
            Transform::from_xyz(x, 0.46, d * 0.33).with_scale(Vec3::splat(0.18)),
        ));
    }
}

/// The Observatory's turning dome (the showcase turns its slit toward the camera).
#[derive(Component)]
pub struct ObservatoryDome;

fn spawn_observatory(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    // A stone terrace with the round tower at the back and the astronomer's house beside it
    box_part(p, &bank.cube, &pal.stone, [0.0, 0.10, 0.0], [w * 0.92, 0.20, d * 0.92]);
    let (tx, tz) = (w * 0.14, -d * 0.12);
    cyl_part(p, &bank.cylinder, &pal.stone, [tx, 0.80, tz], [1.12, 1.20, 1.12]);
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [tx, 0.24, tz], [1.18, 0.08, 1.18]);
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [tx, 1.40, tz], [1.22, 0.07, 1.22]);
    // Door and narrow lit windows round the drum
    box_part(p, &bank.cube, &pal.dark_oak, [tx, 0.48, tz + 0.555], [0.20, 0.34, 0.03]);
    for (a, y) in [(0.55_f32, 0.98_f32), (-0.55, 0.98), (1.25, 0.70), (-1.25, 0.70), (0.0, 1.14)] {
        box_part(p, &bank.cube, &pal.window, [tx + a.sin() * 0.565, y, tz + a.cos() * 0.565], [0.09, 0.18, 0.03]);
    }
    // The copper dome turns slowly; its shutter slit and the telescope turn with it
    p.spawn((Transform::from_xyz(tx, 1.43, tz), Visibility::default(), RotorSpin { speed: 0.10 }, ObservatoryDome))
        .with_children(|dome| {
            dome.spawn((
                Mesh3d(bank.dome.clone()),
                MeshMaterial3d(pal.verdigris.clone()),
                Transform::from_scale(Vec3::new(1.14, 0.95, 1.14)),
            ));
            // A copper ring where the dome sits on its rail
            dome.spawn((
                Mesh3d(bank.cylinder.clone()),
                MeshMaterial3d(pal.copper.clone()),
                Transform::from_xyz(0.0, 0.01, 0.0).with_scale(Vec3::new(1.19, 0.05, 1.19)),
            ));
            // The open shutter: a dark slit from the dome's crown down its seaward face,
            // with the two shutter leaves standing proud on either side
            dome.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(pal.coal_black.clone()),
                Transform::from_xyz(0.0, 0.40, 0.40)
                    .with_rotation(Quat::from_rotation_x(0.61))
                    .with_scale(Vec3::new(0.21, 0.05, 0.58)),
            ));
            dome.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(pal.coal_black.clone()),
                Transform::from_xyz(0.0, 0.48, 0.08).with_scale(Vec3::new(0.21, 0.04, 0.32)),
            ));
            for side in [-1.0_f32, 1.0] {
                dome.spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(pal.copper.clone()),
                    Transform::from_xyz(side * 0.13, 0.41, 0.40)
                        .with_rotation(Quat::from_rotation_x(0.61))
                        .with_scale(Vec3::new(0.04, 0.07, 0.58)),
                ));
            }
            // The great telescope looks out of the slit
            let tilt = Quat::from_rotation_x(0.87);
            dome.spawn((
                Mesh3d(bank.cylinder.clone()),
                MeshMaterial3d(pal.gold_brass.clone()),
                Transform::from_xyz(0.0, 0.44, 0.40).with_rotation(tilt).with_scale(Vec3::new(0.12, 0.96, 0.12)),
            ));
            dome.spawn((
                Mesh3d(bank.cylinder.clone()),
                MeshMaterial3d(pal.cast_iron.clone()),
                Transform::from_xyz(0.0, 0.75, 0.77).with_rotation(tilt).with_scale(Vec3::new(0.15, 0.08, 0.15)),
            ));
            dome.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(pal.copper.clone()),
                Transform::from_xyz(0.0, 0.50, 0.0).with_scale(Vec3::splat(0.09)),
            ));
        });
    // The astronomer's house: two storeys of plaster under slate, lit windows and a chimney
    let (hx, hz) = (-w * 0.27, d * 0.16);
    box_part(p, &bank.cube, &pal.plaster, [hx, 0.54, hz], [0.66, 0.68, 0.74]);
    gable_part(p, bank, &pal.slate, [hx, 0.88, hz], [0.72, 0.34, 0.80], 0.0);
    box_part(p, &bank.cube, &pal.dark_oak, [hx + 0.335, 0.40, hz + 0.12], [0.02, 0.28, 0.16]);
    spawn_window_grid(p, bank, &pal.window, &pal.dark_stone, hz + 0.375, 0.68, &[hx - 0.16, hx + 0.16], 0.13, 0.16);
    spawn_window_grid(p, bank, &pal.window, &pal.dark_stone, hz + 0.375, 0.38, &[hx - 0.16], 0.13, 0.16);
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, hx - 0.20, 0.90, hz - 0.22, 0.34, 0.10);
    // An armillary sphere on a stone post in the front corner
    let (ax, az) = (w * 0.34, d * 0.32);
    cyl_part(p, &bank.cylinder, &pal.stone, [ax, 0.34, az], [0.12, 0.28, 0.12]);
    p.spawn((Mesh3d(bank.sphere.clone()), MeshMaterial3d(pal.gold_brass.clone()), Transform::from_xyz(ax, 0.60, az).with_scale(Vec3::splat(0.08))));
    for (rx, rz) in [(0.0_f32, 0.0_f32), (1.2, 0.0), (0.0, 1.2)] {
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.gold_brass.clone()),
            Transform::from_xyz(ax, 0.60, az)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, rx, 0.0, rz + 0.4))
                .with_scale(Vec3::new(0.26, 0.012, 0.26)),
        ));
    }
}

fn spawn_great_lighthouse(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    use std::f32::consts::{FRAC_PI_2, TAU};
    // A rock plinth on the shore with a stone apron
    cyl_part(p, &bank.cylinder, &pal.dark_stone, [0.0, 0.10, 0.0], [w * 0.86, 0.20, d * 0.86]);
    cyl_part(p, &bank.cylinder, &pal.stone, [w * 0.08, 0.25, -d * 0.06], [w * 0.52, 0.10, d * 0.52]);
    // The keeper's cottage at the tower's foot, with its own chimney
    let (kx, kz) = (-w * 0.25, d * 0.25);
    box_part(p, &bank.cube, &pal.plaster, [kx, 0.48, kz], [0.58, 0.36, 0.42]);
    gable_part(p, bank, &pal.tile_red, [kx, 0.66, kz], [0.48, 0.28, 0.64], FRAC_PI_2);
    box_part(p, &bank.cube, &pal.dark_oak, [kx + 0.12, 0.42, kz + 0.215], [0.12, 0.22, 0.02]);
    box_part(p, &bank.cube, &pal.window, [kx - 0.14, 0.50, kz + 0.215], [0.11, 0.10, 0.02]);
    spawn_chimney(p, bank, &pal.brick, &pal.dark_stone, kx - 0.20, 0.70, kz - 0.06, 0.30, 0.08);
    // The tower: banded white and red, narrowing as it climbs
    let (tx, tz) = (w * 0.08, -d * 0.06);
    let bands = 7;
    let base_y = 0.30;
    let band_h = 0.44;
    for i in 0..bands {
        let t = i as f32 / (bands - 1) as f32;
        let r = 0.50 - 0.15 * t;
        let mat = if i % 2 == 0 { &pal.plaster } else { &pal.tile_red };
        cyl_part(p, &bank.cylinder, mat, [tx, base_y + band_h * (i as f32 + 0.5), tz], [r * 2.0, band_h + 0.005, r * 2.0]);
    }
    let top = base_y + band_h * bands as f32;
    // A door and small windows climbing the seaward side
    box_part(p, &bank.cube, &pal.dark_oak, [tx, 0.48, tz + 0.49], [0.18, 0.30, 0.03]);
    for (k, a) in [0.25_f32, -0.35, 0.45, -0.20].iter().enumerate() {
        let y = 0.98 + k as f32 * 0.66;
        let r = 0.50 - 0.15 * ((y - base_y) / (band_h * bands as f32)) + 0.005;
        box_part(p, &bank.cube, &pal.window, [tx + a.sin() * r, y, tz + a.cos() * r], [0.09, 0.14, 0.04]);
    }
    // Gallery with an iron railing
    cyl_part(p, &bank.cylinder, &pal.cast_iron, [tx, top + 0.03, tz], [0.86, 0.06, 0.86]);
    for k in 0..12 {
        let a = k as f32 * TAU / 12.0;
        box_part(p, &bank.cube, &pal.cast_iron, [tx + a.cos() * 0.40, top + 0.14, tz + a.sin() * 0.40], [0.025, 0.18, 0.025]);
    }
    // Glass lantern room with the lamp inside, and a lens that turns
    let ly = top + 0.30;
    // The lit lamp fills the lantern room; iron glazing bars stand round it
    cyl_part(p, &bank.cylinder, &pal.bulb_glow, [tx, ly, tz], [0.44, 0.40, 0.44]);
    cyl_part(p, &bank.cylinder, &pal.cast_iron, [tx, ly + 0.205, tz], [0.52, 0.02, 0.52]);
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0;
        box_part(p, &bank.cube, &pal.cast_iron, [tx + a.cos() * 0.235, ly, tz + a.sin() * 0.235], [0.022, 0.40, 0.022]);
    }
    // Two brass lens panels sweep round the lamp
    p.spawn((Transform::from_xyz(tx, ly, tz), Visibility::default(), RotorSpin { speed: 0.8 }))
        .with_children(|lens| {
            for side in [-1.0_f32, 1.0] {
                lens.spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(pal.gold_brass.clone()),
                    Transform::from_xyz(side * 0.255, 0.0, 0.0).with_scale(Vec3::new(0.03, 0.30, 0.17)),
                ));
                // After dark each lens throws a long cone of light out over the sea. The cone's
                // tip sits at the lens and it widens as it goes; it is hidden by day.
                // A faint wide cone with a brighter narrow core inside it: the light adds up
                // where they overlap, so the beam is soft at its edges.
                let len = 7.5;
                for (thick, wide, reach) in [(0.80_f32, 1.30_f32, 1.0_f32), (0.30, 0.50, 0.92)] {
                    let l = len * reach;
                    lens.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(pal.beam.clone()),
                        Transform::from_xyz(side * (0.27 + l * 0.5), -0.06, 0.0)
                            .with_rotation(Quat::from_rotation_z(side * FRAC_PI_2))
                            .with_scale(Vec3::new(thick, l, wide)),
                        Visibility::Hidden,
                        bevy::light::NotShadowCaster,
                        crate::sky::LighthouseBeam,
                    ));
                }
            }
        });
    // The lamp lights the tower top and the water round it at night
    p.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.84, 0.56),
            intensity: 0.0,
            range: 16.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(tx, ly, tz),
        crate::sky::NightLamp { lumens: 260_000.0 },
    ));
    // Copper-green cap with a ventilator ball and a weathervane
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.verdigris.clone()),
        Transform::from_xyz(tx, ly + 0.20, tz).with_scale(Vec3::new(0.60, 0.36, 0.60)),
    ));
    p.spawn((
        Mesh3d(bank.sphere.clone()),
        MeshMaterial3d(pal.verdigris.clone()),
        Transform::from_xyz(tx, ly + 0.42, tz).with_scale(Vec3::splat(0.10)),
    ));
    box_part(p, &bank.cube, &pal.cast_iron, [tx, ly + 0.55, tz], [0.02, 0.20, 0.02]);
    box_part(p, &bank.cube, &pal.gold_brass, [tx + 0.05, ly + 0.60, tz], [0.12, 0.04, 0.01]);
    // Oil store and a coil of rope on the apron
    box_part(p, &bank.cube, &pal.stone, [w * 0.34, 0.38, d * 0.26], [0.26, 0.26, 0.22]);
    cyl_part(p, &bank.cylinder, &pal.burlap, [w * 0.36, 0.32, -d * 0.36], [0.16, 0.06, 0.16]);
}

/// Timber scaffolding round a box of work: poles at the corners and along the sides, and plank
/// walks every half tile of height.
#[allow(clippy::too_many_arguments)]
fn spawn_scaffold(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, cx: f32, cz: f32, hx: f32, hz: f32, y0: f32, y1: f32) {
    let h = (y1 - y0).max(0.2);
    let ox = hx + 0.10;
    let oz = hz + 0.10;
    let nx = ((ox * 2.0) / 0.62).ceil().max(1.0) as i32;
    let nz = ((oz * 2.0) / 0.62).ceil().max(1.0) as i32;
    // Poles
    let mut poles: Vec<(f32, f32)> = Vec::new();
    for i in 0..=nx {
        let x = cx - ox + (ox * 2.0) * i as f32 / nx as f32;
        poles.push((x, cz - oz));
        poles.push((x, cz + oz));
    }
    for k in 1..nz {
        let z = cz - oz + (oz * 2.0) * k as f32 / nz as f32;
        poles.push((cx - ox, z));
        poles.push((cx + ox, z));
    }
    for (x, z) in poles {
        cyl_part(p, &bank.cylinder, &pal.timber, [x, y0 + (h + 0.12) * 0.5, z], [0.035, h + 0.12, 0.035]);
    }
    // Plank walks and ledgers (offset slightly so corner planks never Z-fight)
    let levels = ((h / 0.5).floor() as i32).max(1);
    for l in 1..=levels {
        let y = y0 + h * l as f32 / levels as f32;
        for side in [-1.0_f32, 1.0] {
            box_part(p, &bank.cube, &pal.dark_oak, [cx, y, cz + side * oz], [ox * 2.0 + 0.06, 0.03, 0.16]);
            box_part(p, &bank.cube, &pal.dark_oak, [cx + side * ox, y + 0.018, cz], [0.16, 0.03, oz * 2.0 + 0.06]);
        }
    }
    // A diagonal brace on each long side
    for side in [-1.0_f32, 1.0] {
        let len = ((oz * 2.0).powi(2) + h.powi(2)).sqrt();
        let ang = (h / (oz * 2.0)).atan();
        rot_box_part(
            p,
            &bank.cube,
            &pal.timber,
            [cx + side * (ox + 0.03), y0 + h * 0.5, cz],
            Quat::from_rotation_x(ang * side),
            [0.025, 0.025, len],
        );
    }
}

/// Slewing mast and jib of a monument's treadwheel crane.
#[derive(Component)]
pub struct MasonCraneJib {
    pub clock: f32,
}

/// Rope hanging from the tip of a [`MasonCraneJib`], paying out and hauling in.
#[derive(Component)]
pub struct MasonCraneRope {
    pub tip_y: f32,
    pub min_len: f32,
    pub max_len: f32,
}

/// Slung ashlar stone block raised and lowered by a [`MasonCraneJib`].
#[derive(Component)]
pub struct MasonCraneLoad {
    pub tip_y: f32,
    pub min_len: f32,
    pub max_len: f32,
}

/// Spoked wooden treadwheel at the foot of the crane, turning in time with the hoist.
#[derive(Component)]
pub struct MasonTreadwheel {
    pub clock: f32,
}

/// Masonry or timber framing of the stage currently being raised, growing smoothly from 22% to 100%.
#[derive(Component)]
pub struct MonumentRising {
    pub building_id: u32,
    pub stage: u8,
}

/// Right arm of a stonemason on the site, striking rhythmically with a wooden mallet.
#[derive(Component)]
pub struct MasonHammerArm {
    pub phase: f32,
    pub clock: f32,
}

/// Labourer walking back and forth between the stone yard and the crane with cut blocks.
#[derive(Component)]
pub struct MasonCarrier {
    pub p0: Vec3,
    pub p1: Vec3,
    pub clock: f32,
}

#[derive(Component)]
pub struct MasonCarrierLeg {
    pub side: f32,
}

#[derive(Component)]
pub struct MasonCarriedStone;

/// A treadwheel crane: fixed tripod base and spoked wheel below, slewing mast and jib above,
/// hoisting a slung block of cut stone over the work.
fn spawn_mason_crane(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, x: f32, z: f32, top: f32, reach: f32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    // Fixed timber sole-plates and tripod legs anchored to the plinth
    box_part(p, &bank.cube, &pal.dark_oak, [x, 0.145, z], [0.42, 0.04, 0.08]);
    box_part(p, &bank.cube, &pal.dark_oak, [x, 0.165, z], [0.08, 0.04, 0.42]);
    for side in [-1.0_f32, 1.0] {
        rot_box_part(
            p,
            &bank.cube,
            &pal.dark_oak,
            [x + side * 0.16, 0.12 + top * 0.24, z + 0.10],
            Quat::from_rotation_z(side * 0.32),
            [0.05, top * 0.50, 0.05],
        );
    }
    rot_box_part(
        p,
        &bank.cube,
        &pal.dark_oak,
        [x, 0.12 + top * 0.22, z - 0.15],
        Quat::from_rotation_x(-0.30),
        [0.05, top * 0.46, 0.05],
    );
    cyl_part(p, &bank.cylinder, &pal.cast_iron, [x, 0.12 + top * 0.44, z], [0.15, 0.08, 0.15]);

    // A-frame axle posts and spoked treadwheel at the crane's foot
    let wx = x + 0.05;
    let wy = 0.52;
    let wz = z - 0.28;
    for dz in [-0.13_f32, 0.13] {
        box_part(p, &bank.cube, &pal.dark_oak, [wx, 0.32, wz + dz], [0.055, 0.44, 0.055]);
    }
    p.spawn((
        Transform::from_xyz(wx, wy, wz),
        Visibility::default(),
        MasonTreadwheel { clock: 0.0 },
    ))
    .with_children(|w| {
        // Inner drum + outer cheek rings (distinct diameters so faces never Z-fight)
        w.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.timber.clone()),
            Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                .with_scale(Vec3::new(0.54, 0.17, 0.54)),
        ));
        for cz in [-0.095_f32, 0.095] {
            w.spawn((
                Mesh3d(bank.cylinder.clone()),
                MeshMaterial3d(pal.dark_oak.clone()),
                Transform::from_xyz(0.0, 0.0, cz)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::new(0.72, 0.025, 0.72)),
            ));
        }
        // Six radial spokes and rim tread paddles so rotation is unmistakable
        for k in 0..6 {
            let a = k as f32 * PI / 3.0;
            w.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(pal.dark_oak.clone()),
                Transform::from_rotation(Quat::from_rotation_z(a))
                    .with_scale(Vec3::new(0.042, 0.70, 0.215)),
            ));
            w.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(pal.timber.clone()),
                Transform::from_xyz(-a.sin() * 0.35, a.cos() * 0.35, 0.0)
                    .with_rotation(Quat::from_rotation_z(a))
                    .with_scale(Vec3::new(0.11, 0.032, 0.225)),
            ));
        }
        w.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.cast_iron.clone()),
            Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                .with_scale(Vec3::new(0.13, 0.30, 0.13)),
        ));
    });

    // Slewing mast, jib boom, rope and slung stone block
    let jib_len = reach + 0.30;
    let tip_x = -jib_len * 0.85;
    let tip_y = 0.12 + top + 0.12 + jib_len * 0.42 * 0.28;
    let min_len = 0.26_f32;
    let max_len = (tip_y - (top * 0.42).max(0.48)).max(min_len + 0.35);
    let mid_len = (min_len + max_len) * 0.5;

    p.spawn((
        Transform::from_xyz(x, 0.0, z),
        Visibility::default(),
        MasonCraneJib { clock: 0.0 },
    ))
    .with_children(|j| {
        cyl_part(j, &bank.cylinder, &pal.dark_oak, [0.0, 0.12 + top * 0.5, 0.0], [0.09, top, 0.09]);
        rot_box_part(
            j,
            &bank.cube,
            &pal.dark_oak,
            [-jib_len * 0.42, 0.12 + top + 0.12, 0.0],
            Quat::from_rotation_z(-0.28),
            [jib_len, 0.065, 0.065],
        );
        rot_box_part(
            j,
            &bank.cube,
            &pal.timber,
            [-0.22, 0.12 + top - 0.16, 0.0],
            Quat::from_rotation_z(0.66),
            [0.05, 0.56, 0.05],
        );
        // Pulley sheave at jib tip
        j.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.cast_iron.clone()),
            Transform::from_xyz(tip_x, tip_y, 0.0)
                .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                .with_scale(Vec3::new(0.11, 0.035, 0.11)),
        ));
        // Hoisting rope
        j.spawn((
            Mesh3d(bank.cube.clone()),
            MeshMaterial3d(pal.burlap.clone()),
            Transform::from_xyz(tip_x, tip_y - mid_len * 0.5, 0.0)
                .with_scale(Vec3::new(0.016, mid_len, 0.016)),
            MasonCraneRope { tip_y, min_len, max_len },
        ));
        // Slung ashlar stone block + iron lifting calipers
        j.spawn((
            Transform::from_xyz(tip_x, tip_y - mid_len - 0.10, 0.0),
            Visibility::default(),
            MasonCraneLoad { tip_y, min_len, max_len },
        ))
        .with_children(|load| {
            box_part(load, &bank.cube, &pal.stone, [0.0, 0.0, 0.0], [0.22, 0.17, 0.17]);
            box_part(load, &bank.cube, &pal.cast_iron, [0.0, 0.10, 0.0], [0.24, 0.025, 0.03]);
            for sx in [-0.115_f32, 0.115] {
                box_part(load, &bank.cube, &pal.cast_iron, [sx, 0.03, 0.0], [0.02, 0.13, 0.03]);
            }
        });
    });
}

/// Spawns a medieval stonemason in a leather apron hammering with a wooden mallet and chisel.
fn spawn_site_mason(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    pal: &Palette,
    pos: [f32; 3],
    yaw: f32,
    tunic: &Handle<StandardMaterial>,
    phase: f32,
) {
    p.spawn((
        Transform::from_xyz(pos[0], pos[1], pos[2]).with_rotation(Quat::from_rotation_y(yaw)),
        Visibility::default(),
    ))
    .with_children(|m| {
        for lx in [-0.055_f32, 0.055] {
            box_part(m, &bank.cube, &pal.coal_black, [lx, 0.11, 0.0], [0.068, 0.22, 0.075]);
        }
        box_part(m, &bank.cube, tunic, [0.0, 0.33, 0.0], [0.20, 0.23, 0.135]);
        // Leather mason's apron
        box_part(m, &bank.cube, &pal.coffee_brown, [0.0, 0.28, 0.074], [0.165, 0.24, 0.018]);
        // Head and wool cap
        box_part(m, &bank.cube, &pal.skin, [0.0, 0.51, 0.0], [0.135, 0.135, 0.135]);
        box_part(m, &bank.cube, &pal.dark_oak, [0.0, 0.585, -0.005], [0.155, 0.045, 0.155]);
        // Left arm holding an iron chisel to the stone
        rot_box_part(
            m,
            &bank.cube,
            tunic,
            [-0.125, 0.36, 0.07],
            Quat::from_rotation_x(-0.85),
            [0.055, 0.18, 0.055],
        );
        rot_box_part(
            m,
            &bank.cube,
            &pal.tin,
            [-0.11, 0.29, 0.17],
            Quat::from_rotation_x(-0.55),
            [0.02, 0.12, 0.02],
        );
        // Right shoulder pivot swinging a heavy wooden mason's mallet
        m.spawn((
            Transform::from_xyz(0.125, 0.42, 0.0),
            Visibility::default(),
            MasonHammerArm { phase, clock: 0.0 },
        ))
        .with_children(|arm| {
            rot_box_part(
                arm,
                &bank.cube,
                tunic,
                [0.0, -0.07, 0.06],
                Quat::from_rotation_x(-0.75),
                [0.058, 0.19, 0.058],
            );
            box_part(arm, &bank.cube, &pal.timber, [0.0, -0.14, 0.17], [0.024, 0.024, 0.15]);
            box_part(arm, &bank.cube, &pal.dark_oak, [0.0, -0.14, 0.24], [0.075, 0.105, 0.075]);
        });
    });
}

/// Spawns a labourer who carries cut stone blocks from the west stone pile across to the crane.
fn spawn_site_carrier(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    pal: &Palette,
    p0: Vec3,
    p1: Vec3,
    tunic: &Handle<StandardMaterial>,
    phase: f32,
) {
    p.spawn((
        Transform::from_translation(p0),
        Visibility::default(),
        MasonCarrier { p0, p1, clock: phase },
    ))
    .with_children(|m| {
        for side in [-1.0_f32, 1.0] {
            m.spawn((
                Transform::from_xyz(side * 0.055, 0.22, 0.0),
                Visibility::default(),
                MasonCarrierLeg { side },
            ))
            .with_children(|leg| {
                box_part(leg, &bank.cube, &pal.coal_black, [0.0, -0.11, 0.0], [0.068, 0.22, 0.075]);
            });
        }
        box_part(m, &bank.cube, tunic, [0.0, 0.33, 0.0], [0.20, 0.23, 0.135]);
        box_part(m, &bank.cube, &pal.coffee_brown, [0.0, 0.28, 0.074], [0.165, 0.24, 0.018]);
        box_part(m, &bank.cube, &pal.skin, [0.0, 0.51, 0.0], [0.135, 0.135, 0.135]);
        box_part(m, &bank.cube, &pal.slate, [0.0, 0.585, -0.005], [0.155, 0.045, 0.155]);
        for side in [-1.0_f32, 1.0] {
            rot_box_part(
                m,
                &bank.cube,
                tunic,
                [side * 0.12, 0.35, 0.08],
                Quat::from_rotation_x(-1.10),
                [0.055, 0.18, 0.055],
            );
        }
        m.spawn((
            Mesh3d(bank.cube.clone()),
            MeshMaterial3d(pal.stone.clone()),
            Transform::from_xyz(0.0, 0.34, 0.18).with_scale(Vec3::new(0.17, 0.13, 0.14)),
            MasonCarriedStone,
        ));
    });
}

/// Animates active monument construction: slewing crane, turning spoked treadwheel, hoisting
/// stone block, rising masonry courses, hammering stonemasons and stone-carriers.
#[allow(clippy::type_complexity)]
pub fn animate_cathedral_works(
    time: Res<Time>,
    game: Res<crate::state::GameSim>,
    mut set: ParamSet<(
        Query<(&mut Transform, &mut MasonCraneJib)>,
        Query<(&mut Transform, &MasonCraneRope)>,
        Query<(&mut Transform, &MasonCraneLoad)>,
        Query<(&mut Transform, &mut MasonTreadwheel)>,
        Query<(&mut Transform, &MonumentRising)>,
        Query<(&mut Transform, &mut MasonHammerArm)>,
        Query<(&mut Transform, &mut MasonCarrier, &Children)>,
        Query<(&mut Transform, &MasonCarrierLeg)>,
    )>,
    mut carried_q: Query<&mut Visibility, With<MasonCarriedStone>>,
) {
    let dt = if game.sim.paused { 0.0 } else { time.delta_secs().min(0.1) };
    let omega = 0.82_f32;

    let mut crane_clock = 0.0_f32;
    for (mut tf, mut jib) in &mut set.p0() {
        jib.clock += dt;
        crane_clock = jib.clock;
        let yaw = 0.38 * (jib.clock * omega).sin();
        tf.rotation = Quat::from_rotation_y(yaw);
    }
    let hoist = 0.5 + 0.5 * (crane_clock * omega).cos();
    for (mut tf, rope) in &mut set.p1() {
        let len = rope.min_len + (rope.max_len - rope.min_len) * hoist;
        tf.translation.y = rope.tip_y - len * 0.5;
        tf.scale.y = len;
    }
    for (mut tf, load) in &mut set.p2() {
        let len = load.min_len + (load.max_len - load.min_len) * hoist;
        tf.translation.y = load.tip_y - len - 0.10;
    }
    for (mut tf, mut wheel) in &mut set.p3() {
        wheel.clock += dt;
        let ang = -(wheel.clock * omega).cos() * 3.4;
        tf.rotation = Quat::from_rotation_z(ang);
    }
    for (mut tf, rising) in &mut set.p4() {
        if let Some(b) = game.sim.buildings.iter().find(|b| b.id == rising.building_id) {
            let total = game
                .sim
                .registry
                .buildings
                .get(&b.def_id)
                .and_then(|d| d.stages.get(rising.stage as usize))
                .map(|s| s.seconds.max(1.0))
                .unwrap_or(60.0);
            let done = (1.0 - (b.raising / total).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            let sy = 0.22 + 0.78 * done;
            tf.scale = Vec3::new(1.0, sy, 1.0);
        }
    }
    for (mut tf, mut arm) in &mut set.p5() {
        arm.clock += dt;
        let s = (arm.clock * 6.8 + arm.phase).sin();
        let down = (s * 0.5 + 0.5).powf(2.0);
        tf.rotation = Quat::from_rotation_x(0.45 - down * 1.15);
    }
    let mut carrier_children: Vec<(Entity, bool, f32, bool)> = Vec::new();
    for (mut tf, mut c, children) in &mut set.p6() {
        c.clock += dt * 0.36;
        // Triangle wave 0..2: 0..1 carries a cut stone to the crane, 1..2 walks back for another
        let cyc = c.clock.rem_euclid(2.0);
        let (frac, outbound, moving) = if cyc < 0.90 {
            ((cyc / 0.90).clamp(0.0, 1.0), true, true)
        } else if cyc < 1.0 {
            (1.0, false, false)
        } else if cyc < 1.90 {
            ((1.0 - (cyc - 1.0) / 0.90).clamp(0.0, 1.0), false, true)
        } else {
            (0.0, true, false)
        };
        let pos = c.p0.lerp(c.p1, frac);
        let dir = if outbound { c.p1 - c.p0 } else { c.p0 - c.p1 };
        tf.translation = pos;
        if dir.length_squared() > 1e-5 {
            tf.rotation = Quat::from_rotation_y(dir.x.atan2(dir.z));
        }
        for child in children.iter() {
            carrier_children.push((child, moving, c.clock * 15.0, outbound));
        }
    }
    {
        let mut legs = set.p7();
        for &(child, moving, phase, outbound) in &carrier_children {
            if let Ok((mut tf, leg)) = legs.get_mut(child) {
                let swing = if moving { phase.sin() * 0.58 * leg.side } else { 0.0 };
                tf.rotation = Quat::from_rotation_x(swing);
            }
            if let Ok(mut vis) = carried_q.get_mut(child) {
                let want = if outbound { Visibility::Inherited } else { Visibility::Hidden };
                if *vis != want {
                    *vis = want;
                }
            }
        }
    }
}

/// The Cathedral, drawn as far as the masons have got: `stage` stages finished, and `raising`
/// when they are at work on the next (scaffolding, working masons and a slewing crane over it).
///
/// The west front with its door and rose window faces +z; the crossing tower and spire stand
/// over the crossing; the apse rounds off the east end at -z.
#[allow(clippy::too_many_arguments)]
fn spawn_cathedral(
    p: &mut ChildSpawnerCommands,
    bank: &AssetBank,
    pal: &Palette,
    w: f32,
    d: f32,
    building_id: u32,
    stage: usize,
    raising: bool,
) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let base = 0.124; // stepped cleanly above the 0.120 plinth top so faces never Z-fight
    // Plan
    let nw = w * 0.25; // half the nave's width
    let aisle = 0.30; // each aisle's width
    let z_west = d * 0.43;
    let z_cross0 = -d * 0.16; // the crossing runs from here...
    let z_cross1 = -d * 0.38; // ...to here
    let z_east = -d * 0.47; // the apse's centre
    let nave_len = z_west - z_cross0;
    let nave_cz = (z_west + z_cross0) * 0.5;
    let cross_cz = (z_cross0 + z_cross1) * 0.5;
    let cross_d = z_cross0 - z_cross1;
    let trans_hw = w * 0.47;
    let wall_h = 1.55;
    let aisle_h = 0.92;
    let stone = &pal.stone;
    let dark = &pal.dark_stone;

    // Stage 1, the foundations and the crypt: stepped slightly between nave, crossing and apse
    // so overlapping plan slabs never share coplanar triangles.
    let floor_h = if stage >= 1 { 0.16 } else { 0.05 };
    box_part(p, &bank.cube, dark, [0.0, base + floor_h * 0.5, nave_cz], [(nw + aisle) * 2.0 + 0.12, floor_h, nave_len + 0.10]);
    box_part(p, &bank.cube, dark, [0.0, base + 0.004 + (floor_h + 0.004) * 0.5, cross_cz], [trans_hw * 2.0 + 0.10, floor_h + 0.004, cross_d + 0.10]);
    cyl_part(p, &bank.cylinder, dark, [0.0, base + 0.008 + (floor_h + 0.008) * 0.5, z_east + 0.12], [nw * 2.0 + 0.10, floor_h + 0.008, nw * 2.0 + 0.10]);
    let fl = base + floor_h + 0.016;
    if stage == 0 {
        // Laid out with stakes, taut mason's cord and timber-lined foundation trenches
        let stakes = [
            (-nw - aisle - 0.06, z_west),
            (nw + aisle + 0.06, z_west),
            (-trans_hw, cross_cz),
            (trans_hw, cross_cz),
            (0.0, z_east - 0.36),
        ];
        for (x, z) in stakes {
            cyl_part(p, &bank.cylinder, &pal.timber, [x, base + 0.19, z], [0.04, 0.38, 0.04]);
        }
        // Mason's setting-out cord stretched between the west and crossing stakes
        for side in [-1.0_f32, 1.0] {
            box_part(p, &bank.cube, &pal.burlap, [side * (nw + aisle + 0.06), base + 0.30, nave_cz], [0.012, 0.012, nave_len]);
            // Excavated foundation trench bed sitting proud of the nave slab (never coplanar)
            box_part(p, &bank.cube, &pal.coal_black, [side * (nw + aisle), base + floor_h + 0.010, nave_cz], [0.16, 0.016, nave_len - 0.06]);
            box_part(p, &bank.cube, &pal.timber, [side * (nw + aisle + 0.085), base + floor_h + 0.018, nave_cz], [0.025, 0.036, nave_len - 0.04]);
        }
        if raising {
            // Rising foundation courses, crypt piers and west steps emerging as Stage 1 progresses
            p.spawn((
                Transform::from_xyz(0.0, fl, 0.0).with_scale(Vec3::new(1.0, 0.22, 1.0)),
                Visibility::default(),
                MonumentRising { building_id, stage: 0 },
            ))
            .with_children(|r| {
                let c = 0.32;
                for side in [-1.0_f32, 1.0] {
                    box_part(r, &bank.cube, stone, [side * (nw + aisle), c * 0.5, nave_cz], [0.14, c, nave_len - 0.08]);
                    box_part(r, &bank.cube, stone, [side * nw, c * 0.42, nave_cz], [0.10, c * 0.84, nave_len - 0.12]);
                    box_part(r, &bank.cube, stone, [side * trans_hw, c * 0.5, cross_cz], [0.14, c, cross_d]);
                }
                box_part(r, &bank.cube, stone, [0.0, c * 0.5, z_west], [(nw + aisle) * 2.0, c, 0.16]);
                // Crypt vault piers down the nave
                for i in 0..3 {
                    let z = z_cross0 + 0.35 + (nave_len - 0.70) * i as f32 / 2.0;
                    for side in [-1.0_f32, 1.0] {
                        box_part(r, &bank.cube, dark, [side * nw * 0.48, c * 0.48, z], [0.14, c * 0.96, 0.14]);
                    }
                    box_part(r, &bank.cube, stone, [0.0, c * 0.82, z], [nw * 1.05, 0.07, 0.12]);
                }
            });
        }
    }
    if stage >= 1 {
        // Steps up to the west door, and the stair down into the crypt
        for k in 0..3 {
            let kz = z_west + 0.10 + 0.08 * (2 - k) as f32;
            box_part(p, &bank.cube, stone, [0.0, base + 0.03 + 0.05 * k as f32, kz], [0.86, 0.06 + 0.10 * k as f32, 0.10]);
        }
        box_part(p, &bank.cube, &pal.coal_black, [nw + aisle * 0.5, fl + 0.014, z_cross0 + 0.25], [0.22, 0.024, 0.30]);
    }
    // Low courses of the walls once the foundations are finished and waiting for Stage 2
    if stage == 1 && !raising {
        let c = 0.34;
        for side in [-1.0_f32, 1.0] {
            box_part(p, &bank.cube, stone, [side * (nw + aisle), fl + c * 0.5, nave_cz], [0.14, c, nave_len]);
            box_part(p, &bank.cube, stone, [side * nw, fl + c * 0.4, nave_cz], [0.10, c * 0.8, nave_len]);
            box_part(p, &bank.cube, stone, [side * trans_hw, fl + c * 0.5, cross_cz], [0.14, c, cross_d]);
        }
        box_part(p, &bank.cube, stone, [0.0, fl + c * 0.5, z_west], [(nw + aisle) * 2.0, c, 0.16]);
    }

    // Stage 2, the walls (growing smoothly upward inside scaffolding while the masons are at them)
    let walls_up = stage >= 2;
    let walls_rising = stage == 1 && raising;
    if walls_rising {
        p.spawn((
            Transform::from_xyz(0.0, fl, 0.0).with_scale(Vec3::new(1.0, 0.22, 1.0)),
            Visibility::default(),
            MonumentRising { building_id, stage: 1 },
        ))
        .with_children(|r| {
            for side in [-1.0_f32, 1.0] {
                box_part(r, &bank.cube, stone, [side * nw, wall_h * 0.5, nave_cz], [0.12, wall_h, nave_len]);
                box_part(r, &bank.cube, stone, [side * (nw + aisle), aisle_h * 0.5, nave_cz], [0.12, aisle_h, nave_len]);
                let n = 4;
                for i in 0..n {
                    let z = z_cross0 + 0.22 + (nave_len - 0.40) * i as f32 / (n - 1) as f32;
                    box_part(r, &bank.cube, stone, [side * (nw + aisle + 0.08), aisle_h * 0.46, z], [0.14, aisle_h * 0.92, 0.16]);
                }
                box_part(r, &bank.cube, stone, [side * (trans_hw - 0.06), wall_h * 0.5, cross_cz], [0.12, wall_h, cross_d]);
                for zz in [z_cross0, z_cross1] {
                    box_part(r, &bank.cube, stone, [side * (nw + (trans_hw - nw) * 0.5), (wall_h - 0.012) * 0.5, zz], [trans_hw - nw, wall_h - 0.012, 0.12]);
                }
            }
            cyl_part(r, &bank.cylinder, stone, [0.0, wall_h * 0.42, z_east + 0.06], [nw * 2.0, wall_h * 0.84, nw * 2.0]);
            box_part(r, &bank.cube, stone, [0.0, (wall_h + 0.15) * 0.5, z_west], [(nw + aisle) * 2.0 + 0.08, wall_h + 0.15, 0.18]);
        });
    } else if walls_up {
        let wh = wall_h;
        let ah = aisle_h;
        // The nave's high walls and the aisles' low ones
        for side in [-1.0_f32, 1.0] {
            box_part(p, &bank.cube, stone, [side * nw, fl + wh * 0.5, nave_cz], [0.12, wh, nave_len]);
            box_part(p, &bank.cube, stone, [side * (nw + aisle), fl + ah * 0.5, nave_cz], [0.12, ah, nave_len]);
            // Buttresses along the aisle wall
            let n = 4;
            for i in 0..n {
                let z = z_cross0 + 0.22 + (nave_len - 0.40) * i as f32 / (n - 1) as f32;
                box_part(p, &bank.cube, stone, [side * (nw + aisle + 0.08), fl + ah * 0.46, z], [0.14, ah * 0.92, 0.16]);
                p.spawn((
                    Mesh3d(bank.cone.clone()),
                    MeshMaterial3d(stone.clone()),
                    Transform::from_xyz(side * (nw + aisle + 0.08), fl + ah + 0.05, z).with_scale(Vec3::new(0.13, 0.22, 0.13)),
                ));
            }
        }
        // The transepts and the chancel, with the apse
        for side in [-1.0_f32, 1.0] {
            box_part(p, &bank.cube, stone, [side * (trans_hw - 0.06), fl + wh * 0.5, cross_cz], [0.12, wh, cross_d]);
            for zz in [z_cross0, z_cross1] {
                box_part(p, &bank.cube, stone, [side * (nw + (trans_hw - nw) * 0.5), fl + (wh - 0.012) * 0.5, zz], [trans_hw - nw, wh - 0.012, 0.12]);
            }
        }
        cyl_part(p, &bank.cylinder, stone, [0.0, fl + wh * 0.42, z_east + 0.06], [nw * 2.0, wh * 0.84, nw * 2.0]);
        // The west front
        box_part(p, &bank.cube, stone, [0.0, fl + (wh + 0.15) * 0.5, z_west], [(nw + aisle) * 2.0 + 0.08, wh + 0.15, 0.18]);
        // The great west door under a pointed arch
        box_part(p, &bank.cube, &pal.dark_oak, [0.0, fl + 0.34, z_west + 0.095], [0.36, 0.66, 0.02]);
        p.spawn((
            Mesh3d(bank.cone.clone()),
            MeshMaterial3d(dark.clone()),
            Transform::from_xyz(0.0, fl + 0.74, z_west + 0.093).with_scale(Vec3::new(0.44, 0.26, 0.02)),
        ));
        // Lancet windows: open while the roof is still to come, glazed after
        let win = if stage >= 3 { &pal.window } else { &pal.coal_black };
        for side in [-1.0_f32, 1.0] {
            for i in 0..4 {
                let z = z_cross0 + 0.34 + (nave_len - 0.62) * i as f32 / 3.0;
                // Aisle windows, and clerestory windows high in the nave
                box_part(p, &bank.cube, win, [side * (nw + aisle + 0.065), fl + ah * 0.50, z], [0.02, ah * 0.48, 0.15]);
                box_part(p, &bank.cube, win, [side * (nw + 0.065), fl + aisle_h + (wall_h - aisle_h) * 0.55, z], [0.02, (wall_h - aisle_h) * 0.55, 0.13]);
            }
            // A tall window in each transept end
            box_part(p, &bank.cube, win, [side * (trans_hw + 0.005), fl + wall_h * 0.52, cross_cz], [0.02, wall_h * 0.55, 0.26]);
        }
        // Flying buttresses from the aisle buttresses to the nave wall
        for side in [-1.0_f32, 1.0] {
            for i in 0..4 {
                let z = z_cross0 + 0.22 + (nave_len - 0.40) * i as f32 / 3.0;
                rot_box_part(
                    p,
                    &bank.cube,
                    stone,
                    [side * (nw + aisle * 0.5 + 0.04), fl + aisle_h + 0.22, z],
                    Quat::from_rotation_z(side * 0.78),
                    [0.06, aisle * 1.25, 0.08],
                );
            }
        }
    }

    // Stage 3, the roofs and the rose window (trusses rising on the walls while in hand)
    let roof_y = fl + wall_h;
    if stage >= 3 {
        let slate = &pal.slate;
        gable_part(p, bank, slate, [0.0, roof_y, nave_cz - 0.02], [nw * 2.0 + 0.20, 0.95, nave_len + 0.04], 0.0);
        gable_part(p, bank, slate, [0.0, roof_y, cross_cz], [cross_d + 0.16, 0.93, trans_hw * 2.0 + 0.04], FRAC_PI_2);
        // Lean-to aisle roofs
        for side in [-1.0_f32, 1.0] {
            rot_box_part(
                p,
                &bank.cube,
                slate,
                [side * (nw + aisle * 0.5 + 0.02), fl + aisle_h + 0.10, nave_cz],
                Quat::from_rotation_z(side * -0.42),
                [aisle + 0.14, 0.04, nave_len],
            );
        }
        // The apse's conical roof
        p.spawn((
            Mesh3d(bank.cone.clone()),
            MeshMaterial3d(slate.clone()),
            Transform::from_xyz(0.0, fl + wall_h * 0.84 + 0.30, z_east + 0.06).with_scale(Vec3::new(nw * 2.0 + 0.14, 0.60, nw * 2.0 + 0.14)),
        ));
        // The west gable over the front, with the rose window in it
        gable_part(p, bank, stone, [0.0, roof_y + 0.15, z_west], [(nw + aisle) * 1.30, 0.90, 0.18], 0.0);
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(dark.clone()),
            Transform::from_xyz(0.0, fl + 1.20, z_west + 0.09)
                .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                .with_scale(Vec3::new(0.66, 0.03, 0.66)),
        ));
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.window.clone()),
            Transform::from_xyz(0.0, fl + 1.20, z_west + 0.105)
                .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                .with_scale(Vec3::new(0.54, 0.02, 0.54)),
        ));
        // The rose's tracery: spokes and a hub
        for k in 0..6 {
            let a = k as f32 * PI / 6.0;
            rot_box_part(p, &bank.cube, stone, [0.0, fl + 1.20, z_west + 0.12 + k as f32 * 0.0005], Quat::from_rotation_z(a), [0.025, 0.54, 0.01]);
        }
        cyl_part(p, &bank.cylinder, stone, [0.0, fl + 1.20, z_west + 0.126], [0.10, 0.02, 0.10]);
        // A gilded cross on the west gable
        box_part(p, &bank.cube, &pal.gold_brass, [0.0, roof_y + 1.20, z_west], [0.04, 0.26, 0.04]);
        box_part(p, &bank.cube, &pal.gold_brass, [0.0, roof_y + 1.24, z_west], [0.16, 0.04, 0.04]);
    } else if stage == 2 && raising {
        // Roof trusses and west rose-window gable rising progressively over the nave
        p.spawn((
            Transform::from_xyz(0.0, roof_y, 0.0).with_scale(Vec3::new(1.0, 0.22, 1.0)),
            Visibility::default(),
            MonumentRising { building_id, stage: 2 },
        ))
        .with_children(|r| {
            let n = 6;
            for i in 0..n {
                let z = z_cross0 + 0.10 + (nave_len - 0.20) * i as f32 / (n - 1) as f32;
                for side in [-1.0_f32, 1.0] {
                    rot_box_part(
                        r,
                        &bank.cube,
                        &pal.timber,
                        [side * nw * 0.5, 0.45, z],
                        Quat::from_rotation_z(side * 0.92),
                        [0.05, nw * 1.45, 0.05],
                    );
                }
                box_part(r, &bank.cube, &pal.timber, [0.0, 0.04, z], [nw * 2.0, 0.05, 0.05]);
            }
            box_part(r, &bank.cube, &pal.timber, [0.0, 0.92, nave_cz], [0.05, 0.05, nave_len]);
            gable_part(r, bank, stone, [0.0, 0.15, z_west], [(nw + aisle) * 1.30, 0.85, 0.18], 0.0);
        });
    }

    // Stage 4, the crossing tower and its spire (rising inside scaffolding while in hand)
    let tower_w = nw * 2.0 + 0.10;
    let tower_top = roof_y + 1.35;
    if stage >= 4 {
        let top = tower_top;
        box_part(p, &bank.cube, stone, [0.0, (roof_y + top) * 0.5 + 0.2, cross_cz], [tower_w, top - roof_y + 0.4, tower_w]);
        // Belfry openings on each face
        for (dx, dz, sx, sz) in [
            (0.0, tower_w * 0.5 + 0.005, 0.16, 0.02),
            (0.0, -tower_w * 0.5 - 0.005, 0.16, 0.02),
            (tower_w * 0.5 + 0.005, 0.0, 0.02, 0.16),
            (-tower_w * 0.5 - 0.005, 0.0, 0.02, 0.16),
        ] {
            for off in [-0.13_f32, 0.13] {
                let (ox, oz) = if sx > sz { (off, 0.0) } else { (0.0, off) };
                box_part(p, &bank.cube, &pal.coal_black, [dx + ox, top - 0.34, cross_cz + dz + oz], [sx, 0.40, sz]);
            }
        }
        // A cornice, four pinnacles, and the spire with its gilded cross
        box_part(p, &bank.cube, dark, [0.0, top + 0.20, cross_cz], [tower_w + 0.10, 0.08, tower_w + 0.10]);
        for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            p.spawn((
                Mesh3d(bank.cone.clone()),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(sx * tower_w * 0.45, top + 0.42, cross_cz + sz * tower_w * 0.45).with_scale(Vec3::new(0.14, 0.40, 0.14)),
            ));
        }
        p.spawn((
            Mesh3d(bank.cone.clone()),
            MeshMaterial3d(pal.slate.clone()),
            Transform::from_xyz(0.0, top + 0.24 + 0.95, cross_cz).with_scale(Vec3::new(tower_w * 0.92, 1.90, tower_w * 0.92)),
        ));
        box_part(p, &bank.cube, &pal.gold_brass, [0.0, top + 2.30, cross_cz], [0.05, 0.36, 0.05]);
        box_part(p, &bank.cube, &pal.gold_brass, [0.0, top + 2.36, cross_cz], [0.20, 0.05, 0.05]);
        // A bell seen through the belfry
        p.spawn((
            Mesh3d(bank.cone.clone()),
            MeshMaterial3d(pal.gold_brass.clone()),
            Transform::from_xyz(0.0, top - 0.34, cross_cz).with_scale(Vec3::new(0.24, 0.26, 0.24)),
        ));
    } else if stage == 3 && raising {
        p.spawn((
            Transform::from_xyz(0.0, roof_y - 0.20, 0.0).with_scale(Vec3::new(1.0, 0.24, 1.0)),
            Visibility::default(),
            MonumentRising { building_id, stage: 3 },
        ))
        .with_children(|r| {
            let th = 1.45;
            box_part(r, &bank.cube, stone, [0.0, th * 0.5, cross_cz], [tower_w, th, tower_w]);
            // Timber spire centering rafters rising atop the tower
            for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                rot_box_part(
                    r,
                    &bank.cube,
                    &pal.timber,
                    [sx * tower_w * 0.22, th + 0.55, cross_cz + sz * tower_w * 0.22],
                    Quat::from_euler(EulerRot::XYZ, -sz * 0.30, 0.0, sx * 0.30),
                    [0.045, 1.20, 0.045],
                );
            }
        });
    }

    // The masons' works: scaffolding over what is being raised, the crane, working masons, stone and a lodge
    if raising {
        let scaf_walk_y = match stage {
            0 => {
                // Low perimeter trestles along the foundation trenches
                spawn_scaffold(p, bank, pal, 0.0, nave_cz, nw + aisle + 0.04, nave_len * 0.48, fl, fl + 0.48);
                fl
            }
            1 => {
                let y1 = fl + wall_h * 0.64;
                spawn_scaffold(p, bank, pal, 0.0, nave_cz, nw + aisle, nave_len * 0.5, fl, y1);
                y1 + 0.03
            }
            2 => {
                let y1 = roof_y + 0.40;
                spawn_scaffold(p, bank, pal, 0.0, nave_cz, nw, nave_len * 0.5, fl + aisle_h, y1);
                y1 + 0.03
            }
            _ => {
                let y1 = roof_y + 1.10;
                spawn_scaffold(p, bank, pal, 0.0, cross_cz, tower_w * 0.5, tower_w * 0.5, roof_y, y1);
                y1 + 0.03
            }
        };
        let crane_top = match stage {
            0 | 1 => 1.9,
            2 => 2.6,
            _ => 3.3,
        };
        spawn_mason_crane(p, bank, pal, w * 0.46, -d * 0.02, crane_top, w * 0.36);

        // Banker bench by the stone yard with a stonemason dressing an ashlar block
        box_part(p, &bank.cube, &pal.dark_oak, [-w * 0.25, base + 0.11, d * 0.31], [0.28, 0.22, 0.20]);
        box_part(p, &bank.cube, stone, [-w * 0.25, base + 0.27, d * 0.31], [0.18, 0.11, 0.14]);
        spawn_site_mason(p, bank, pal, [-w * 0.25, base, d * 0.13], 0.0, &pal.cobalt, 0.0);

        // Two stonemasons hammering directly on the active stage (trenches or scaffolding walks)
        match stage {
            0 => {
                spawn_site_mason(p, bank, pal, [-(nw + aisle - 0.16), fl, nave_cz + 0.18], -FRAC_PI_2, &pal.burlap, 1.9);
                spawn_site_mason(p, bank, pal, [nw + 0.16, fl, cross_cz + 0.05], FRAC_PI_2, &pal.saffron, 3.7);
            }
            1 => {
                spawn_site_mason(p, bank, pal, [-(nw + aisle + 0.10), scaf_walk_y, nave_cz + 0.22], FRAC_PI_2, &pal.burlap, 1.9);
                spawn_site_mason(p, bank, pal, [nw + aisle + 0.10, scaf_walk_y, nave_cz - 0.22], -FRAC_PI_2, &pal.saffron, 3.7);
            }
            2 => {
                spawn_site_mason(p, bank, pal, [-(nw + 0.10), scaf_walk_y, nave_cz + 0.18], FRAC_PI_2, &pal.burlap, 1.9);
                spawn_site_mason(p, bank, pal, [nw + 0.10, scaf_walk_y, nave_cz - 0.18], -FRAC_PI_2, &pal.saffron, 3.7);
            }
            _ => {
                spawn_site_mason(p, bank, pal, [-(tower_w * 0.5 + 0.10), scaf_walk_y, cross_cz], FRAC_PI_2, &pal.burlap, 1.9);
                spawn_site_mason(p, bank, pal, [tower_w * 0.5 + 0.10, scaf_walk_y, cross_cz], -FRAC_PI_2, &pal.saffron, 3.7);
            }
        }

        // Labourer hauling cut blocks from the west stone stack across to the crane
        spawn_site_carrier(
            p,
            bank,
            pal,
            Vec3::new(-w * 0.18, base, d * 0.43),
            Vec3::new(w * 0.22, base, d * 0.16),
            &pal.wine,
            0.4,
        );
    }
    if stage < 4 {
        // Cut stone stacked by the west front, and the masons' lodge
        for (i, (x, z)) in [(-w * 0.40, d * 0.40), (-w * 0.40, d * 0.30), (-w * 0.32, d * 0.36)].into_iter().enumerate() {
            box_part(p, &bank.cube, stone, [x, base + 0.08 + 0.02 * i as f32, z], [0.20, 0.16 + 0.04 * i as f32, 0.16]);
        }
        box_part(p, &bank.cube, &pal.timber, [w * 0.40, base + 0.22, d * 0.36], [0.40, 0.44, 0.34]);
        gable_part(p, bank, &pal.thatch, [w * 0.40, base + 0.44, d * 0.36], [0.46, 0.22, 0.40], 0.0);
    }
}

/// A guildhall: a stone arcade below where the merchants meet, a brick hall above with the
/// guild's arms, a stepped gable to the street, banners, and a lantern on the ridge.
fn spawn_guildhall(p: &mut ChildSpawnerCommands, bank: &AssetBank, pal: &Palette, w: f32, d: f32) {
    let base = 0.12;
    let fw = w * 0.86;
    let fd = d * 0.80;
    let front = fd * 0.5;
    // The ground floor: a stone arcade of three arches on the street front
    box_part(p, &bank.cube, &pal.stone, [0.0, base + 0.36, -0.04], [fw, 0.72, fd - 0.08]);
    for x in [-fw * 0.30, 0.0, fw * 0.30] {
        box_part(p, &bank.cube, &pal.coal_black, [x, base + 0.30, front - 0.03], [fw * 0.22, 0.50, 0.04]);
        p.spawn((
            Mesh3d(bank.cylinder.clone()),
            MeshMaterial3d(pal.coal_black.clone()),
            Transform::from_xyz(x, base + 0.55, front - 0.03)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(fw * 0.22, 0.04, fw * 0.22)),
        ));
    }
    // The upper hall in brick, jettied out a little over the arcade
    let y1 = base + 0.72;
    box_part(p, &bank.cube, &pal.dark_stone, [0.0, y1 + 0.03, 0.0], [fw + 0.10, 0.06, fd + 0.06]);
    box_part(p, &bank.cube, &pal.brick, [0.0, y1 + 0.42, 0.0], [fw + 0.06, 0.78, fd]);
    // Tall windows to the street with stone dressings
    for x in [-fw * 0.32, fw * 0.32] {
        box_part(p, &bank.cube, &pal.stone, [x, y1 + 0.44, front + 0.012], [0.26, 0.52, 0.02]);
        box_part(p, &bank.cube, &pal.window, [x, y1 + 0.44, front + 0.026], [0.18, 0.44, 0.02]);
    }
    // The guild's arms over the middle: a gilded shield on a crimson ground
    box_part(p, &bank.cube, &pal.crimson, [0.0, y1 + 0.46, front + 0.014], [0.28, 0.40, 0.02]);
    box_part(p, &bank.cube, &pal.gold_brass, [0.0, y1 + 0.50, front + 0.028], [0.16, 0.18, 0.02]);
    p.spawn((
        Mesh3d(bank.cone.clone()),
        MeshMaterial3d(pal.gold_brass.clone()),
        Transform::from_xyz(0.0, y1 + 0.37, front + 0.028)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI))
            .with_scale(Vec3::new(0.16, 0.10, 0.02)),
    ));
    // Side windows
    for side in [-1.0_f32, 1.0] {
        for z in [-fd * 0.25, fd * 0.12] {
            box_part(p, &bank.cube, &pal.window, [side * (fw * 0.5 + 0.035), y1 + 0.44, z], [0.02, 0.36, 0.16]);
        }
    }
    // A steep roof, and the stepped gable to the street
    let y2 = y1 + 0.81;
    gable_part(p, bank, &pal.slate, [0.0, y2, -0.06], [fw + 0.16, 1.05, fd - 0.04], 0.0);
    let steps = 5;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let sw = (fw + 0.10) * (1.0 - t * 0.92);
        box_part(p, &bank.cube, &pal.brick, [0.0, y2 + 0.105 + 0.21 * i as f32, front - 0.05], [sw, 0.21, 0.14]);
        box_part(p, &bank.cube, &pal.stone, [0.0, y2 + 0.215 + 0.21 * i as f32, front - 0.05], [sw + 0.04, 0.03, 0.16]);
    }
    box_part(p, &bank.cube, &pal.window, [0.0, y2 + 0.36, front + 0.025], [0.14, 0.20, 0.02]);
    // A lantern on the ridge with a green copper cap and a gilded vane
    let lz = -fd * 0.18;
    cyl_part(p, &bank.cylinder, &pal.stone, [0.0, y2 + 1.10, lz], [0.30, 0.32, 0.30]);
    cyl_part(p, &bank.cylinder, &pal.coal_black, [0.0, y2 + 1.12, lz], [0.31, 0.12, 0.20]);
    p.spawn((
        Mesh3d(bank.dome.clone()),
        MeshMaterial3d(pal.verdigris.clone()),
        Transform::from_xyz(0.0, y2 + 1.26, lz).with_scale(Vec3::new(0.34, 0.30, 0.34)),
    ));
    cyl_part(p, &bank.cylinder, &pal.gold_brass, [0.0, y2 + 1.62, lz], [0.03, 0.30, 0.03]);
    box_part(p, &bank.cube, &pal.gold_brass, [0.06, y2 + 1.70, lz], [0.14, 0.06, 0.01]);
    // Guild banners hung from the hall's front
    for (x, col) in [(-fw * 0.5 - 0.02, &pal.cobalt), (fw * 0.5 + 0.02, &pal.saffron)] {
        box_part(p, &bank.cube, &pal.iron, [x, y1 + 0.80, front + 0.06], [0.04, 0.04, 0.16]);
        box_part(p, &bank.cube, col, [x, y1 + 0.50, front + 0.12], [0.03, 0.58, 0.18]);
        box_part(p, &bank.cube, &pal.crimson, [x, y1 + 0.52, front + 0.12], [0.035, 0.12, 0.10]);
    }
    // A merchant's bench and a weighing beam under the arcade
    box_part(p, &bank.cube, &pal.dark_oak, [fw * 0.30, base + 0.12, front + 0.18], [0.40, 0.08, 0.14]);
    cyl_part(p, &bank.cylinder, &pal.iron, [-fw * 0.30, base + 0.40, front + 0.14], [0.03, 0.56, 0.03]);
    box_part(p, &bank.cube, &pal.iron, [-fw * 0.30, base + 0.66, front + 0.14], [0.34, 0.03, 0.03]);
}
