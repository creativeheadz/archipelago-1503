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
        _ => None,
    }
}

/// Height above ground surface where floating warning signs clear the building's roof peak.
pub fn building_warning_height(b: &BuildingEntity, def: &BuildingDef) -> f32 {
    if b.def_id == "pioneer_house" {
        return match b.house.as_ref().map(|h| h.tier_id.as_str()) {
            Some("innovators") => 2.85,
            Some("notables") => 2.95,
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
        "clockmaker" => 2.55,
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
                hip_part(p, bank, &pal.slate, [0.0, 1.61, 0.0], [w * 0.84, 0.50, d * 0.76], std::f32::consts::FRAC_PI_2);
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
                hip_part(p, bank, &pal.slate, [0.0, 1.52, -0.04], [w * 0.84, 0.54, d * 0.70], std::f32::consts::FRAC_PI_2);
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
    gable_part(p, bank, &pal.roof, [-w * 0.26, 0.59, -d * 0.24], [0.64, 0.30, 0.52], std::f32::consts::FRAC_PI_2);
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
    gable_part(p, bank, &pal.slate, [x0, 1.16, -0.02], [w * 0.62, 0.46, d * 0.70], std::f32::consts::FRAC_PI_2);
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
    gable_part(p, bank, &pal.slate, [0.0, 0.92, back_z], [w * 0.90, 0.40, d * 0.28], std::f32::consts::FRAC_PI_2);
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
