use crate::sound::{SoundEffect, SoundSystem};
use crate::state::{AssetBank, GameSim, ProjectileFx, ToolMode, UiState};
use crate::textures::ProceduralTextures;
use crate::world_render::tile_surface_y;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use sim_core::{
    ActorKind, ActorTask, BuildingDef, BuildingEntity, ConnectivityWarning, HairStyle, HatStyle,
    NpcAccessory, NpcAppearance, PlacementResult, TerrainKind, UnitFaction, UnitOrder,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum MatKind {
    Fachwerk,
    Timber,
    Shingle,
    Stone,
    Plain,
}

#[derive(Component)]
pub struct CharacterRig {
    pub body_root: Entity,
    pub head: Entity,
    pub left_arm: Entity,
    pub right_arm: Entity,
    pub left_leg: Entity,
    pub right_leg: Entity,
    pub prev_pos: Vec2,
    pub yaw: f32,
    pub phase: f32,
    pub is_working: bool,
}

#[derive(Component)]
pub struct VehicleRig {
    pub prev_pos: Vec2,
    pub yaw: f32,
    pub is_ship: bool,
    pub seed: f32,
}

#[derive(Component)]
pub struct SmokePuff {
    pub vel: Vec3,
    pub age: f32,
    pub lifetime: f32,
    pub start_scale: f32,
    pub end_scale: f32,
    pub seed: f32,
    pub is_dark: bool,
}

#[derive(Component)]
pub struct WarningSignBadge {
    pub base_pos: Vec3,
    pub phase: f32,
}

#[derive(Resource, Default)]
pub struct EntityVisualMap {
    pub buildings: HashMap<u32, (Entity, String)>,
    pub warning_badges: HashMap<u32, (Entity, ConnectivityWarning, String)>,
    pub actors: HashMap<u32, (Entity, bool)>,
    pub units: HashMap<u32, Entity>,
    pub ruins_landmark: Option<(Entity, (u16, u16))>,
    pub ghost: Option<Entity>,
    pub smoke_timer: f32,
    pub mountain_smoke_timer: f32,
    smoke_light_mats: Vec<Handle<StandardMaterial>>,
    smoke_dark_mats: Vec<Handle<StandardMaterial>>,
    warning_road_mat: Option<Handle<StandardMaterial>>,
    warning_territory_mat: Option<Handle<StandardMaterial>>,
    mat_cache: HashMap<(MatKind, [u8; 3]), Handle<StandardMaterial>>,
}

impl EntityVisualMap {
    fn ensure_warning_mats(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        tex: &ProceduralTextures,
    ) {
        if self.warning_road_mat.is_none() {
            self.warning_road_mat = Some(materials.add(StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(tex.warning_sign_road.clone()),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                fog_enabled: false,
                ..default()
            }));
        }
        if self.warning_territory_mat.is_none() {
            self.warning_territory_mat = Some(materials.add(StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(tex.warning_sign_territory.clone()),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                fog_enabled: false,
                ..default()
            }));
        }
    }

    fn ensure_smoke_mats(&mut self, materials: &mut Assets<StandardMaterial>) {
        if !self.smoke_light_mats.is_empty() {
            return;
        }
        for alpha in [0.42_f32, 0.28, 0.16, 0.06] {
            self.smoke_light_mats.push(materials.add(StandardMaterial {
                base_color: Color::srgba(0.90, 0.91, 0.94, alpha),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 1.0,
                ..default()
            }));
        }
        for alpha in [0.54_f32, 0.38, 0.22, 0.08] {
            self.smoke_dark_mats.push(materials.add(StandardMaterial {
                base_color: Color::srgba(0.32, 0.30, 0.33, alpha),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 1.0,
                ..default()
            }));
        }
    }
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

fn fallback_appearance(color: [f32; 3], is_combat: bool, has_shield: bool) -> NpcAppearance {
    NpcAppearance {
        skin_tone: [0.92, 0.78, 0.64],
        hair_color: [0.24, 0.16, 0.12],
        hair_style: HairStyle::ShortCrop,
        tunic_tint: color,
        hat_style: if is_combat {
            HatStyle::KettleHelm
        } else {
            HatStyle::WoolCap
        },
        accessory: if has_shield || is_combat {
            NpcAccessory::SwordAndShield
        } else {
            NpcAccessory::None
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_articulated_person(
    commands: &mut Commands,
    bank: &AssetBank,
    vis_map: &mut EntityVisualMap,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    pos: Vec3,
    appearance: &NpcAppearance,
    scale: f32,
    carried_color: Option<[f32; 3]>,
) -> Entity {
    let tunic_mat = if let Some(ref skin_tex) = tex.villager_skin {
        materials.add(StandardMaterial {
            base_color: Color::srgb(
                0.78 + appearance.tunic_tint[0] * 0.22,
                0.78 + appearance.tunic_tint[1] * 0.22,
                0.78 + appearance.tunic_tint[2] * 0.22,
            ),
            base_color_texture: Some(skin_tex.clone()),
            perceptual_roughness: 0.82,
            ..default()
        })
    } else {
        get_or_make_pbr_mat(
            &mut vis_map.mat_cache,
            materials,
            tex,
            MatKind::Plain,
            appearance.tunic_tint,
        )
    };
    let collar_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        [0.90, 0.86, 0.78],
    );
    let pants_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        [0.24, 0.21, 0.18],
    );
    let boot_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        [0.14, 0.10, 0.07],
    );
    let leather_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        [0.36, 0.22, 0.12],
    );
    let skin_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        appearance.skin_tone,
    );
    let hair_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        appearance.hair_color,
    );
    let eye_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        [0.08, 0.07, 0.08],
    );
    let wood_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        [0.48, 0.30, 0.15],
    );
    let steel_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        [0.74, 0.78, 0.84],
    );
    let brass_mat = get_or_make_pbr_mat(
        &mut vis_map.mat_cache,
        materials,
        tex,
        MatKind::Plain,
        [0.86, 0.68, 0.26],
    );

    let root = commands
        .spawn((
            Transform::from_translation(pos).with_scale(Vec3::splat(scale)),
            Visibility::default(),
        ))
        .id();

    let body_root = commands
        .spawn((Transform::IDENTITY, Visibility::default()))
        .id();

    // Styled Torso: Tunic + Collar + Cinched Belt & Brass Buckle + Optional Apron/Cloak/Satchel
    let torso = commands
        .spawn((
            Mesh3d(bank.cube.clone()),
            MeshMaterial3d(tunic_mat.clone()),
            Transform::from_xyz(0.0, 0.34, 0.0).with_scale(Vec3::new(0.21, 0.24, 0.14)),
        ))
        .with_children(|t| {
            // Light linen collar / shoulder yoke
            t.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(collar_mat.clone()),
                Transform::from_xyz(0.0, 0.44, 0.02).with_scale(Vec3::new(0.76, 0.16, 0.82)),
            ));
            // Leather belt & brass buckle
            t.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(leather_mat.clone()),
                Transform::from_xyz(0.0, -0.34, 0.0).with_scale(Vec3::new(1.06, 0.16, 1.08)),
            ));
            t.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(brass_mat.clone()),
                Transform::from_xyz(0.0, -0.34, 0.56).with_scale(Vec3::new(0.22, 0.20, 0.12)),
            ));
            match appearance.accessory {
                NpcAccessory::Apron => {
                    t.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(collar_mat.clone()),
                        Transform::from_xyz(0.0, -0.22, 0.54).with_scale(Vec3::new(0.70, 0.72, 0.10)),
                    ));
                }
                NpcAccessory::Cloak => {
                    let cloak_col = [
                        (appearance.tunic_tint[0] * 0.72).max(0.10),
                        (appearance.tunic_tint[1] * 0.72).max(0.10),
                        (appearance.tunic_tint[2] * 0.72).max(0.10),
                    ];
                    let cloak_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Plain,
                        cloak_col,
                    );
                    t.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(cloak_mat),
                        Transform::from_xyz(0.0, -0.10, -0.58)
                            .with_rotation(Quat::from_rotation_x(0.12))
                            .with_scale(Vec3::new(0.96, 1.18, 0.14)),
                    ));
                }
                NpcAccessory::Satchel => {
                    t.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(leather_mat.clone()),
                        Transform::from_xyz(-0.56, -0.38, 0.10).with_scale(Vec3::new(0.26, 0.42, 0.54)),
                    ));
                }
                _ => {}
            }
        })
        .id();

    // Styled Head: Skin + Eyes + Hair Style + Profession Hat/Helm
    let head = commands
        .spawn((
            Mesh3d(bank.sphere.clone()),
            MeshMaterial3d(skin_mat.clone()),
            Transform::from_xyz(0.0, 0.55, 0.0).with_scale(Vec3::splat(0.155)),
        ))
        .with_children(|h| {
            // Subtle expressive eyes on +Z front face
            for ex in [-0.18_f32, 0.18] {
                h.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(eye_mat.clone()),
                    Transform::from_xyz(ex, 0.06, 0.46).with_scale(Vec3::splat(0.12)),
                ));
            }
            // Hair cap + style details
            h.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(hair_mat.clone()),
                Transform::from_xyz(0.0, 0.14, -0.06).with_scale(Vec3::new(1.04, 0.88, 1.02)),
            ));
            match appearance.hair_style {
                HairStyle::ShortCrop => {}
                HairStyle::ShoulderLocks => {
                    h.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(hair_mat.clone()),
                        Transform::from_xyz(0.0, -0.18, -0.32).with_scale(Vec3::new(0.95, 0.72, 0.42)),
                    ));
                }
                HairStyle::TopBun => {
                    h.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(hair_mat.clone()),
                        Transform::from_xyz(0.0, 0.42, -0.36).with_scale(Vec3::splat(0.42)),
                    ));
                }
                HairStyle::Bearded => {
                    h.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(hair_mat.clone()),
                        Transform::from_xyz(0.0, -0.30, 0.30).with_scale(Vec3::new(0.56, 0.44, 0.36)),
                    ));
                }
                HairStyle::Braided => {
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(hair_mat.clone()),
                        Transform::from_xyz(0.0, -0.26, -0.46)
                            .with_rotation(Quat::from_rotation_x(-0.22))
                            .with_scale(Vec3::new(0.28, 0.65, 0.28)),
                    ));
                }
            }

            // Profession Hat / Helm
            match appearance.hat_style {
                HatStyle::None => {}
                HatStyle::StrawBrim => {
                    let straw_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Plain,
                        [0.86, 0.74, 0.42],
                    );
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(straw_mat.clone()),
                        Transform::from_xyz(0.0, 0.36, 0.0).with_scale(Vec3::new(1.72, 0.14, 1.72)),
                    ));
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(straw_mat),
                        Transform::from_xyz(0.0, 0.54, 0.0).with_scale(Vec3::new(1.04, 0.34, 1.04)),
                    ));
                }
                HatStyle::WoolCap => {
                    let cap_col = [
                        (appearance.tunic_tint[0] * 0.85 + 0.10).min(0.95),
                        (appearance.tunic_tint[1] * 0.78 + 0.06).min(0.95),
                        (appearance.tunic_tint[2] * 0.78 + 0.06).min(0.95),
                    ];
                    let cap_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Plain,
                        cap_col,
                    );
                    h.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(cap_mat),
                        Transform::from_xyz(0.06, 0.42, -0.02)
                            .with_rotation(Quat::from_rotation_z(-0.18))
                            .with_scale(Vec3::new(1.18, 0.48, 1.16)),
                    ));
                }
                HatStyle::WoodsmanHood => {
                    let hood_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Plain,
                        [0.24, 0.38, 0.20],
                    );
                    h.spawn((
                        Mesh3d(bank.cone.clone()),
                        MeshMaterial3d(hood_mat),
                        Transform::from_xyz(0.0, 0.52, -0.10)
                            .with_rotation(Quat::from_rotation_x(-0.22))
                            .with_scale(Vec3::new(1.24, 0.68, 1.30)),
                    ));
                }
                HatStyle::WorkCap => {
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(leather_mat.clone()),
                        Transform::from_xyz(0.0, 0.40, 0.0).with_scale(Vec3::new(1.16, 0.32, 1.18)),
                    ));
                    h.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(brass_mat.clone()),
                        Transform::from_xyz(0.0, 0.44, 0.56).with_scale(Vec3::new(0.26, 0.20, 0.14)),
                    ));
                }
                HatStyle::FeatheredCap => {
                    let feather_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Plain,
                        [0.90, 0.24, 0.20],
                    );
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(leather_mat.clone()),
                        Transform::from_xyz(0.0, 0.38, 0.0).with_scale(Vec3::new(1.56, 0.14, 1.56)),
                    ));
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(leather_mat.clone()),
                        Transform::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(1.02, 0.30, 1.02)),
                    ));
                    h.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(feather_mat),
                        Transform::from_xyz(0.45, 0.72, -0.12)
                            .with_rotation(Quat::from_euler(EulerRot::XYZ, -0.35, 0.0, -0.45))
                            .with_scale(Vec3::new(0.14, 0.68, 0.10)),
                    ));
                }
                HatStyle::KettleHelm => {
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(steel_mat.clone()),
                        Transform::from_xyz(0.0, 0.34, 0.0).with_scale(Vec3::new(1.56, 0.12, 1.56)),
                    ));
                    h.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(steel_mat.clone()),
                        Transform::from_xyz(0.0, 0.40, 0.0).with_scale(Vec3::new(1.10, 0.78, 1.10)),
                    ));
                }
                HatStyle::CorsairBandana => {
                    let band_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Plain,
                        [0.68, 0.16, 0.18],
                    );
                    h.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(band_mat.clone()),
                        Transform::from_xyz(0.0, 0.32, -0.04).with_scale(Vec3::new(1.10, 0.68, 1.10)),
                    ));
                    h.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(band_mat),
                        Transform::from_xyz(0.20, 0.24, -0.58)
                            .with_rotation(Quat::from_rotation_y(0.35))
                            .with_scale(Vec3::new(0.18, 0.14, 0.45)),
                    ));
                }
            }
        })
        .id();

    // Left & Right Leg joints at hip (y = 0.22) with leather boots
    let left_leg = commands
        .spawn((Transform::from_xyz(-0.055, 0.22, 0.0), Visibility::default()))
        .with_children(|j| {
            j.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(pants_mat.clone()),
                Transform::from_xyz(0.0, -0.075, 0.0).with_scale(Vec3::new(0.076, 0.15, 0.086)),
            ));
            j.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(boot_mat.clone()),
                Transform::from_xyz(0.0, -0.18, 0.015).with_scale(Vec3::new(0.084, 0.08, 0.115)),
            ));
        })
        .id();

    let right_leg = commands
        .spawn((Transform::from_xyz(0.055, 0.22, 0.0), Visibility::default()))
        .with_children(|j| {
            j.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(pants_mat),
                Transform::from_xyz(0.0, -0.075, 0.0).with_scale(Vec3::new(0.076, 0.15, 0.086)),
            ));
            j.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(boot_mat),
                Transform::from_xyz(0.0, -0.18, 0.015).with_scale(Vec3::new(0.084, 0.08, 0.115)),
            ));
        })
        .id();

    // Left & Right Arm joints at shoulder (y = 0.43) with hands + profession tools/weapons
    let left_arm = commands
        .spawn((Transform::from_xyz(-0.14, 0.43, 0.0), Visibility::default()))
        .with_children(|j| {
            j.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(tunic_mat.clone()),
                Transform::from_xyz(0.0, -0.09, 0.0).with_scale(Vec3::new(0.068, 0.18, 0.072)),
            ));
            j.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.0, -0.20, 0.0).with_scale(Vec3::splat(0.058)),
            ));
            match appearance.accessory {
                NpcAccessory::SwordAndShield => {
                    j.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(wood_mat.clone()),
                        Transform::from_xyz(-0.045, -0.14, 0.05)
                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.20, 0.04, 0.20)),
                    ));
                    j.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(brass_mat.clone()),
                        Transform::from_xyz(-0.068, -0.14, 0.05).with_scale(Vec3::splat(0.06)),
                    ));
                }
                NpcAccessory::Cutlass => {
                    j.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(leather_mat.clone()),
                        Transform::from_xyz(-0.04, -0.14, 0.04)
                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.15, 0.035, 0.15)),
                    ));
                }
                NpcAccessory::Bow => {
                    j.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(wood_mat.clone()),
                        Transform::from_xyz(-0.02, -0.14, 0.08)
                            .with_rotation(Quat::from_rotation_x(0.2))
                            .with_scale(Vec3::new(0.03, 0.34, 0.03)),
                    ));
                }
                _ => {}
            }
        })
        .id();

    let crate_mat = carried_color.map(|c| {
        get_or_make_pbr_mat(&mut vis_map.mat_cache, materials, tex, MatKind::Plain, c)
    });

    let right_arm = commands
        .spawn((Transform::from_xyz(0.14, 0.43, 0.0), Visibility::default()))
        .with_children(|j| {
            j.spawn((
                Mesh3d(bank.cube.clone()),
                MeshMaterial3d(tunic_mat),
                Transform::from_xyz(0.0, -0.09, 0.0).with_scale(Vec3::new(0.068, 0.18, 0.072)),
            ));
            j.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(skin_mat),
                Transform::from_xyz(0.0, -0.20, 0.0).with_scale(Vec3::splat(0.058)),
            ));
            match appearance.accessory {
                NpcAccessory::SwordAndShield | NpcAccessory::Cutlass => {
                    j.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(steel_mat.clone()),
                        Transform::from_xyz(0.0, -0.19, 0.13)
                            .with_rotation(Quat::from_rotation_x(0.32))
                            .with_scale(Vec3::new(0.028, 0.036, 0.28)),
                    ));
                }
                NpcAccessory::Axe | NpcAccessory::Pickaxe => {
                    j.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(wood_mat.clone()),
                        Transform::from_xyz(0.0, -0.19, 0.10)
                            .with_rotation(Quat::from_rotation_x(1.1))
                            .with_scale(Vec3::new(0.024, 0.28, 0.024)),
                    ));
                    j.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(steel_mat.clone()),
                        Transform::from_xyz(0.0, -0.14, 0.22)
                            .with_scale(if appearance.accessory == NpcAccessory::Pickaxe {
                                Vec3::new(0.16, 0.04, 0.05)
                            } else {
                                Vec3::new(0.04, 0.10, 0.09)
                            }),
                    ));
                }
                NpcAccessory::Hammer => {
                    j.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(wood_mat.clone()),
                        Transform::from_xyz(0.0, -0.19, 0.08)
                            .with_rotation(Quat::from_rotation_x(1.1))
                            .with_scale(Vec3::new(0.026, 0.22, 0.026)),
                    ));
                    j.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(steel_mat.clone()),
                        Transform::from_xyz(0.0, -0.15, 0.17).with_scale(Vec3::new(0.09, 0.07, 0.07)),
                    ));
                }
                NpcAccessory::FishingRod => {
                    j.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(wood_mat),
                        Transform::from_xyz(0.0, -0.10, 0.20)
                            .with_rotation(Quat::from_rotation_x(1.05))
                            .with_scale(Vec3::new(0.018, 0.46, 0.018)),
                    ));
                }
                _ => {}
            }
            if let Some(cm) = crate_mat {
                j.spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(cm),
                    Transform::from_xyz(-0.14, -0.14, 0.15).with_scale(Vec3::splat(0.16)),
                ));
            }
        })
        .id();

    commands.entity(body_root).add_children(&[
        torso, head, left_leg, right_leg, left_arm, right_arm,
    ]);
    commands.entity(root).add_child(body_root);
    commands.entity(root).insert(CharacterRig {
        body_root,
        head,
        left_arm,
        right_arm,
        left_leg,
        right_leg,
        prev_pos: Vec2::new(pos.x, pos.z),
        yaw: 0.0,
        phase: (pos.x * 3.1 + pos.z * 5.7).fract() * std::f32::consts::TAU,
        is_working: false,
    });
    root
}

/// Height above ground surface where a floating warning decorator clears a building's roof peak.
pub fn building_warning_height(b: &BuildingEntity, def: &BuildingDef) -> f32 {
    if b.def_id == "pioneer_house" {
        return match b.house.as_ref().map(|h| h.tier_id.as_str()) {
            Some("merchants") => 3.20,
            Some("citizens") | Some("settlers") => 3.10,
            _ => 2.55,
        };
    }
    match def.archetype.as_str() {
        "academy" => 3.60,
        "farm" => 3.25,
        "chapel" => 3.05,
        "tavern" => 2.85,
        "forge" | "barracks" | "warehouse" | "marketplace" => 2.55,
        "stall" => 1.75,
        _ => 2.40,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_entities_and_fx(
    mut commands: Commands,
    game: Res<GameSim>,
    ui: Res<UiState>,
    bank: Res<AssetBank>,
    tex: Res<ProceduralTextures>,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut vis_map: ResMut<EntityVisualMap>,
    cam_q: Query<&GlobalTransform, With<Camera3d>>,
    mut transforms: Query<&mut Transform, (Without<SmokePuff>, Without<WarningSignBadge>)>,
    mut char_rigs: Query<(Entity, &mut CharacterRig)>,
    mut veh_rigs: Query<(Entity, &mut VehicleRig)>,
    mut smoke_q: Query<
        (Entity, &mut Transform, &mut MeshMaterial3d<StandardMaterial>, &mut SmokePuff),
        Without<WarningSignBadge>,
    >,
    mut warning_q: Query<(&mut Transform, &WarningSignBadge), Without<SmokePuff>>,
    mut gizmos: Gizmos,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();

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

            let tier_model = if b.def_id == "pioneer_house" {
                match b.house.as_ref().map(|h| h.tier_id.as_str()) {
                    Some("settlers") => Some("kaykit/buildings/red/building_home_B_red.gltf#Scene0".to_string()),
                    Some("citizens") => Some("kaykit/buildings/blue/building_home_B_blue.gltf#Scene0".to_string()),
                    Some("merchants") => Some("kaykit/buildings/blue/building_castle_blue.gltf#Scene0".to_string()),
                    _ => def.model.clone(),
                }
            } else {
                def.model.clone()
            };

            if let Some(model_path) = tier_model {
                let off = def.model_offset;
                let rot = Quat::from_rotation_y(def.model_yaw_deg.to_radians());
                let scale_val = if b.def_id == "pioneer_house"
                    && b.house.as_ref().map_or(false, |h| h.tier_id == "merchants")
                {
                    0.95
                } else {
                    def.model_scale.max(0.01)
                };
                let scale = Vec3::splat(scale_val);
                let ent = commands
                    .spawn((Transform::from_xyz(cx, cy, cz), Visibility::default()))
                    .with_children(|p| {
                        p.spawn((
                            Transform::from_xyz(off[0], off[1], off[2])
                                .with_rotation(rot)
                                .with_scale(scale),
                            WorldAssetRoot(asset_server.load(model_path)),
                        ));
                    })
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
                    p.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(stone_mat.clone()),
                        Transform::from_xyz(0.0, 0.08, 0.0)
                            .with_scale(Vec3::new(w, 0.16, d)),
                    ));

                    match def.archetype.as_str() {
                        "warehouse" | "harbor" => {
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
                            if def.archetype == "workshop" {
                                // Neat stone workshop chimney aligned with our smoke emitter
                                p.spawn((
                                    Mesh3d(bank.cylinder.clone()),
                                    MeshMaterial3d(stone_mat.clone()),
                                    Transform::from_xyz(w * 0.24, 0.92, -d * 0.18)
                                        .with_scale(Vec3::new(0.22, 1.15, 0.22)),
                                ));
                            }
                        }
                    }
                })
                .id();

            vis_map.buildings.insert(b.id, (ent, tier_tag));
        }
    }

    // 1a. Floating Warning Sign Decorators above houses without Dirt Road to Marketplace
    //     or industries failing due to lack of connectivity!
    vis_map.ensure_warning_mats(&mut materials, &tex);
    let active_warn_ids: HashSet<u32> = game
        .sim
        .buildings
        .iter()
        .filter(|b| b.connectivity_warning.is_some())
        .map(|b| b.id)
        .collect();
    let stale_warns: Vec<u32> = vis_map
        .warning_badges
        .keys()
        .filter(|id| !active_warn_ids.contains(id))
        .copied()
        .collect();
    for id in stale_warns {
        if let Some((ent, _, _)) = vis_map.warning_badges.remove(&id) {
            commands.entity(ent).despawn();
        }
    }

    let cam_info = cam_q.single().ok().map(|gt| (gt.translation(), gt.rotation()));
    for b in &game.sim.buildings {
        let Some(warn) = b.connectivity_warning else {
            continue;
        };
        let Some(def) = game.sim.registry.buildings.get(&b.def_id) else {
            continue;
        };
        let tier_tag = b
            .house
            .as_ref()
            .map(|h| h.tier_id.clone())
            .unwrap_or_else(|| b.def_id.clone());
        let needs_spawn = match vis_map.warning_badges.get(&b.id) {
            None => true,
            Some((_, old_warn, old_tag)) => *old_warn != warn || old_tag != &tier_tag,
        };
        if needs_spawn {
            if let Some((old_ent, _, _)) = vis_map.warning_badges.remove(&b.id) {
                commands.entity(old_ent).despawn();
            }
            let (cx, cz) = b.center();
            let t = game.sim.map.get(b.tile_x, b.tile_y);
            let ground_y = tile_surface_y(t.terrain, t.elevation);
            let base_y = ground_y + building_warning_height(b, def);
            let base_pos = Vec3::new(cx, base_y, cz);
            let mat = if warn.is_territory_issue() {
                vis_map.warning_territory_mat.as_ref().unwrap().clone()
            } else {
                vis_map.warning_road_mat.as_ref().unwrap().clone()
            };
            let phase = (b.id as f32 * 1.618_034) % std::f32::consts::TAU;
            let init_rot = cam_info.map(|(_, r)| r).unwrap_or(Quat::IDENTITY);
            let init_scale = cam_info
                .map(|(cp, _)| (cp.distance(base_pos) * 0.042).clamp(0.72, 1.95))
                .unwrap_or(0.92);
            let ent = commands
                .spawn((
                    Mesh3d(bank.quad.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_translation(base_pos)
                        .with_rotation(init_rot)
                        .with_scale(Vec3::splat(init_scale)),
                    NotShadowCaster,
                    WarningSignBadge { base_pos, phase },
                ))
                .id();
            vis_map.warning_badges.insert(b.id, (ent, warn, tier_tag));
        }
    }

    // Smooth vertical float + subtle pulse + camera billboarding (keeps floating gently even while paused!)
    for (mut tf, badge) in &mut warning_q {
        let bob = (elapsed * 2.8 + badge.phase).sin() * 0.16;
        let pulse = 1.0 + (elapsed * 3.4 + badge.phase).sin() * 0.055;
        tf.translation = badge.base_pos + Vec3::Y * bob;
        if let Some((cam_pos, cam_rot)) = cam_info {
            tf.rotation = cam_rot;
            let dist = cam_pos.distance(tf.translation);
            let size = (dist * 0.042).clamp(0.72, 1.95) * pulse;
            tf.scale = Vec3::splat(size);
        } else {
            tf.scale = Vec3::splat(0.92 * pulse);
        }
    }

    // 1b. Soft billowing smoke aligned accurately to each building's real chimney flue
    vis_map.ensure_smoke_mats(&mut materials);
    vis_map.smoke_timer += dt;
    vis_map.mountain_smoke_timer += dt;
    let active_smoke_count = smoke_q.iter().count();

    if vis_map.smoke_timer >= 0.36 && !game.sim.paused && active_smoke_count < 160 {
        vis_map.smoke_timer = 0.0;
        let light_mat = vis_map.smoke_light_mats[0].clone();
        let dark_mat = vis_map.smoke_dark_mats[0].clone();

        for b in &game.sim.buildings {
            if b.paused {
                continue;
            }
            let Some(def) = game.sim.registry.buildings.get(&b.def_id) else {
                continue;
            };
            let is_industry = matches!(def.archetype.as_str(), "forge" | "kiln" | "workshop");
            let is_hearth = matches!(def.archetype.as_str(), "house" | "tavern" | "academy");
            if !is_industry && !is_hearth {
                continue;
            }

            let active_craft = b.work_progress > 0.01;
            // Idle workshops only emit an occasional faint wisp; active forges/kilns billow thickly
            if is_industry && !active_craft && ((elapsed * 10.0) as u32 + b.id) % 3 != 0 {
                continue;
            }

            let (cx, cz) = b.center();
            let t = game.sim.map.get(b.tile_x, b.tile_y);
            let ground_y = tile_surface_y(t.terrain, t.elevation);

            // Resolve exact local-space chimney offset (from TOML override, measured GLTF flue, or procedural cylinder)
            let local_off: Option<Vec3> = if let Some(ov) = def.smoke_offset {
                Some(Vec3::new(ov[0], ov[1], ov[2]))
            } else {
                let tier_model = if b.def_id == "pioneer_house" {
                    match b.house.as_ref().map(|h| h.tier_id.as_str()) {
                        Some("settlers") => Some("building_home_B_red"),
                        Some("citizens") => Some("building_home_B_blue"),
                        Some("merchants") => Some("building_castle_blue"),
                        _ => def.model.as_deref(),
                    }
                } else {
                    def.model.as_deref()
                };

                if let Some(m) = tier_model {
                    let s = def.model_scale.max(0.01);
                    let base = if m.contains("building_home_A") {
                        Some(Vec3::new(0.00, 0.95, -0.35) * s)
                    } else if m.contains("building_home_B") {
                        Some(Vec3::new(0.14, 1.30, -0.42) * s)
                    } else if m.contains("building_blacksmith") {
                        Some(Vec3::new(0.22, 1.00, -0.14) * s)
                    } else if m.contains("building_tavern") {
                        Some(Vec3::new(-0.14, 1.41, -0.29) * s)
                    } else if m.contains("building_castle") {
                        // Stone castles/keeps have turrets, not cottage chimneys
                        None
                    } else {
                        Some(Vec3::new(0.0, 1.35, -0.15) * s)
                    };
                    base.map(|v| {
                        let mo = def.model_offset;
                        v + Vec3::new(mo[0], mo[1], mo[2])
                    })
                } else {
                    let bw = b.width as f32 * 0.88;
                    let bd = b.height as f32 * 0.88;
                    if matches!(def.archetype.as_str(), "forge" | "kiln") {
                        Some(Vec3::new(bw * 0.28, 1.80, -bd * 0.16))
                    } else if def.archetype == "workshop" {
                        Some(Vec3::new(bw * 0.24, 1.52, -bd * 0.18))
                    } else {
                        Some(Vec3::new(bw * 0.18, 1.45, -bd * 0.14))
                    }
                }
            };

            let Some(local_v) = local_off else {
                continue;
            };
            let rotated = Quat::from_rotation_y(def.model_yaw_deg.to_radians()) * local_v;
            let is_dark = is_industry && active_craft;
            let seed = b.id as f32 * 1.7 + elapsed;
            let jitter_x = (seed * 3.1).sin() * 0.035;
            let jitter_z = (seed * 2.7).cos() * 0.035;

            commands.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(if is_dark {
                    dark_mat.clone()
                } else {
                    light_mat.clone()
                }),
                Transform::from_xyz(
                    cx + rotated.x + jitter_x,
                    ground_y + rotated.y,
                    cz + rotated.z + jitter_z,
                )
                .with_scale(Vec3::splat(if is_dark { 0.18 } else { 0.13 })),
                NotShadowCaster,
                SmokePuff {
                    vel: Vec3::new(
                        game.sim.wind_angle_rad.cos() * (0.20 + game.sim.wind_strength * 0.36),
                        if is_dark { 0.82 } else { 0.58 },
                        game.sim.wind_angle_rad.sin() * (0.20 + game.sim.wind_strength * 0.36),
                    ),
                    age: 0.0,
                    lifetime: if is_dark { 2.4 } else { 2.0 },
                    start_scale: if is_dark { 0.18 } else { 0.13 },
                    end_scale: if is_dark { 0.68 } else { 0.44 },
                    seed,
                    is_dark,
                },
            ));
        }
    }

    // Alpine summit mist & Island 3 volcanic smoke plume
    if vis_map.mountain_smoke_timer >= 0.55 && !game.sim.paused && active_smoke_count < 160 {
        vis_map.mountain_smoke_timer = 0.0;
        let light_mat = vis_map.smoke_light_mats[0].clone();
        let dark_mat = vis_map.smoke_dark_mats[0].clone();

        // Find tallest explored mountain on Island 3 for volcanic smoke
        let island3_volcano = game
            .sim
            .map
            .tiles
            .iter()
            .filter(|t| t.explored && t.island_id == 3 && t.terrain == TerrainKind::Mountain)
            .max_by(|a, b| a.elevation.total_cmp(&b.elevation))
            .map(|t| (t.x, t.y));

        // Tall explored summits emit drifting alpine mist; Island 3's main peak emits volcanic plume
        for tile in &game.sim.map.tiles {
            if !tile.explored || tile.terrain != TerrainKind::Mountain {
                continue;
            }
            let is_summit = (tile.x * 3 + tile.y * 5) % 3 == 0 || tile.elevation > 0.72;
            if !is_summit {
                continue;
            }
            let is_volcano = island3_volcano == Some((tile.x, tile.y));
            if !is_volcano && ((tile.x as u32 * 13 + tile.y as u32 * 7 + (elapsed * 2.0) as u32) % 4 != 0) {
                continue;
            }

            let hash = (tile.x as usize * 37) ^ (tile.y as usize * 73);
            let peak_h = 1.85 + tile.elevation * 1.15 + ((hash % 4) as f32) * 0.18;
            let base_y = tile_surface_y(tile.terrain, tile.elevation) - 0.38;
            let tip_y = base_y + peak_h * 0.96;
            let seed = (tile.x as f32) * 2.1 + (tile.y as f32) * 3.7 + elapsed;

            if is_volcano {
                commands.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(dark_mat.clone()),
                    Transform::from_xyz(
                        tile.x as f32 + 0.5 + (seed * 1.7).sin() * 0.15,
                        tip_y,
                        tile.y as f32 + 0.5 + (seed * 2.3).cos() * 0.15,
                    )
                    .with_scale(Vec3::splat(0.42)),
                    NotShadowCaster,
                    SmokePuff {
                        vel: Vec3::new(0.40, 1.05, -0.18),
                        age: 0.0,
                        lifetime: 3.4,
                        start_scale: 0.42,
                        end_scale: 1.55,
                        seed,
                        is_dark: true,
                    },
                ));
            } else {
                commands.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(light_mat.clone()),
                    Transform::from_xyz(
                        tile.x as f32 + 0.5 + (seed * 1.3).sin() * 0.45,
                        tip_y - 0.25,
                        tile.y as f32 + 0.5 + (seed * 1.9).cos() * 0.45,
                    )
                    .with_scale(Vec3::new(0.65, 0.28, 0.55)),
                    NotShadowCaster,
                    SmokePuff {
                        vel: Vec3::new(0.45, 0.18, -0.12),
                        age: 0.0,
                        lifetime: 3.2,
                        start_scale: 0.55,
                        end_scale: 1.35,
                        seed,
                        is_dark: false,
                    },
                ));
            }
        }

        // Subtle campfire smoke at explored Corsair Raider camp
        let (rcx, rcy) = game.sim.map.raider_camp_tile;
        let rt = game.sim.map.get(rcx, rcy);
        if rt.explored {
            let ry = tile_surface_y(rt.terrain, rt.elevation) + 0.35;
            commands.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(light_mat),
                Transform::from_xyz(rcx as f32 + 0.8, ry, rcy as f32 + 0.3)
                    .with_scale(Vec3::splat(0.18)),
                NotShadowCaster,
                SmokePuff {
                    vel: Vec3::new(0.20, 0.65, -0.08),
                    age: 0.0,
                    lifetime: 2.2,
                    start_scale: 0.18,
                    end_scale: 0.58,
                    seed: elapsed,
                    is_dark: false,
                },
            ));
        }
    }

    for (ent, mut tf, mut mat_h, mut puff) in &mut smoke_q {
        puff.age += dt;
        if puff.age >= puff.lifetime {
            commands.entity(ent).despawn();
        } else {
            let t = (puff.age / puff.lifetime).clamp(0.0, 1.0);
            let swirl_x = (t * 4.5 + puff.seed).sin() * 0.14;
            let swirl_z = (t * 3.8 + puff.seed).cos() * 0.10;
            tf.translation += (puff.vel + Vec3::new(swirl_x, 0.0, swirl_z)) * dt;
            let k = puff.start_scale + (puff.end_scale - puff.start_scale) * t.sqrt();
            if !puff.is_dark && puff.start_scale > 0.45 {
                // Wide wispy alpine mist around snowy summits
                tf.scale = Vec3::new(k * 1.45, k * 0.48, k * 1.15);
            } else {
                tf.scale = Vec3::splat(k);
            }
            let stage = ((t * 4.0).floor() as usize).min(3);
            let target_mat = if puff.is_dark {
                &vis_map.smoke_dark_mats[stage]
            } else {
                &vis_map.smoke_light_mats[stage]
            };
            if mat_h.0 != *target_mat {
                mat_h.0 = target_mat.clone();
            }
        }
    }

    // 2. Sync Wuselfaktor Actors (Articulated Harvesters/Shoppers + Turning Carts!)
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
            let carried_rgb = a
                .carrying_resource
                .as_ref()
                .and_then(|r| game.sim.registry.resources.get(r))
                .map(|r| r.color);

            let tx = a.x.clamp(0.0, (game.sim.map.width - 1) as f32) as u16;
            let ty = a.y.clamp(0.0, (game.sim.map.height - 1) as f32) as u16;
            let tile = game.sim.map.get(tx, ty);
            let y = tile_surface_y(tile.terrain, tile.elevation) + 0.04;

            let prof_model = game
                .sim
                .registry
                .professions
                .get(&a.profession_id)
                .and_then(|p| {
                    p.model
                        .as_ref()
                        .map(|m| (m.clone(), p.model_scale, p.model_yaw_deg))
                });

            let ent = if let Some((model_path, mscale, myaw)) = prof_model {
                commands
                    .spawn((
                        Transform::from_xyz(a.x, y, a.y),
                        Visibility::default(),
                        VehicleRig {
                            prev_pos: Vec2::new(a.x, a.y),
                            yaw: 0.0,
                            is_ship: false,
                            seed: a.id as f32,
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Transform::from_rotation(Quat::from_rotation_y(myaw.to_radians()))
                                .with_scale(Vec3::splat(mscale.max(0.01))),
                            WorldAssetRoot(asset_server.load(model_path)),
                        ));
                    })
                    .id()
            } else {
                match a.kind {
                    ActorKind::MarketCart => {
                    let body_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        &mut materials,
                        &tex,
                        MatKind::Timber,
                        a.color,
                    );
                    let wheel_m = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        &mut materials,
                        &tex,
                        MatKind::Plain,
                        [0.24, 0.18, 0.12],
                    );
                    let crate_mat = carried_rgb.map(|c| {
                        get_or_make_pbr_mat(
                            &mut vis_map.mat_cache,
                            &mut materials,
                            &tex,
                            MatKind::Plain,
                            c,
                        )
                    });
                    commands
                        .spawn((
                            Transform::from_xyz(a.x, y, a.y),
                            Visibility::default(),
                            VehicleRig {
                                prev_pos: Vec2::new(a.x, a.y),
                                yaw: 0.0,
                                is_ship: false,
                                seed: a.id as f32,
                            },
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(body_mat),
                                Transform::from_xyz(0.0, 0.16, -0.04)
                                    .with_scale(Vec3::new(0.28, 0.16, 0.44)),
                            ));
                            for wx in [-0.15_f32, 0.15] {
                                p.spawn((
                                    Mesh3d(bank.cylinder.clone()),
                                    MeshMaterial3d(wheel_m.clone()),
                                    Transform::from_xyz(wx, 0.08, -0.04)
                                        .with_rotation(Quat::from_rotation_z(
                                            std::f32::consts::FRAC_PI_2,
                                        ))
                                        .with_scale(Vec3::new(0.16, 0.05, 0.16)),
                                ));
                            }
                            if let Some(cm) = crate_mat {
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(cm),
                                    Transform::from_xyz(0.0, 0.32, -0.04)
                                        .with_scale(Vec3::new(0.20, 0.18, 0.24)),
                                ));
                            }
                        })
                        .id()
                }
                ActorKind::Harvester | ActorKind::Shopper => {
                    let app = a
                        .profile
                        .as_ref()
                        .map(|p| p.appearance.clone())
                        .unwrap_or_else(|| fallback_appearance(a.color, false, false));
                    spawn_articulated_person(
                        &mut commands,
                        &bank,
                        &mut vis_map,
                        &mut materials,
                        &tex,
                        Vec3::new(a.x, y, a.y),
                        &app,
                        0.96,
                        carried_rgb,
                    )
                }
                }
            };
            vis_map.actors.insert(a.id, (ent, carrying));
        }

        if let Some((ent, _)) = vis_map.actors.get(&a.id) {
            let tx = a.x.clamp(0.0, (game.sim.map.width - 1) as f32) as u16;
            let ty = a.y.clamp(0.0, (game.sim.map.height - 1) as f32) as u16;
            let tile = game.sim.map.get(tx, ty);
            let y = tile_surface_y(tile.terrain, tile.elevation) + 0.04;
            if let Ok(mut tf) = transforms.get_mut(*ent) {
                tf.translation = Vec3::new(a.x, y, a.y);
            }
            if let Ok((_, mut rig)) = char_rigs.get_mut(*ent) {
                rig.is_working = matches!(a.task, ActorTask::HarvesterWorking { .. });
            }
            if ui.selected_actor_id == Some(a.id) {
                let iso = Isometry3d::new(
                    Vec3::new(a.x, y + 0.06, a.y),
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                );
                gizmos.circle(iso, 0.36, Color::srgb(0.98, 0.84, 0.28));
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
            let y = if u.is_ship {
                0.02
            } else {
                tile_surface_y(tile.terrain, tile.elevation) + 0.04
            };
            let prof_model = game
                .sim
                .registry
                .professions
                .get(&u.profession_id)
                .and_then(|p| {
                    p.model
                        .as_ref()
                        .map(|m| (m.clone(), p.model_scale, p.model_yaw_deg))
                });

            let ent = if let Some((model_path, mscale, myaw)) = prof_model {
                commands
                    .spawn((
                        Transform::from_xyz(u.x, y, u.y),
                        Visibility::default(),
                        VehicleRig {
                            prev_pos: Vec2::new(u.x, u.y),
                            yaw: 0.0,
                            is_ship: u.is_ship,
                            seed: u.id as f32,
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Transform::from_rotation(Quat::from_rotation_y(myaw.to_radians()))
                                .with_scale(Vec3::splat(mscale.max(0.01))),
                            WorldAssetRoot(asset_server.load(model_path)),
                        ));
                    })
                    .id()
            } else if u.is_ship {
                let hull_mat = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::Timber,
                    u.color,
                );
                let sail_mat = if let Some(ref emblem) = tex.sail_emblem {
                    materials.add(StandardMaterial {
                        base_color: Color::WHITE,
                        base_color_texture: Some(emblem.clone()),
                        perceptual_roughness: 0.85,
                        ..default()
                    })
                } else {
                    get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        &mut materials,
                        &tex,
                        MatKind::Plain,
                        [0.96, 0.94, 0.86],
                    )
                };
                commands
                    .spawn((
                        Transform::from_xyz(u.x, y, u.y),
                        Visibility::default(),
                        VehicleRig {
                            prev_pos: Vec2::new(u.x, u.y),
                            yaw: 0.0,
                            is_ship: true,
                            seed: u.id as f32,
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(hull_mat.clone()),
                            Transform::from_xyz(0.0, 0.14, 0.0)
                                .with_scale(Vec3::new(0.56, 0.24, 1.08)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(hull_mat),
                            Transform::from_xyz(0.0, 0.65, 0.0)
                                .with_scale(Vec3::new(0.08, 1.05, 0.08)),
                        ));
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(sail_mat),
                            Transform::from_xyz(0.0, 0.70, 0.05)
                                .with_scale(Vec3::new(0.70, 0.58, 0.06)),
                        ));
                    })
                    .id()
            } else {
                let is_combat = u.attack_damage >= 8 || u.faction == UnitFaction::Raider;
                let has_shield = u.profession_id == "militiaman" || u.faction == UnitFaction::Raider;
                let scale = if u.profession_id == "scout" { 1.12 } else { 1.02 };
                let app = u
                    .profile
                    .as_ref()
                    .map(|p| p.appearance.clone())
                    .unwrap_or_else(|| fallback_appearance(u.color, is_combat, has_shield));
                spawn_articulated_person(
                    &mut commands,
                    &bank,
                    &mut vis_map,
                    &mut materials,
                    &tex,
                    Vec3::new(u.x, y, u.y),
                    &app,
                    scale,
                    None,
                )
            };
            vis_map.units.insert(u.id, ent);
        }

        if let Some(ent) = vis_map.units.get(&u.id) {
            let y = if u.is_ship {
                0.02 + (elapsed * 2.0 + u.id as f32).sin() * 0.03
            } else {
                tile_surface_y(tile.terrain, tile.elevation) + 0.04
            };
            if let Ok(mut tf) = transforms.get_mut(*ent) {
                tf.translation = Vec3::new(u.x, y, u.y);
            }
            if let Ok((_, mut rig)) = char_rigs.get_mut(*ent) {
                rig.is_working = matches!(
                    u.order,
                    UnitOrder::GatherTile {
                        returning: false,
                        timer,
                        ..
                    } if timer > 0.05
                ) || matches!(u.order, UnitOrder::AttackTarget { .. });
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

    // 3b. Animate all articulated people (walking vs working vs standing idle!)
    for (ent, mut rig) in &mut char_rigs {
        let cur_pos = transforms
            .get(ent)
            .map(|t| Vec2::new(t.translation.x, t.translation.z))
            .unwrap_or(rig.prev_pos);
        let delta = cur_pos - rig.prev_pos;
        let dist = delta.length();
        let speed = if dt > 0.0001 { dist / dt } else { 0.0 };
        rig.prev_pos = cur_pos;

        let walking = speed > 0.08;
        if walking {
            let target_yaw = delta.x.atan2(delta.y);
            rig.yaw = lerp_angle(rig.yaw, target_yaw, (dt * 10.0).min(1.0));
            rig.phase += dt * (speed * 4.2).clamp(4.0, 14.0);
        } else if rig.is_working {
            rig.phase += dt * 7.5;
        } else {
            rig.phase += dt * 1.8;
        }

        let (leg_ang, l_arm_ang, r_arm_ang, bob) = if walking {
            let s = rig.phase.sin();
            (s * 0.68, -s * 0.58, s * 0.58, (rig.phase * 2.0).sin().abs() * 0.035)
        } else if rig.is_working {
            // Chopping / hammering swing!
            let swing = (rig.phase.sin() * 0.5 + 0.5) * -1.15;
            (0.08, -0.25, swing, (rig.phase.sin().abs()) * 0.02)
        } else {
            // Standing idle: relaxed legs & subtle breathing sway
            (0.0, rig.phase.sin() * 0.04, -rig.phase.sin() * 0.04, 0.0)
        };

        if let Ok(mut b_tf) = transforms.get_mut(rig.body_root) {
            b_tf.rotation = Quat::from_rotation_y(rig.yaw);
            b_tf.translation.y = bob;
        }
        if let Ok(mut tf) = transforms.get_mut(rig.left_leg) {
            tf.rotation = Quat::from_rotation_x(leg_ang);
        }
        if let Ok(mut tf) = transforms.get_mut(rig.right_leg) {
            tf.rotation = Quat::from_rotation_x(-leg_ang);
        }
        if let Ok(mut tf) = transforms.get_mut(rig.left_arm) {
            tf.rotation = Quat::from_rotation_x(l_arm_ang);
        }
        if let Ok(mut tf) = transforms.get_mut(rig.right_arm) {
            tf.rotation = Quat::from_rotation_x(r_arm_ang);
        }
        if let Ok(mut tf) = transforms.get_mut(rig.head) {
            let head_idle = if !walking && !rig.is_working {
                (rig.phase * 0.6).sin() * 0.14
            } else {
                0.0
            };
            tf.rotation = Quat::from_rotation_y(head_idle);
        }
    }

    // 3c. Turn carts & ships smoothly along heading
    for (ent, mut veh) in &mut veh_rigs {
        if let Ok(mut tf) = transforms.get_mut(ent) {
            let cur = Vec2::new(tf.translation.x, tf.translation.z);
            let delta = cur - veh.prev_pos;
            veh.prev_pos = cur;
            if delta.length_squared() > 0.00005 {
                let target_yaw = delta.x.atan2(delta.y);
                veh.yaw = lerp_angle(veh.yaw, target_yaw, (dt * 8.0).min(1.0));
            }
            if veh.is_ship {
                let roll = (elapsed * 1.8 + veh.seed).sin() * 0.045;
                tf.rotation = Quat::from_euler(EulerRot::YXZ, veh.yaw, 0.0, roll);
            } else {
                tf.rotation = Quat::from_rotation_y(veh.yaw);
            }
        }
    }

    // 3d. Outlying Raider Camp / Ancient Castle Ruins Landmark
    let camp = game.sim.map.raider_camp_tile;
    if vis_map.ruins_landmark.as_ref().map(|(_, p)| *p) != Some(camp) {
        if let Some((old, _)) = vis_map.ruins_landmark.take() {
            commands.entity(old).despawn();
        }
        let t = game.sim.map.get(camp.0, camp.1);
        let ry = tile_surface_y(t.terrain, t.elevation);
        let rx = camp.0 as f32 + 0.5;
        let rz = camp.1 as f32 + 0.5;
        let ruins_glb = game.assets_dir.join("models").join("castle_ruins.glb");
        let kaykit_ruins = game
            .assets_dir
            .join("kaykit")
            .join("buildings")
            .join("neutral")
            .join("building_destroyed.gltf");

        let ent = if ruins_glb.exists() {
            commands
                .spawn((Transform::from_xyz(rx, ry, rz), Visibility::default()))
                .with_children(|p| {
                    p.spawn((
                        Transform::from_scale(Vec3::splat(0.65)),
                        WorldAssetRoot(asset_server.load("models/castle_ruins.glb#Scene0")),
                    ));
                })
                .id()
        } else if kaykit_ruins.exists() {
            commands
                .spawn((Transform::from_xyz(rx, ry, rz), Visibility::default()))
                .with_children(|p| {
                    p.spawn((
                        Transform::from_scale(Vec3::splat(1.45)),
                        WorldAssetRoot(
                            asset_server.load("kaykit/buildings/neutral/building_destroyed.gltf#Scene0"),
                        ),
                    ));
                })
                .id()
        } else {
            let stone_m = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Stone,
                [0.54, 0.55, 0.52],
            );
            let moss_m = get_or_make_pbr_mat(
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                MatKind::Plain,
                [0.26, 0.42, 0.22],
            );
            commands
                .spawn((Transform::from_xyz(rx, ry, rz), Visibility::default()))
                .with_children(|p| {
                    p.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(stone_m.clone()),
                        Transform::from_xyz(-0.55, 0.72, -0.35)
                            .with_scale(Vec3::new(0.70, 1.44, 0.70)),
                    ));
                    p.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(stone_m.clone()),
                        Transform::from_xyz(0.45, 0.44, 0.25)
                            .with_rotation(Quat::from_rotation_y(0.35))
                            .with_scale(Vec3::new(1.15, 0.88, 0.34)),
                    ));
                    p.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(moss_m),
                        Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(1.9, 0.26, 1.6)),
                    ));
                })
                .id()
        };
        vis_map.ruins_landmark = Some((ent, camp));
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

    // 4b. Subtle hovered tile highlight in Select mode
    if ui.tool == ToolMode::Select {
        if let Some((tx, ty)) = ui.hovered_tile {
            let t = game.sim.map.get(tx, ty);
            if t.explored {
                let y = tile_surface_y(t.terrain, t.elevation) + 0.08;
                let cx = tx as f32 + 0.5;
                let cz = ty as f32 + 0.5;
                let col = Color::srgba(0.92, 0.80, 0.45, 0.45);
                gizmos.line(Vec3::new(cx - 0.48, y, cz - 0.48), Vec3::new(cx + 0.48, y, cz - 0.48), col);
                gizmos.line(Vec3::new(cx + 0.48, y, cz - 0.48), Vec3::new(cx + 0.48, y, cz + 0.48), col);
                gizmos.line(Vec3::new(cx + 0.48, y, cz + 0.48), Vec3::new(cx - 0.48, y, cz + 0.48), col);
                gizmos.line(Vec3::new(cx - 0.48, y, cz + 0.48), Vec3::new(cx - 0.48, y, cz - 0.48), col);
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

fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut diff = (b - a) % std::f32::consts::TAU;
    if diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    } else if diff < -std::f32::consts::PI {
        diff += std::f32::consts::TAU;
    }
    a + diff * t
}

pub fn pump_sim_events(
    mut game: ResMut<GameSim>,
    mut ui: ResMut<UiState>,
    sound: Res<SoundSystem>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    game.sim.step(dt);

    for ev in game.sim.drain_events() {
        match ev {
            sim_core::SimEvent::FloatingText { x, y, text, color } => {
                if text.starts_with("Upgraded") {
                    sound.play(SoundEffect::TierUpgrade);
                } else if text.ends_with('g') && text.starts_with('+') {
                    sound.play(SoundEffect::MarketSaleChime);
                }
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
                if text.contains("Corsair") {
                    sound.play(SoundEffect::RaidHorn);
                } else if text.starts_with("Secret Discovered") {
                    sound.play(SoundEffect::TierUpgrade);
                }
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
