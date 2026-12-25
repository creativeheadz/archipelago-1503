use crate::building_art::{
    MatKind, building_smoke_offset, get_or_make_pbr_mat, spawn_building_visual,
};
pub use crate::building_art::building_warning_height;
use crate::sound::{SoundEffect, SoundSystem};
use crate::state::{AssetBank, GameSim, ProjectileFx, ToolMode, UiState};
use crate::textures::ProceduralTextures;
use crate::world_render::tile_surface_y;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use sim_core::{
    ActorKind, ActorTask, ConnectivityWarning, HairStyle, HatStyle,
    NpcAccessory, NpcAppearance, PlacementResult, TerrainKind, UnitFaction, UnitOrder,
};
use std::collections::{HashMap, HashSet};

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
    /// A lick of flame on a burning building: keeps its own glowing material and shrinks away.
    pub is_flame: bool,
    /// Powder smoke from a cannon: thick and white, fading as it rolls out.
    pub is_gun: bool,
}

#[derive(Component)]
pub struct WarningSignBadge {
    pub base_pos: Vec3,
    pub phase: f32,
}

/// The steamer funnel's red, kept in the shared material cache.
fn boot_red_funnel(
    cache: &mut std::collections::HashMap<(MatKind, [u8; 3]), Handle<StandardMaterial>>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) -> Handle<StandardMaterial> {
    get_or_make_pbr_mat(cache, materials, tex, MatKind::Plain, [0.70, 0.22, 0.16])
}

#[derive(Component)]
pub struct RotorSpin {
    pub speed: f32,
}

#[derive(Resource, Default)]
pub struct EntityVisualMap {
    pub buildings: HashMap<u32, (Entity, String)>,
    pub warning_badges: HashMap<u32, (Entity, ConnectivityWarning, String)>,
    /// "Production paused" signs, with whether each is raised above a connectivity warning
    pub paused_badges: HashMap<u32, (Entity, bool)>,
    paused_mat: Option<Handle<StandardMaterial>>,
    pub actors: HashMap<u32, (Entity, bool)>,
    pub units: HashMap<u32, Entity>,
    pub ruins_landmark: Option<(Entity, (u16, u16))>,
    pub ghost: Option<Entity>,
    pub smoke_timer: f32,
    pub mountain_smoke_timer: f32,
    pub damage_fx_timer: f32,
    /// The last cannon shot whose smoke has been drawn.
    pub gun_smoke_seen: u32,
    /// Rubble piles by `RubbleFx::id`
    pub rubble: HashMap<u32, Entity>,
    flame_mat: Option<Handle<StandardMaterial>>,
    smoke_light_mats: Vec<Handle<StandardMaterial>>,
    smoke_gun_mats: Vec<Handle<StandardMaterial>>,
    smoke_dark_mats: Vec<Handle<StandardMaterial>>,
    warning_road_mat: Option<Handle<StandardMaterial>>,
    warning_territory_mat: Option<Handle<StandardMaterial>>,
    pub(crate) mat_cache: HashMap<(MatKind, [u8; 3]), Handle<StandardMaterial>>,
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
        for alpha in [0.24_f32, 0.15, 0.08, 0.03] {
            self.smoke_light_mats.push(materials.add(StandardMaterial {
                base_color: Color::srgba(0.90, 0.91, 0.94, alpha),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 1.0,
                ..default()
            }));
        }
        for alpha in [0.78_f32, 0.56, 0.32, 0.10] {
            self.smoke_gun_mats.push(materials.add(StandardMaterial {
                base_color: Color::srgba(0.93, 0.93, 0.91, alpha),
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
                HatStyle::Tricorne => {
                    let felt_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Cloth,
                        [0.17, 0.16, 0.18],
                    );
                    // Low crown, then three brim edges turned up into a triangle
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(felt_mat.clone()),
                        Transform::from_xyz(0.0, 0.46, 0.0).with_scale(Vec3::new(0.98, 0.34, 0.98)),
                    ));
                    for k in 0..3 {
                        let a = k as f32 * std::f32::consts::TAU / 3.0;
                        h.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(felt_mat.clone()),
                            Transform::from_xyz(a.sin() * 0.50, 0.42, a.cos() * 0.50)
                                .with_rotation(
                                    Quat::from_rotation_y(a) * Quat::from_rotation_x(-0.55),
                                )
                                .with_scale(Vec3::new(1.10, 0.10, 0.30)),
                        ));
                    }
                    h.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(brass_mat.clone()),
                        Transform::from_xyz(0.34, 0.50, 0.42).with_scale(Vec3::splat(0.14)),
                    ));
                }
                HatStyle::FlatCap => {
                    let cap_mat = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Cloth,
                        [0.30, 0.29, 0.27],
                    );
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(cap_mat.clone()),
                        Transform::from_xyz(0.0, 0.40, -0.02).with_scale(Vec3::new(1.14, 0.22, 1.18)),
                    ));
                    h.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(cap_mat),
                        Transform::from_xyz(0.0, 0.34, 0.52)
                            .with_rotation(Quat::from_rotation_x(0.20))
                            .with_scale(Vec3::new(0.84, 0.06, 0.40)),
                    ));
                }
                HatStyle::Bowler => {
                    let felt = get_or_make_pbr_mat(
                        &mut vis_map.mat_cache,
                        materials,
                        tex,
                        MatKind::Cloth,
                        [0.16, 0.15, 0.14],
                    );
                    h.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(felt.clone()),
                        Transform::from_xyz(0.0, 0.36, 0.0).with_scale(Vec3::new(1.40, 0.05, 1.40)),
                    ));
                    h.spawn((
                        Mesh3d(bank.dome.clone()),
                        MeshMaterial3d(felt),
                        Transform::from_xyz(0.0, 0.37, 0.0).with_scale(Vec3::new(0.98, 0.70, 0.98)),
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
                NpcAccessory::Musket => {
                    // Walnut stock under the arm, long iron barrel shouldered forward
                    j.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(wood_mat.clone()),
                        Transform::from_xyz(0.0, -0.16, 0.06)
                            .with_rotation(Quat::from_rotation_x(1.25))
                            .with_scale(Vec3::new(0.04, 0.24, 0.05)),
                    ));
                    j.spawn((
                        Mesh3d(bank.cylinder.clone()),
                        MeshMaterial3d(steel_mat.clone()),
                        Transform::from_xyz(0.0, -0.08, 0.30)
                            .with_rotation(Quat::from_rotation_x(1.25))
                            .with_scale(Vec3::new(0.022, 0.40, 0.022)),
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
    mut transforms: Query<
        &mut Transform,
        (Without<SmokePuff>, Without<WarningSignBadge>, Without<RotorSpin>),
    >,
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
        let t_check = game.sim.map.get(b.tile_x, b.tile_y);
        if b.owner_culture_id.is_some() && !t_check.explored {
            continue;
        }
        // A monument is drawn anew as each stage is begun and finished.
        let tier_tag = b
            .house
            .as_ref()
            .map(|h| h.tier_id.clone())
            .unwrap_or_else(|| {
                if b.stage > 0 || b.raising > 0.0 {
                    format!("{}#{}{}", b.def_id, b.stage, if b.raising > 0.0 { "+" } else { "" })
                } else {
                    b.def_id.clone()
                }
            });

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

            if let Some(model_path) = def.model.as_ref() {
                let off = def.model_offset;
                let rot = Quat::from_rotation_y(def.model_yaw_deg.to_radians());
                let scale = Vec3::splat(def.model_scale.max(0.01));
                let ent = commands
                    .spawn((Transform::from_xyz(cx, cy, cz), Visibility::default()))
                    .with_children(|p| {
                        p.spawn((
                            Transform::from_xyz(off[0], off[1], off[2])
                                .with_rotation(rot)
                                .with_scale(scale),
                            WorldAssetRoot(asset_server.load(model_path.clone())),
                        ));
                    })
                    .id();
                vis_map.buildings.insert(b.id, (ent, tier_tag));
                continue;
            }

            let faction_tint = b.owner_culture_id.and_then(|cid| {
                game.sim
                    .cultures
                    .iter()
                    .find(|c| c.id == cid)
                    .map(|c| c.color)
            });
            let ent = spawn_building_visual(
                &mut commands,
                &bank,
                &mut vis_map.mat_cache,
                &mut materials,
                &tex,
                b,
                def,
                cx,
                cy,
                cz,
                faction_tint,
            );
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

    // 1a'. "Production paused" sign above buildings the player has paused
    let paused_mat = vis_map
        .paused_mat
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(tex.paused_sign.clone()),
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                unlit: true,
                fog_enabled: false,
                ..default()
            })
        })
        .clone();
    let paused_now: HashMap<u32, bool> = game
        .sim
        .buildings
        .iter()
        .filter(|b| b.paused && b.owner_culture_id.is_none())
        .map(|b| (b.id, b.connectivity_warning.is_some()))
        .collect();
    let stale_paused: Vec<u32> = vis_map
        .paused_badges
        .iter()
        .filter(|(id, (_, raised))| paused_now.get(*id) != Some(raised))
        .map(|(id, _)| *id)
        .collect();
    for id in stale_paused {
        if let Some((ent, _)) = vis_map.paused_badges.remove(&id) {
            commands.entity(ent).despawn();
        }
    }
    for b in &game.sim.buildings {
        let Some(&raised) = paused_now.get(&b.id) else {
            continue;
        };
        if vis_map.paused_badges.contains_key(&b.id) {
            continue;
        }
        let Some(def) = game.sim.registry.buildings.get(&b.def_id) else {
            continue;
        };
        let (cx, cz) = b.center();
        let t = game.sim.map.get(b.tile_x, b.tile_y);
        let lift = if raised { 0.95 } else { 0.0 };
        let base_pos = Vec3::new(
            cx,
            tile_surface_y(t.terrain, t.elevation) + building_warning_height(b, def) + lift,
            cz,
        );
        let ent = commands
            .spawn((
                Mesh3d(bank.quad.clone()),
                MeshMaterial3d(paused_mat.clone()),
                Transform::from_translation(base_pos)
                    .with_rotation(cam_info.map(|(_, r)| r).unwrap_or(Quat::IDENTITY))
                    .with_scale(Vec3::splat(0.9)),
                NotShadowCaster,
                WarningSignBadge {
                    base_pos,
                    phase: (b.id as f32 * 0.917) % std::f32::consts::TAU,
                },
            ))
            .id();
        vis_map.paused_badges.insert(b.id, (ent, raised));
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

            // Resolve exact local-space chimney offset (custom .glb or bespoke building_art offset)
            let local_off: Option<Vec3> = if def.model.is_some() {
                def.smoke_offset
                    .map(|ov| Vec3::new(ov[0], ov[1], ov[2]))
                    .or_else(|| Some(Vec3::new(0.0, 1.35, -0.15) * def.model_scale.max(0.01)))
            } else {
                building_smoke_offset(b, def)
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
                    is_flame: false,
                    is_gun: false,
                },
            ));
        }
    }

    // 1b'. A cannon shot from a harbour battery: a flash at the muzzle and a cloud of white smoke
    // that rolls out after the ball
    if !ui.gun_smoke.is_empty() && ui.next_gun_smoke != vis_map.gun_smoke_seen {
        let gun_mat = vis_map.smoke_gun_mats[0].clone();
        let flash_mat = vis_map
            .flame_mat
            .get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgba(1.0, 0.62, 0.18, 0.88),
                    emissive: LinearRgba::new(6.0, 2.2, 0.4, 1.0),
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    ..default()
                })
            })
            .clone();
        let seen = vis_map.gun_smoke_seen;
        for &(serial, fx, fy, tx, ty) in &ui.gun_smoke {
            if serial.wrapping_sub(seen) as i32 <= 0 {
                continue;
            }
            let t = game.sim.map.get(
                fx.clamp(0.0, (game.sim.map.width - 1) as f32) as u16,
                fy.clamp(0.0, (game.sim.map.height - 1) as f32) as u16,
            );
            let ground_y = tile_surface_y(t.terrain, t.elevation);
            let dir = Vec2::new(tx - fx, ty - fy).normalize_or_zero();
            let muzzle = Vec3::new(fx + dir.x * 0.55, ground_y + 0.62, fy + dir.y * 0.55);
            commands.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(flash_mat.clone()),
                Transform::from_translation(muzzle).with_scale(Vec3::splat(0.32)),
                NotShadowCaster,
                SmokePuff {
                    vel: Vec3::new(dir.x * 1.2, 0.2, dir.y * 1.2),
                    age: 0.0,
                    lifetime: 0.20,
                    start_scale: 0.32,
                    end_scale: 0.06,
                    seed: serial as f32,
                    is_dark: false,
                    is_flame: true,
                    is_gun: false,
                },
            ));
            for k in 0..6 {
                let s = serial as f32 * 1.37 + k as f32 * 2.1;
                let spread = Vec2::new((s * 3.1).sin(), (s * 2.3).cos()) * 0.16;
                let speed = 0.30 + k as f32 * 0.14;
                commands.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(gun_mat.clone()),
                    Transform::from_translation(muzzle + Vec3::new(spread.x, 0.0, spread.y) * 0.5)
                        .with_scale(Vec3::splat(0.30)),
                    NotShadowCaster,
                    SmokePuff {
                        vel: Vec3::new(dir.x * speed + spread.x, 0.20 + k as f32 * 0.05, dir.y * speed + spread.y),
                        age: 0.0,
                        lifetime: 2.6 + k as f32 * 0.15,
                        start_scale: 0.30,
                        end_scale: 0.95 + k as f32 * 0.08,
                        seed: s,
                        is_dark: false,
                        is_flame: false,
                        is_gun: true,
                    },
                ));
            }
        }
        vis_map.gun_smoke_seen = ui.next_gun_smoke;
    }

    // 1c. Smoke, then flames, on buildings damaged in a siege
    vis_map.damage_fx_timer += dt;
    if vis_map.damage_fx_timer >= 0.22 && !game.sim.paused {
        vis_map.damage_fx_timer = 0.0;
        let dark_mat = vis_map.smoke_dark_mats[0].clone();
        let flame_mat = vis_map
            .flame_mat
            .get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgba(1.0, 0.62, 0.18, 0.88),
                    emissive: LinearRgba::new(6.0, 2.2, 0.4, 1.0),
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    ..default()
                })
            })
            .clone();
        for b in &game.sim.buildings {
            let ratio = b.hp_ratio();
            let t = game.sim.map.get(b.tile_x, b.tile_y);
            let burning = b.burning > 0.0;
            // Siege smoke and flames only belong on buildings damaged in combat; a town building
            // whose fire was just put out by the Fire Watch stops burning at once even if its
            // timbers are still charred below 60% strength.
            let siege_damaged = (b.owner_culture_id.is_some() || game.sim.combat_heat > 0.0) && ratio < 0.6;
            if (!siege_damaged && !burning) || !t.explored {
                continue;
            }
            let (cx, cz) = b.center();
            let ground_y = tile_surface_y(t.terrain, t.elevation);
            let seed = b.id as f32 * 2.3 + elapsed * 3.0;
            let ox = (seed * 1.7).sin() * b.width as f32 * 0.30;
            let oz = (seed * 2.1).cos() * b.height as f32 * 0.30;
            commands.spawn((
                Mesh3d(bank.sphere.clone()),
                MeshMaterial3d(dark_mat.clone()),
                Transform::from_xyz(cx + ox, ground_y + 1.0, cz + oz).with_scale(Vec3::splat(0.2)),
                NotShadowCaster,
                SmokePuff {
                    vel: Vec3::new(
                        game.sim.wind_angle_rad.cos() * (0.20 + game.sim.wind_strength * 0.36),
                        0.9,
                        game.sim.wind_angle_rad.sin() * (0.20 + game.sim.wind_strength * 0.36),
                    ),
                    age: 0.0,
                    lifetime: 2.6,
                    start_scale: 0.20,
                    end_scale: 0.80,
                    seed,
                    is_dark: true,
                    is_flame: false,
                    is_gun: false,
                },
            ));
            // A building on fire throws flames up from its roof as well
            if burning {
                for (k, lift) in [(0.0_f32, 0.85_f32), (1.0, 1.10), (2.0, 1.35)] {
                    let fx = (seed * 3.1 + k * 2.0).sin() * b.width as f32 * 0.28;
                    let fz = (seed * 2.7 + k * 1.3).cos() * b.height as f32 * 0.28;
                    commands.spawn((
                        Mesh3d(bank.sphere.clone()),
                        MeshMaterial3d(flame_mat.clone()),
                        Transform::from_xyz(cx + fx, ground_y + lift, cz + fz).with_scale(Vec3::splat(0.38)),
                        NotShadowCaster,
                        SmokePuff {
                            vel: Vec3::new(0.0, 1.1, 0.0),
                            age: 0.0,
                            lifetime: 0.75,
                            start_scale: 0.38,
                            end_scale: 0.05,
                            seed: seed + k,
                            is_dark: false,
                            is_flame: true,
                            is_gun: false,
                        },
                    ));
                }
            }
            if siege_damaged && ratio < 0.3 {
                commands.spawn((
                    Mesh3d(bank.sphere.clone()),
                    MeshMaterial3d(flame_mat.clone()),
                    Transform::from_xyz(cx - oz * 0.8, ground_y + 0.55, cz + ox * 0.8)
                        .with_scale(Vec3::splat(0.30)),
                    NotShadowCaster,
                    SmokePuff {
                        vel: Vec3::new(0.0, 0.75, 0.0),
                        age: 0.0,
                        lifetime: 0.7,
                        start_scale: 0.30,
                        end_scale: 0.05,
                        seed,
                        is_dark: false,
                        is_flame: true,
                        is_gun: false,
                    },
                ));
            }
        }
    }

    // 1d. Rubble where buildings collapsed
    let live_rubble: HashSet<u32> = ui.rubble.iter().map(|r| r.id).collect();
    let cleared: Vec<u32> = vis_map
        .rubble
        .keys()
        .filter(|id| !live_rubble.contains(id))
        .copied()
        .collect();
    for id in cleared {
        if let Some(ent) = vis_map.rubble.remove(&id) {
            commands.entity(ent).despawn();
        }
    }
    for r in &ui.rubble {
        if vis_map.rubble.contains_key(&r.id) {
            continue;
        }
        let tx = (r.x.floor().max(0.0) as u16).min(game.sim.map.width - 1);
        let ty = (r.y.floor().max(0.0) as u16).min(game.sim.map.height - 1);
        let t = game.sim.map.get(tx, ty);
        let ground_y = tile_surface_y(t.terrain, t.elevation);
        let stone = get_or_make_pbr_mat(
            &mut vis_map.mat_cache,
            &mut materials,
            &tex,
            MatKind::Stone,
            [0.56, 0.54, 0.50],
        );
        let timber = get_or_make_pbr_mat(
            &mut vis_map.mat_cache,
            &mut materials,
            &tex,
            MatKind::Timber,
            [0.36, 0.26, 0.19],
        );
        let ash = get_or_make_pbr_mat(
            &mut vis_map.mat_cache,
            &mut materials,
            &tex,
            MatKind::Plain,
            [0.20, 0.18, 0.17],
        );
        let w = r.width as f32 * 0.9;
        let d = r.height as f32 * 0.9;
        let rid = r.id;
        let ent = commands
            .spawn((
                Transform::from_xyz(r.x, ground_y, r.y),
                Visibility::default(),
            ))
            .with_children(|p| {
                // Scorched ground under the fallen walls
                p.spawn((
                    Mesh3d(bank.cube.clone()),
                    MeshMaterial3d(ash.clone()),
                    Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(w, 0.05, d)),
                ));
                // Fallen stones and charred beams, laid out the same way every time for one pile
                for k in 0..8u32 {
                    let h = (rid.wrapping_mul(7919).wrapping_add(k * 104_729) % 10_000) as f32;
                    let fx = (h * 0.37).sin() * w * 0.36;
                    let fz = (h * 0.53).cos() * d * 0.36;
                    let rot = Quat::from_euler(
                        EulerRot::YXZ,
                        h * 0.71,
                        (h * 0.29).sin() * 0.45,
                        (h * 0.41).cos() * 0.35,
                    );
                    let (mat, scale) = if k % 3 == 0 {
                        (timber.clone(), Vec3::new(0.11, 0.10, 0.55 + (h * 0.13).sin().abs() * 0.5))
                    } else {
                        let sz = 0.20 + (h * 0.19).sin().abs() * 0.20;
                        (stone.clone(), Vec3::new(sz * 1.3, sz * 0.8, sz))
                    };
                    p.spawn((
                        Mesh3d(bank.cube.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(fx, 0.12 + (k % 2) as f32 * 0.07, fz)
                            .with_rotation(rot)
                            .with_scale(scale),
                    ));
                }
            })
            .id();
        vis_map.rubble.insert(rid, ent);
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
                        is_flame: false,
                        is_gun: false,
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
                        is_flame: false,
                        is_gun: false,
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
                    is_flame: false,
                    is_gun: false,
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
            if puff.is_flame {
                // A tongue of flame: tall and narrow, flickering as it rises
                let flick = 1.0 + 0.18 * (puff.age * 31.0 + puff.seed * 5.0).sin();
                tf.scale = Vec3::new(k * 0.72, k * 1.75 * flick, k * 0.72);
                continue;
            }
            if !puff.is_dark && puff.start_scale > 0.45 {
                // Wide wispy alpine mist around snowy summits
                tf.scale = Vec3::new(k * 1.45, k * 0.48, k * 1.15);
            } else {
                tf.scale = Vec3::splat(k);
            }
            if puff.is_flame {
                continue;
            }
            let stage = ((t * 4.0).floor() as usize).min(3);
            let target_mat = if puff.is_gun {
                &vis_map.smoke_gun_mats[stage]
            } else if puff.is_dark {
                &vis_map.smoke_dark_mats[stage]
            } else {
                &vis_map.smoke_light_mats[stage]
            };
            if mat_h.0 != *target_mat {
                mat_h.0 = target_mat.clone();
            }
        }
    }

    // 2. Sync townsfolk actors (articulated harvesters/shoppers + turning carts)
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

    // 3. Sync Controllable Units & Ships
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
                let deck_mat = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::Timber,
                    [0.72, 0.56, 0.36],
                );
                let dark_trim = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::Timber,
                    [0.36, 0.24, 0.14],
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
                let net_mat = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::Glass,
                    [0.36, 0.72, 0.82],
                );
                let brass_mat = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::Copper,
                    [0.88, 0.70, 0.26],
                );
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
                        match u.profession_id.as_str() {
                            "fishing_boat" => {
                                // Compact agile coastal cutter with fishing net & catch basket
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(hull_mat.clone()),
                                    Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(0.42, 0.20, 0.86)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cone.clone()),
                                    MeshMaterial3d(hull_mat.clone()),
                                    Transform::from_xyz(0.0, 0.14, 0.50)
                                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                        .with_scale(Vec3::new(0.42, 0.28, 0.20)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cylinder.clone()),
                                    MeshMaterial3d(dark_trim.clone()),
                                    Transform::from_xyz(0.0, 0.54, 0.04).with_scale(Vec3::new(0.06, 0.82, 0.06)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(sail_mat.clone()),
                                    Transform::from_xyz(0.0, 0.58, -0.02)
                                        .with_rotation(Quat::from_rotation_y(0.28))
                                        .with_scale(Vec3::new(0.05, 0.54, 0.56)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(net_mat.clone()),
                                    Transform::from_xyz(0.0, 0.24, -0.24).with_scale(Vec3::new(0.28, 0.14, 0.26)),
                                ));
                            }
                            "steamship" => {
                                // Paddle steamer: iron hull with a red waterline, white deckhouse,
                                // red funnel with a black top, and paddle wheels that turn
                                let iron_hull = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Iron,
                                    [0.22, 0.24, 0.27],
                                );
                                let boot_red = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.62, 0.20, 0.17],
                                );
                                let white = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.92, 0.91, 0.86],
                                );
                                let black = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.12, 0.12, 0.13],
                                );
                                let window = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::WarmWindow,
                                    [1.0, 0.80, 0.45],
                                );
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(boot_red),
                                    Transform::from_xyz(0.0, 0.06, 0.0).with_scale(Vec3::new(0.66, 0.08, 1.58)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(iron_hull.clone()),
                                    Transform::from_xyz(0.0, 0.19, 0.0).with_scale(Vec3::new(0.64, 0.22, 1.56)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cone.clone()),
                                    MeshMaterial3d(iron_hull.clone()),
                                    Transform::from_xyz(0.0, 0.17, 0.92)
                                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                        .with_scale(Vec3::new(0.62, 0.34, 0.30)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(deck_mat.clone()),
                                    Transform::from_xyz(0.0, 0.31, 0.0).with_scale(Vec3::new(0.60, 0.03, 1.50)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(white.clone()),
                                    Transform::from_xyz(0.0, 0.42, -0.30).with_scale(Vec3::new(0.44, 0.20, 0.62)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(white.clone()),
                                    Transform::from_xyz(0.0, 0.59, -0.08).with_scale(Vec3::new(0.30, 0.14, 0.22)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(window),
                                    Transform::from_xyz(0.0, 0.60, 0.035).with_scale(Vec3::new(0.26, 0.05, 0.01)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cylinder.clone()),
                                    MeshMaterial3d(boot_red_funnel(&mut vis_map.mat_cache, &mut materials, &tex)),
                                    Transform::from_xyz(0.0, 0.80, -0.34).with_scale(Vec3::new(0.16, 0.60, 0.16)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cylinder.clone()),
                                    MeshMaterial3d(black.clone()),
                                    Transform::from_xyz(0.0, 1.08, -0.34).with_scale(Vec3::new(0.17, 0.12, 0.17)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cylinder.clone()),
                                    MeshMaterial3d(dark_trim.clone()),
                                    Transform::from_xyz(0.0, 0.76, 0.46).with_scale(Vec3::new(0.05, 0.90, 0.05)),
                                ));
                                // Paddle wheels on both beams, axle across the hull
                                for side in [-0.38_f32, 0.38] {
                                    p.spawn((
                                        Transform::from_xyz(side, 0.28, 0.04)
                                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                                        Visibility::default(),
                                    ))
                                    .with_children(|pivot| {
                                        pivot
                                            .spawn((Transform::default(), Visibility::default(), RotorSpin { speed: -2.6 }))
                                            .with_children(|wheel| {
                                                for k in 0..8 {
                                                    let th = k as f32 * std::f32::consts::TAU / 8.0;
                                                    wheel.spawn((
                                                        Mesh3d(bank.cube.clone()),
                                                        MeshMaterial3d(dark_trim.clone()),
                                                        Transform::from_xyz(th.cos() * 0.17, 0.0, th.sin() * 0.17)
                                                            .with_rotation(Quat::from_rotation_y(-th))
                                                            .with_scale(Vec3::new(0.14, 0.10, 0.025)),
                                                    ));
                                                }
                                                wheel.spawn((
                                                    Mesh3d(bank.cylinder.clone()),
                                                    MeshMaterial3d(white.clone()),
                                                    Transform::from_scale(Vec3::new(0.12, 0.12, 0.12)),
                                                ));
                                            });
                                    });
                                    // Curved paddle box cover over the top of each wheel
                                    p.spawn((
                                        Mesh3d(bank.cube.clone()),
                                        MeshMaterial3d(white.clone()),
                                        Transform::from_xyz(side * 1.03, 0.50, 0.04).with_scale(Vec3::new(0.10, 0.04, 0.44)),
                                    ));
                                }
                            }
                            "indiaman" => {
                                // East Indiaman: a long dark hull with a gilded strake and gun ports,
                                // a high stern castle with a lit stern gallery, three masts of
                                // square sail, a bowsprit and a long pennant at the main top
                                use std::f32::consts::FRAC_PI_2;
                                let gilt = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.84, 0.66, 0.28],
                                );
                                let port = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.10, 0.09, 0.08],
                                );
                                let window = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::WarmWindow,
                                    [1.0, 0.80, 0.45],
                                );
                                let pennant = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.74, 0.18, 0.16],
                                );
                                let part = |p: &mut ChildSpawnerCommands, mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, t: Transform| {
                                    p.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), t));
                                };
                                let at = |x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32| {
                                    Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sz))
                                };
                                // Hull, waterline, gilded strake and deck
                                part(p, &bank.cube, &dark_trim, at(0.0, 0.06, 0.0, 0.80, 0.08, 1.76));
                                part(p, &bank.cube, &hull_mat, at(0.0, 0.20, 0.0, 0.84, 0.28, 1.80));
                                part(p, &bank.cone, &hull_mat, Transform::from_xyz(0.0, 0.21, 1.06)
                                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                                    .with_scale(Vec3::new(0.82, 0.44, 0.30)));
                                part(p, &bank.cube, &gilt, at(0.0, 0.31, 0.0, 0.85, 0.045, 1.72));
                                part(p, &bank.cube, &deck_mat, at(0.0, 0.345, 0.04, 0.76, 0.02, 1.66));
                                // A row of gun ports down each side
                                for side in [-0.425_f32, 0.425] {
                                    for z in [-0.42_f32, -0.16, 0.10, 0.36, 0.62] {
                                        part(p, &bank.cube, &port, at(side, 0.215, z, 0.02, 0.07, 0.09));
                                    }
                                }
                                // Forecastle and the high stern castle with its gilded gallery
                                part(p, &bank.cube, &hull_mat, at(0.0, 0.42, 0.80, 0.74, 0.16, 0.34));
                                part(p, &bank.cube, &hull_mat, at(0.0, 0.47, -0.66, 0.82, 0.30, 0.50));
                                part(p, &bank.cube, &gilt, at(0.0, 0.635, -0.66, 0.84, 0.03, 0.52));
                                part(p, &bank.cube, &gilt, at(0.0, 0.42, -0.915, 0.72, 0.40, 0.02));
                                for (wy, xs) in [(0.50_f32, [-0.22_f32, 0.0, 0.22]), (0.33, [-0.22, 0.0, 0.22])] {
                                    for wx in xs {
                                        part(p, &bank.cube, &window, at(wx, wy, -0.928, 0.12, 0.09, 0.01));
                                    }
                                }
                                // Stern lantern
                                part(p, &bank.cylinder, &dark_trim, at(0.0, 0.72, -0.86, 0.03, 0.16, 0.03));
                                part(p, &bank.sphere, &window, at(0.0, 0.82, -0.86, 0.09, 0.11, 0.09));
                                // Bowsprit
                                part(p, &bank.cylinder, &dark_trim, Transform::from_xyz(0.0, 0.50, 1.32)
                                    .with_rotation(Quat::from_rotation_x(1.22))
                                    .with_scale(Vec3::new(0.05, 0.72, 0.05)));
                                // Three masts: fore and main carry a course and a topsail, the
                                // mizzen a fore-and-aft sail
                                let deck = 0.35;
                                for (mz, mh, wide, square) in
                                    [(0.48_f32, 1.70_f32, 0.80_f32, true), (-0.04, 2.05, 0.94, true), (-0.56, 1.42, 0.0, false)]
                                {
                                    part(p, &bank.cylinder, &dark_trim, at(0.0, deck + mh * 0.5, mz, 0.075, mh, 0.075));
                                    if square {
                                        for (fy, fw, fh) in [(0.36_f32, 1.0_f32, 0.50_f32), (0.70, 0.78, 0.40)] {
                                            let sy = deck + mh * fy;
                                            part(p, &bank.cube, &sail_mat, at(0.0, sy, mz + 0.05, wide * fw, mh * fh * 0.52, 0.05));
                                            part(p, &bank.cube, &dark_trim, at(0.0, sy + mh * fh * 0.27, mz + 0.03, wide * fw + 0.08, 0.035, 0.035));
                                        }
                                    } else {
                                        part(p, &bank.cube, &sail_mat, at(0.0, deck + mh * 0.46, mz - 0.22, 0.04, mh * 0.48, 0.46));
                                        part(p, &bank.cube, &dark_trim, at(0.0, deck + mh * 0.71, mz - 0.22, 0.03, 0.03, 0.50));
                                    }
                                }
                                // A long red pennant streams from the main top
                                part(p, &bank.cube, &pennant, at(0.0, deck + 2.02, -0.24, 0.02, 0.07, 0.42));
                            }
                            "pirate_sloop" => {
                                // A pirate sloop: a low black hull with a red strake, one raked mast
                                // with a big gaff mainsail and a jib in patched, weathered canvas, a
                                // long bowsprit, swivel guns on the rails and a black flag at the top
                                use std::f32::consts::FRAC_PI_2;
                                let canvas = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Cloth,
                                    [0.42, 0.36, 0.30],
                                );
                                let patch = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Cloth,
                                    [0.30, 0.25, 0.21],
                                );
                                let strake = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.56, 0.14, 0.12],
                                );
                                let black = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.05, 0.05, 0.06],
                                );
                                let bone = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Plain,
                                    [0.92, 0.90, 0.84],
                                );
                                let gun = get_or_make_pbr_mat(
                                    &mut vis_map.mat_cache,
                                    &mut materials,
                                    &tex,
                                    MatKind::Iron,
                                    [0.20, 0.20, 0.22],
                                );
                                let part = |p: &mut ChildSpawnerCommands, mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, t: Transform| {
                                    p.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), t));
                                };
                                let at = |x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32| {
                                    Transform::from_xyz(x, y, z).with_scale(Vec3::new(sx, sy, sz))
                                };
                                // Hull, red strake, deck and a low stern cabin
                                part(p, &bank.cube, &hull_mat, at(0.0, 0.14, 0.0, 0.54, 0.24, 1.26));
                                part(p, &bank.cone, &hull_mat, Transform::from_xyz(0.0, 0.15, 0.76)
                                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                                    .with_scale(Vec3::new(0.52, 0.40, 0.28)));
                                part(p, &bank.cube, &strake, at(0.0, 0.245, 0.0, 0.555, 0.04, 1.22));
                                part(p, &bank.cube, &deck_mat, at(0.0, 0.265, 0.0, 0.48, 0.02, 1.16));
                                part(p, &bank.cube, &hull_mat, at(0.0, 0.34, -0.46, 0.40, 0.14, 0.30));
                                part(p, &bank.cube, &black, at(0.0, 0.42, -0.46, 0.42, 0.02, 0.32));
                                // Swivel guns on the rails
                                for side in [-0.27_f32, 0.27] {
                                    for z in [0.30_f32, -0.12] {
                                        part(p, &bank.cylinder, &gun, Transform::from_xyz(side, 0.33, z)
                                            .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
                                            .with_scale(Vec3::new(0.05, 0.18, 0.05)));
                                    }
                                }
                                // Bowsprit, a raked mast, boom and gaff
                                part(p, &bank.cylinder, &dark_trim, Transform::from_xyz(0.0, 0.38, 1.02)
                                    .with_rotation(Quat::from_rotation_x(1.25))
                                    .with_scale(Vec3::new(0.04, 0.66, 0.04)));
                                part(p, &bank.cylinder, &dark_trim, Transform::from_xyz(0.0, 1.00, 0.14)
                                    .with_rotation(Quat::from_rotation_x(-0.08))
                                    .with_scale(Vec3::new(0.06, 1.50, 0.06)));
                                part(p, &bank.cylinder, &dark_trim, Transform::from_xyz(0.05, 0.48, -0.28)
                                    .with_rotation(Quat::from_rotation_y(0.22) * Quat::from_rotation_x(FRAC_PI_2))
                                    .with_scale(Vec3::new(0.04, 0.80, 0.04)));
                                part(p, &bank.cylinder, &dark_trim, Transform::from_xyz(0.05, 1.46, -0.10)
                                    .with_rotation(Quat::from_rotation_y(0.22) * Quat::from_rotation_x(1.05))
                                    .with_scale(Vec3::new(0.035, 0.60, 0.035)));
                                // The mainsail, sheeted out a little, with a darker patch; the jib
                                part(p, &bank.cube, &canvas, Transform::from_xyz(0.05, 0.98, -0.24)
                                    .with_rotation(Quat::from_rotation_y(0.22))
                                    .with_scale(Vec3::new(0.035, 0.92, 0.66)));
                                part(p, &bank.cube, &patch, Transform::from_xyz(0.07, 0.80, -0.36)
                                    .with_rotation(Quat::from_rotation_y(0.22))
                                    .with_scale(Vec3::new(0.04, 0.22, 0.20)));
                                part(p, &bank.cube, &canvas, Transform::from_xyz(0.0, 0.88, 0.50)
                                    .with_rotation(Quat::from_rotation_x(-0.42))
                                    .with_scale(Vec3::new(0.03, 0.86, 0.30)));
                                // The black flag at the masthead, with a white mark
                                part(p, &bank.cube, &black, at(0.0, 1.66, 0.00, 0.02, 0.20, 0.30));
                                part(p, &bank.sphere, &bone, at(0.0, 1.68, 0.00, 0.03, 0.08, 0.08));
                                part(p, &bank.cube, &bone, Transform::from_xyz(0.0, 1.60, 0.0)
                                    .with_rotation(Quat::from_rotation_x(0.7))
                                    .with_scale(Vec3::new(0.026, 0.02, 0.14)));
                                part(p, &bank.cube, &bone, Transform::from_xyz(0.0, 1.60, 0.0)
                                    .with_rotation(Quat::from_rotation_x(-0.7))
                                    .with_scale(Vec3::new(0.026, 0.02, 0.14)));
                                // A stern lantern
                                part(p, &bank.sphere, &brass_mat, at(0.0, 0.50, -0.64, 0.07, 0.09, 0.07));
                            }
                            "troop_transport" => {
                                // Twin-masted Caravel War/Troop Transport with gunwale shields & raised castles
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(hull_mat.clone()),
                                    Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::new(0.72, 0.28, 1.44)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cone.clone()),
                                    MeshMaterial3d(hull_mat.clone()),
                                    Transform::from_xyz(0.0, 0.18, 0.84)
                                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                        .with_scale(Vec3::new(0.70, 0.38, 0.28)),
                                ));
                                // Stern & forecastle decks
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(deck_mat.clone()),
                                    Transform::from_xyz(0.0, 0.34, -0.46).with_scale(Vec3::new(0.68, 0.18, 0.44)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(deck_mat.clone()),
                                    Transform::from_xyz(0.0, 0.31, 0.48).with_scale(Vec3::new(0.60, 0.12, 0.32)),
                                ));
                                // Twin masts + sails
                                for (mz, mh, sw, sh) in [(0.16_f32, 1.24_f32, 0.86_f32, 0.66_f32), (-0.34, 0.96, 0.64, 0.48)] {
                                    p.spawn((
                                        Mesh3d(bank.cylinder.clone()),
                                        MeshMaterial3d(dark_trim.clone()),
                                        Transform::from_xyz(0.0, 0.24 + mh * 0.5, mz).with_scale(Vec3::new(0.08, mh, 0.08)),
                                    ));
                                    p.spawn((
                                        Mesh3d(bank.cube.clone()),
                                        MeshMaterial3d(sail_mat.clone()),
                                        Transform::from_xyz(0.0, 0.28 + mh * 0.56, mz + 0.05).with_scale(Vec3::new(sw, sh, 0.06)),
                                    ));
                                }
                                // Row of round shields along both gunwales
                                for side in [-0.37_f32, 0.37] {
                                    for sz in [-0.20_f32, 0.02, 0.24] {
                                        p.spawn((
                                            Mesh3d(bank.cylinder.clone()),
                                            MeshMaterial3d(brass_mat.clone()),
                                            Transform::from_xyz(side, 0.30, sz)
                                                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                                                .with_scale(Vec3::new(0.16, 0.04, 0.16)),
                                        ));
                                    }
                                }
                            }
                            _ => {
                                // Trade Cog / Goods Transport with prow, stern cabin & stacked cargo crates
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(hull_mat.clone()),
                                    Transform::from_xyz(0.0, 0.15, 0.0).with_scale(Vec3::new(0.60, 0.26, 1.16)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cone.clone()),
                                    MeshMaterial3d(hull_mat.clone()),
                                    Transform::from_xyz(0.0, 0.16, 0.70)
                                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                        .with_scale(Vec3::new(0.58, 0.34, 0.26)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(deck_mat.clone()),
                                    Transform::from_xyz(0.0, 0.32, -0.38).with_scale(Vec3::new(0.56, 0.16, 0.36)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cylinder.clone()),
                                    MeshMaterial3d(dark_trim),
                                    Transform::from_xyz(0.0, 0.72, 0.04).with_scale(Vec3::new(0.08, 1.15, 0.08)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(sail_mat),
                                    Transform::from_xyz(0.0, 0.78, 0.09).with_scale(Vec3::new(0.78, 0.64, 0.06)),
                                ));
                                // Cargo crates on foredeck
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(deck_mat),
                                    Transform::from_xyz(-0.10, 0.34, 0.26).with_scale(Vec3::splat(0.20)),
                                ));
                                p.spawn((
                                    Mesh3d(bank.cube.clone()),
                                    MeshMaterial3d(brass_mat),
                                    Transform::from_xyz(0.12, 0.32, 0.22).with_scale(Vec3::splat(0.16)),
                                ));
                            }
                        }
                    })
                    .id()
            } else if u.profession_id == "airship" {
                // Electric Age rigid airship: a long silver envelope, tail fins, a gondola and two propellers
                let skin = get_or_make_pbr_mat(&mut vis_map.mat_cache, &mut materials, &tex, MatKind::Cloth, [0.80, 0.80, 0.76]);
                let rib = get_or_make_pbr_mat(&mut vis_map.mat_cache, &mut materials, &tex, MatKind::Iron, [0.52, 0.54, 0.56]);
                let gondola = get_or_make_pbr_mat(&mut vis_map.mat_cache, &mut materials, &tex, MatKind::Timber, [0.42, 0.28, 0.17]);
                let window = get_or_make_pbr_mat(&mut vis_map.mat_cache, &mut materials, &tex, MatKind::WarmWindow, [0.98, 0.84, 0.48]);
                let band = get_or_make_pbr_mat(&mut vis_map.mat_cache, &mut materials, &tex, MatKind::Cloth, [0.72, 0.20, 0.18]);
                commands
                    .spawn((
                        Transform::from_xyz(u.x, y + 2.8, u.y),
                        Visibility::default(),
                        VehicleRig {
                            prev_pos: Vec2::new(u.x, u.y),
                            yaw: 0.0,
                            is_ship: true,
                            seed: u.id as f32,
                        },
                    ))
                    .with_children(|p| {
                        let len = 2.3_f32;
                        let rad = 0.32_f32;
                        p.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(skin.clone()),
                            Transform::from_xyz(0.0, 0.30, 0.0).with_scale(Vec3::new(rad * 2.0, rad * 2.0, len)),
                        ));
                        // Rib rings along the frame
                        for k in [-0.70_f32, -0.35, 0.0, 0.35, 0.70] {
                            let r = rad * 2.0 * (1.0 - (k / (len * 0.5)).powi(2)).sqrt() + 0.012;
                            p.spawn((
                                Mesh3d(bank.cylinder.clone()),
                                MeshMaterial3d(rib.clone()),
                                Transform::from_xyz(0.0, 0.30, k)
                                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                    .with_scale(Vec3::new(r, 0.012, r)),
                            ));
                        }
                        // A painted band near the nose
                        let rb = rad * 2.0 * (1.0 - (0.62_f32 / (len * 0.5)).powi(2)).sqrt() + 0.01;
                        p.spawn((
                            Mesh3d(bank.cylinder.clone()),
                            MeshMaterial3d(band),
                            Transform::from_xyz(0.0, 0.30, 0.62)
                                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                                .with_scale(Vec3::new(rb, 0.05, rb)),
                        ));
                        // Cruciform tail fins
                        let fz = -len * 0.40;
                        for (fx, fy, sx, sy) in [(0.0, 0.30 + rad * 0.8, 0.02, 0.26), (0.0, 0.30 - rad * 0.8, 0.02, 0.26), (rad * 0.8, 0.30, 0.26, 0.02), (-rad * 0.8, 0.30, 0.26, 0.02)] {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(skin.clone()),
                                Transform::from_xyz(fx, fy, fz).with_scale(Vec3::new(sx, sy, 0.34)),
                            ));
                        }
                        // Gondola with lit windows
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(gondola.clone()),
                            Transform::from_xyz(0.0, -0.08, 0.18).with_scale(Vec3::new(0.16, 0.10, 0.52)),
                        ));
                        for sx in [-0.081_f32, 0.081] {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(window.clone()),
                                Transform::from_xyz(sx, -0.07, 0.18).with_scale(Vec3::new(0.005, 0.04, 0.40)),
                            ));
                        }
                        for (sz, ex) in [(0.0_f32, 0.0_f32), (0.36, 0.0)] {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(rib.clone()),
                                Transform::from_xyz(ex, 0.04, sz).with_scale(Vec3::new(0.012, 0.16, 0.012)),
                            ));
                        }
                        // Engine pods with spinning propellers at the back
                        for ex in [-0.30_f32, 0.30] {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(gondola.clone()),
                                Transform::from_xyz(ex, 0.04, -0.40).with_scale(Vec3::new(0.08, 0.08, 0.20)),
                            ));
                            p.spawn((
                                Transform::from_xyz(ex, 0.04, -0.52).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                                Visibility::default(),
                            ))
                            .with_children(|pivot| {
                                pivot
                                    .spawn((Transform::default(), Visibility::default(), RotorSpin { speed: 16.0 }))
                                    .with_children(|prop| {
                                        prop.spawn((
                                            Mesh3d(bank.cube.clone()),
                                            MeshMaterial3d(rib.clone()),
                                            Transform::from_scale(Vec3::new(0.28, 0.01, 0.04)),
                                        ));
                                    });
                            });
                        }
                    })
                    .id()
            } else if u.profession_id == "scout_gyro" || u.profession_id == "cargo_airship" {
                let body_mat = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::TechPanel,
                    [0.92, 0.95, 0.98],
                );
                let accent_mat = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::CyanGlow,
                    [0.35, 0.88, 1.0],
                );
                let glass_mat = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::Glass,
                    [0.42, 0.72, 0.92],
                );
                let dark_metal = get_or_make_pbr_mat(
                    &mut vis_map.mat_cache,
                    &mut materials,
                    &tex,
                    MatKind::Iron,
                    [0.34, 0.38, 0.44],
                );
                let is_heavy = u.profession_id == "cargo_airship";
                commands
                    .spawn((
                        Transform::from_xyz(u.x, y + 2.8, u.y),
                        Visibility::default(),
                        VehicleRig {
                            prev_pos: Vec2::new(u.x, u.y),
                            yaw: 0.0,
                            is_ship: true,
                            seed: u.id as f32,
                        },
                    ))
                    .with_children(|p| {
                        let hull_s = if is_heavy {
                            Vec3::new(0.68, 0.38, 1.45)
                        } else {
                            Vec3::new(0.42, 0.26, 0.92)
                        };
                        p.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(body_mat.clone()),
                            Transform::from_xyz(0.0, 0.16, 0.0).with_scale(hull_s),
                        ));
                        p.spawn((
                            Mesh3d(bank.sphere.clone()),
                            MeshMaterial3d(glass_mat),
                            Transform::from_xyz(0.0, 0.18, hull_s.z * 0.26).with_scale(hull_s * 0.52),
                        ));
                        // Wing boom + twin spinning rotors
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(dark_metal.clone()),
                            Transform::from_xyz(0.0, 0.22, 0.0).with_scale(Vec3::new(hull_s.x * 2.2, 0.06, 0.18)),
                        ));
                        for rx in [-hull_s.x * 0.98, hull_s.x * 0.98] {
                            p.spawn((
                                Mesh3d(bank.cube.clone()),
                                MeshMaterial3d(dark_metal.clone()),
                                Transform::from_xyz(rx, 0.32, 0.0).with_scale(Vec3::new(0.68, 0.03, 0.08)),
                                RotorSpin { speed: 18.0 },
                            ));
                        }
                        p.spawn((
                            Mesh3d(bank.cube.clone()),
                            MeshMaterial3d(accent_mat),
                            Transform::from_xyz(0.0, 0.16, -hull_s.z * 0.42).with_scale(Vec3::new(0.18, 0.12, 0.12)),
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
            let is_air = u.is_flying;
            let y = if is_air {
                tile_surface_y(tile.terrain, tile.elevation).max(0.0)
                    + 2.85
                    + (elapsed * 2.4 + u.id as f32).sin() * 0.12
            } else if u.is_ship {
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

            // 3D Meeting Point (Rally Point) flag & dashed guidance line for selected training building
            if let Some((rx, rz)) = b.rally_point {
                let rtx = rx.clamp(0.0, (game.sim.map.width - 1) as f32) as u16;
                let rtz = rz.clamp(0.0, (game.sim.map.height - 1) as f32) as u16;
                let rt = game.sim.map.get(rtx, rtz);
                let ry = tile_surface_y(rt.terrain, rt.elevation) + 0.14;
                let flag_col = Color::srgb(0.98, 0.84, 0.28);
                let pennant_col = Color::srgb(0.95, 0.34, 0.24);
                let start = Vec3::new(cx, y + 0.25, cz);
                let end = Vec3::new(rx, ry + 0.08, rz);
                let segs = 12;
                for s in 0..segs {
                    if s % 2 == 0 {
                        let t0 = s as f32 / segs as f32;
                        let t1 = (s as f32 + 0.72) / segs as f32;
                        gizmos.line(start.lerp(end, t0), start.lerp(end, t1), flag_col);
                    }
                }
                let flag_iso = Isometry3d::new(
                    Vec3::new(rx, ry, rz),
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                );
                gizmos.circle(flag_iso, 0.42, flag_col);
                // Flagpole + waving pennant
                let pole_base = Vec3::new(rx, ry, rz);
                let pole_top = Vec3::new(rx, ry + 1.55, rz);
                gizmos.line(pole_base, pole_top, flag_col);
                let wave = (elapsed * 4.5).sin() * 0.12;
                let tip = Vec3::new(rx + 0.68, ry + 1.32 + wave, rz + 0.12);
                let mid = Vec3::new(rx, ry + 1.06, rz);
                gizmos.line(pole_top, tip, pennant_col);
                gizmos.line(tip, mid, pennant_col);
                gizmos.line(pole_top, Vec3::new(rx + 0.48, ry + 1.24 + wave * 0.6, rz + 0.08), pennant_col);
            }
        }
    }

    // Live preview when placing a building Meeting Point
    if let (ToolMode::SetRallyPoint(bid), Some((tx, ty))) = (&ui.tool, ui.hovered_tile) {
        if let Some(b) = game.sim.buildings.iter().find(|b| b.id == *bid) {
            let (cx, cz) = b.center();
            let bt = game.sim.map.get(b.tile_x, b.tile_y);
            let by = tile_surface_y(bt.terrain, bt.elevation) + 0.35;
            let ht = game.sim.map.get(tx, ty);
            let hy = tile_surface_y(ht.terrain, ht.elevation) + 0.14;
            let hx = tx as f32 + 0.5;
            let hz = ty as f32 + 0.5;
            let preview_col = Color::srgba(0.45, 0.92, 0.98, 0.9);
            gizmos.line(Vec3::new(cx, by, cz), Vec3::new(hx, hy + 0.08, hz), preview_col);
            let iso = Isometry3d::new(
                Vec3::new(hx, hy, hz),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            );
            gizmos.circle(iso, 0.48, preview_col);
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
    // The realm waits while a full menu is open.
    if !ui.menu_open() {
        game.sim.step(dt);
    }
    ui.stores_book.observe(&game.sim);
    ui.novelties.observe(&game.sim);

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
                // A dark ball is a cannon shot: slower and lower, with smoke at the gun
                let cannon = color[0] < 0.3 && color[1] < 0.3;
                if cannon {
                    ui.next_gun_smoke = ui.next_gun_smoke.wrapping_add(1);
                    let serial = ui.next_gun_smoke;
                    ui.gun_smoke.push((serial, from_x, from_y, to_x, to_y));
                    if ui.gun_smoke.len() > 8 {
                        ui.gun_smoke.remove(0);
                    }
                }
                ui.projectiles.push(ProjectileFx {
                    from: Vec3::new(from_x, if cannon { 0.6 } else { 0.9 }, from_y),
                    to: Vec3::new(to_x, 0.5, to_y),
                    color: Color::srgb(color[0], color[1], color[2]),
                    age: 0.0,
                    duration: if cannon { 0.55 } else { 0.28 },
                });
            }
            sim_core::SimEvent::BannerNotice { text } => {
                if text.contains("Corsair") || text.starts_with("War declared") {
                    sound.play(SoundEffect::RaidHorn);
                } else if text.starts_with("Secret Discovered") {
                    sound.play(SoundEffect::TierUpgrade);
                }
                ui.status_banner = Some((text, 6.0));
            }
            sim_core::SimEvent::BuildingDestroyed {
                x,
                y,
                width,
                height,
                player_owned,
                ..
            } => {
                sound.play(SoundEffect::Demolish);
                if player_owned {
                    sound.play(SoundEffect::RaidHorn);
                }
                let id = ui.next_rubble_id;
                ui.next_rubble_id = ui.next_rubble_id.wrapping_add(1);
                if ui.rubble.len() < 60 {
                    ui.rubble.push(crate::state::RubbleFx {
                        id,
                        x,
                        y,
                        width,
                        height,
                        age: 0.0,
                    });
                }
            }
            sim_core::SimEvent::FeastBegins { kind } => {
                sound.play(SoundEffect::TierUpgrade);
                ui.status_banner = Some((format!("{} begins. {}", kind.name(), kind.effect()), 7.0));
            }
            sim_core::SimEvent::NeighbourAsks { .. } => {
                sound.play(SoundEffect::MarketSaleChime);
            }
            sim_core::SimEvent::NewAge { tier_id } => {
                sound.play(SoundEffect::TierUpgrade);
                if !ui.suppress_letters {
                    // The proclamation says it all; the banner need not.
                    ui.status_banner = None;
                    ui.new_ages.push_back(tier_id);
                }
            }
            sim_core::SimEvent::FireBell { .. } => {
                sound.play(SoundEffect::FireBell);
            }
            sim_core::SimEvent::FeverNotice { .. } => {
                sound.play(SoundEffect::FeverChime);
            }
            sim_core::SimEvent::PirateNotice { .. } => {
                sound.play(SoundEffect::RaidHorn);
            }
            sim_core::SimEvent::StageRaised { .. } => {
                sound.play(SoundEffect::CathedralBells);
            }
            sim_core::SimEvent::WarOutcome { victory, .. } => {
                sound.play_stinger(victory);
                if victory {
                    // Bring up the terms: tribute or annexation
                    ui.show_diplomacy_panel = true;
                }
            }
        }
    }

    // Battle music while the player's units or buildings are in a fight
    sound.set_combat(game.sim.combat_heat > 0.0 && !game.sim.paused);

    if !game.sim.paused {
        for r in &mut ui.rubble {
            r.age += dt;
        }
        ui.rubble.retain(|r| r.age < 75.0);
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

/// An orange light that flickers over a burning building, lighting the street at night.
#[derive(Component)]
pub struct FireGlow {
    building_id: u32,
    seed: f32,
}

pub fn update_fire_glow(
    mut commands: Commands,
    game: Res<GameSim>,
    mut glow_q: Query<(Entity, &FireGlow, &mut PointLight)>,
    time: Res<Time>,
) {
    let t = time.elapsed_secs();
    let mut lit = std::collections::HashSet::new();
    for (e, glow, mut light) in &mut glow_q {
        let still = game.sim.buildings.iter().any(|b| b.id == glow.building_id && b.burning > 0.0);
        if !still {
            commands.entity(e).despawn();
            continue;
        }
        lit.insert(glow.building_id);
        let s = glow.seed;
        let flicker = 0.72 + 0.16 * (t * 13.0 + s).sin() + 0.12 * (t * 23.7 + s * 1.7).sin();
        light.intensity = 140_000.0 * flicker;
    }
    for b in game.sim.buildings.iter().filter(|b| b.burning > 0.0 && !lit.contains(&b.id)) {
        let t = game.sim.map.get(b.tile_x, b.tile_y);
        if !t.explored {
            continue;
        }
        let (cx, cz) = b.center();
        let y = crate::world_render::tile_surface_y(t.terrain, t.elevation) + 1.4;
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.56, 0.22),
                intensity: 0.0,
                range: 7.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(cx, y, cz),
            FireGlow {
                building_id: b.id,
                seed: b.id as f32 * 1.37,
            },
        ));
    }
}

/// A Fire Watch brigade crew pitched outside a burning building, working a hand-pump and
/// throwing an arcing stream of water onto the flames until the fire is out.
#[derive(Component)]
pub struct FireBrigadeCrew {
    building_id: u32,
}

#[derive(Component)]
pub struct BrigadePumpRocker {
    seed: f32,
    clock: f32,
}

#[derive(Component)]
pub struct BrigadeWaterParcel {
    phase: f32,
    seed: f32,
    clock: f32,
    nozzle: Vec3,
    target: Vec3,
}

pub struct BrigadeKit {
    cube: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    sphere: Handle<Mesh>,
    crimson: Handle<StandardMaterial>,
    dark_oak: Handle<StandardMaterial>,
    brass: Handle<StandardMaterial>,
    trouser: Handle<StandardMaterial>,
    skin: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
    spray: Handle<StandardMaterial>,
}

#[allow(clippy::type_complexity)]
pub fn update_fire_brigades(
    mut commands: Commands,
    game: Res<GameSim>,
    crew_q: Query<(Entity, &FireBrigadeCrew)>,
    mut anim_set: ParamSet<(
        Query<(&mut Transform, &mut BrigadePumpRocker)>,
        Query<(&mut Transform, &mut BrigadeWaterParcel)>,
    )>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut kit: Local<Option<BrigadeKit>>,
    time: Res<Time>,
) {
    let dt = if game.sim.paused { 0.0 } else { time.delta_secs().min(0.1) };
    for (mut tf, mut rocker) in &mut anim_set.p0() {
        rocker.clock += dt;
        let tilt = (rocker.clock * 12.5 + rocker.seed).sin() * 0.38;
        tf.rotation = Quat::from_rotation_x(tilt);
    }
    for (mut tf, mut p) in &mut anim_set.p1() {
        p.clock += dt;
        let u = (p.clock * 2.5 + p.phase).fract();
        let arc = 4.0 * u * (1.0 - u) * 0.78;
        let sway = (u * 10.0 + p.seed + p.clock * 6.0).sin() * 0.035 * u;
        let pos = p.nozzle.lerp(p.target, u) + Vec3::new(sway, arc, 0.0);
        let s = 0.07 + 0.13 * u * u;
        tf.translation = pos;
        tf.scale = Vec3::new(s, s, s * (1.35 - 0.35 * u));
    }

    let mut active = std::collections::HashSet::new();
    for (e, crew) in &crew_q {
        let still = game
            .sim
            .buildings
            .iter()
            .any(|b| b.id == crew.building_id && b.burning > 0.0 && game.sim.fire_cover(b, "fire_watch"));
        if still {
            active.insert(crew.building_id);
        } else {
            commands.entity(e).despawn();
        }
    }

    let fighting: Vec<_> = game
        .sim
        .buildings
        .iter()
        .filter(|b| b.burning > 0.0 && !active.contains(&b.id) && game.sim.fire_cover(b, "fire_watch"))
        .collect();
    if fighting.is_empty() {
        return;
    }

    let k = kit.get_or_insert_with(|| BrigadeKit {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cylinder: meshes.add(Cylinder::new(0.5, 1.0)),
        sphere: meshes.add(Sphere::new(0.5)),
        crimson: materials.add(StandardMaterial {
            base_color: Color::srgb(0.80, 0.20, 0.18),
            perceptual_roughness: 0.75,
            ..default()
        }),
        dark_oak: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.21, 0.13),
            perceptual_roughness: 0.88,
            ..default()
        }),
        brass: materials.add(StandardMaterial {
            base_color: Color::srgb(0.90, 0.74, 0.28),
            metallic: 0.55,
            perceptual_roughness: 0.35,
            ..default()
        }),
        trouser: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.18, 0.22),
            perceptual_roughness: 0.90,
            ..default()
        }),
        skin: materials.add(StandardMaterial {
            base_color: Color::srgb(0.91, 0.76, 0.62),
            perceptual_roughness: 0.85,
            ..default()
        }),
        water: materials.add(StandardMaterial {
            base_color: Color::srgba(0.62, 0.90, 1.0, 0.90),
            emissive: LinearRgba::new(0.55, 1.25, 1.85, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        spray: materials.add(StandardMaterial {
            base_color: Color::srgba(0.88, 0.96, 1.0, 0.72),
            emissive: LinearRgba::new(0.75, 1.10, 1.40, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    });

    for b in fighting {
        let tile = game.sim.map.get(b.tile_x, b.tile_y);
        if !tile.explored {
            continue;
        }
        let (cx, cz) = b.center();
        let ground = crate::world_render::tile_surface_y(tile.terrain, tile.elevation);
        // Pitch the pump crew on the side facing the nearest Fire Watch covering this building
        let watch_pos = game
            .sim
            .buildings
            .iter()
            .filter(|o| {
                o.owner_culture_id.is_none()
                    && !o.paused
                    && game
                        .sim
                        .registry
                        .buildings
                        .get(&o.def_id)
                        .is_some_and(|d| d.service_tags.iter().any(|t| t == "fire_watch"))
            })
            .map(|o| o.center())
            .min_by(|a, c| {
                let da = (a.0 - cx).powi(2) + (a.1 - cz).powi(2);
                let dc = (c.0 - cx).powi(2) + (c.1 - cz).powi(2);
                da.total_cmp(&dc)
            })
            .unwrap_or((cx, cz + 3.0));
        let away = Vec2::new(watch_pos.0 - cx, watch_pos.1 - cz).try_normalize().unwrap_or(Vec2::Y);
        let stand_dist = (b.width.max(b.height) as f32) * 0.5 + 0.55;
        let crew_pos = Vec3::new(cx + away.x * stand_dist, ground, cz + away.y * stand_dist);
        // Local +Z aims straight at the burning building
        let yaw = (-away.x).atan2(-away.y);
        let seed = b.id as f32 * 0.91;

        commands
            .spawn((
                Transform::from_translation(crew_pos).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
                FireBrigadeCrew { building_id: b.id },
            ))
            .with_children(|p| {
                // Red hand-pump engine rolled up to the street
                let px = -0.22_f32;
                let pz = -0.06_f32;
                p.spawn((
                    Mesh3d(k.cube.clone()),
                    MeshMaterial3d(k.crimson.clone()),
                    Transform::from_xyz(px, 0.24, pz).with_scale(Vec3::new(0.28, 0.18, 0.44)),
                ));
                p.spawn((
                    Mesh3d(k.cylinder.clone()),
                    MeshMaterial3d(k.brass.clone()),
                    Transform::from_xyz(px, 0.40, pz).with_scale(Vec3::new(0.11, 0.20, 0.11)),
                ));
                for side in [-1.0_f32, 1.0] {
                    p.spawn((
                        Mesh3d(k.cylinder.clone()),
                        MeshMaterial3d(k.dark_oak.clone()),
                        Transform::from_xyz(px + side * 0.16, 0.16, pz)
                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.26, 0.04, 0.26)),
                    ));
                }
                // Pumping rocker arm worked rapidly up and down
                p.spawn((
                    Transform::from_xyz(px, 0.51, pz),
                    Visibility::default(),
                    BrigadePumpRocker { seed, clock: 0.0 },
                ))
                .with_children(|r| {
                    r.spawn((
                        Mesh3d(k.cube.clone()),
                        MeshMaterial3d(k.dark_oak.clone()),
                        Transform::from_scale(Vec3::new(0.04, 0.04, 0.46)),
                    ));
                });

                // Two firefighters in crimson brigade coats & brass helmets (pumper + hoseman)
                for (fx, fz, holding_nozzle) in [(px, pz - 0.34, false), (0.18, 0.10, true)] {
                    for lx in [-0.055_f32, 0.055] {
                        p.spawn((
                            Mesh3d(k.cube.clone()),
                            MeshMaterial3d(k.trouser.clone()),
                            Transform::from_xyz(fx + lx, 0.11, fz).with_scale(Vec3::new(0.07, 0.22, 0.08)),
                        ));
                    }
                    p.spawn((
                        Mesh3d(k.cube.clone()),
                        MeshMaterial3d(k.crimson.clone()),
                        Transform::from_xyz(fx, 0.33, fz).with_scale(Vec3::new(0.21, 0.24, 0.14)),
                    ));
                    p.spawn((
                        Mesh3d(k.cube.clone()),
                        MeshMaterial3d(k.skin.clone()),
                        Transform::from_xyz(fx, 0.51, fz).with_scale(Vec3::splat(0.135)),
                    ));
                    // Dark leather fire helmet with brass comb
                    p.spawn((
                        Mesh3d(k.sphere.clone()),
                        MeshMaterial3d(k.trouser.clone()),
                        Transform::from_xyz(fx, 0.57, fz).with_scale(Vec3::new(0.17, 0.11, 0.19)),
                    ));
                    p.spawn((
                        Mesh3d(k.cube.clone()),
                        MeshMaterial3d(k.brass.clone()),
                        Transform::from_xyz(fx, 0.62, fz).with_scale(Vec3::new(0.03, 0.05, 0.15)),
                    ));
                    if holding_nozzle {
                        // Canvas hose from pump to brass playpipe nozzle aimed at the roof
                        p.spawn((
                            Mesh3d(k.cube.clone()),
                            MeshMaterial3d(k.dark_oak.clone()),
                            Transform::from_xyz(0.0, 0.26, 0.02)
                                .with_rotation(Quat::from_rotation_y(0.95))
                                .with_scale(Vec3::new(0.04, 0.04, 0.44)),
                        ));
                        p.spawn((
                            Mesh3d(k.cylinder.clone()),
                            MeshMaterial3d(k.brass.clone()),
                            Transform::from_xyz(fx, 0.43, fz + 0.19)
                                .with_rotation(Quat::from_rotation_x(0.95))
                                .with_scale(Vec3::new(0.05, 0.32, 0.05)),
                        ));
                    }
                }

                // Arcing stream of water parcels from nozzle into the burning roof
                let nozzle = Vec3::new(0.18, 0.52, 0.32);
                let target = Vec3::new(0.0, 1.10, stand_dist * 0.88);
                let n = 14;
                for i in 0..n {
                    let mat = if i % 3 == 0 { k.spray.clone() } else { k.water.clone() };
                    p.spawn((
                        Mesh3d(k.sphere.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_translation(nozzle).with_scale(Vec3::splat(0.09)),
                        NotShadowCaster,
                        BrigadeWaterParcel {
                            phase: i as f32 / n as f32,
                            seed: seed + i as f32 * 0.37,
                            clock: 0.0,
                            nozzle,
                            target,
                        },
                    ));
                }
            });
    }
}

/// The yellow flag a household flies by its door while it is down with fever.
#[derive(Component)]
pub struct FeverFlag {
    building_id: u32,
}

/// The cloth of a fever flag, which stirs in the wind.
#[derive(Component)]
pub struct FeverFlagCloth {
    seed: f32,
}

pub fn update_fever_flags(
    mut commands: Commands,
    game: Res<GameSim>,
    flag_q: Query<(Entity, &FeverFlag)>,
    mut cloth_q: Query<(&mut Transform, &FeverFlagCloth)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut kit: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>, Handle<StandardMaterial>)>>,
    time: Res<Time>,
) {
    let t = time.elapsed_secs();
    for (mut tf, cloth) in &mut cloth_q {
        let sway = (t * 2.3 + cloth.seed).sin() * 0.22 + (t * 5.1 + cloth.seed * 1.9).sin() * 0.07;
        tf.rotation = Quat::from_rotation_y(sway);
    }
    let mut flying = std::collections::HashSet::new();
    for (e, flag) in &flag_q {
        let still = game.sim.buildings.iter().any(|b| b.id == flag.building_id && b.fever > 0.0);
        if still {
            flying.insert(flag.building_id);
        } else {
            commands.entity(e).despawn();
        }
    }
    let sick: Vec<_> = game.sim.buildings.iter().filter(|b| b.fever > 0.0 && !flying.contains(&b.id)).collect();
    if sick.is_empty() {
        return;
    }
    let (cube, pole_mat, cloth_mat) = kit
        .get_or_insert_with(|| {
            (
                meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.30, 0.22, 0.15),
                    perceptual_roughness: 0.9,
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.96, 0.82, 0.22),
                    emissive: LinearRgba::rgb(0.10, 0.08, 0.01),
                    perceptual_roughness: 0.8,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                }),
            )
        })
        .clone();
    for b in sick {
        let tile = game.sim.map.get(b.tile_x, b.tile_y);
        if !tile.explored {
            continue;
        }
        let ground = crate::world_render::tile_surface_y(tile.terrain, tile.elevation);
        // By the front corner of the plot, clear of the walls
        let x = b.tile_x as f32 + b.width as f32 - 0.18;
        let z = b.tile_y as f32 + b.height as f32 - 0.18;
        commands
            .spawn((
                Transform::from_xyz(x, ground, z),
                Visibility::default(),
                FeverFlag { building_id: b.id },
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(pole_mat.clone()),
                    Transform::from_xyz(0.0, 1.05, 0.0).with_scale(Vec3::new(0.07, 2.1, 0.07)),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(pole_mat.clone()),
                    Transform::from_xyz(0.0, 2.12, 0.0).with_scale(Vec3::new(0.10, 0.06, 0.10)),
                ));
                // The cloth hangs from the pole's top and turns about it
                p.spawn((
                    Transform::from_xyz(0.0, 1.80, 0.0),
                    Visibility::default(),
                    FeverFlagCloth { seed: b.id as f32 * 0.71 },
                ))
                .with_children(|c| {
                    c.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(cloth_mat.clone()),
                        Transform::from_xyz(0.37, 0.0, 0.0).with_scale(Vec3::new(0.70, 0.50, 0.025)),
                    ));
                });
            });
    }
}

pub fn spin_rotors(mut rotor_q: Query<(&mut Transform, &RotorSpin)>, time: Res<Time>) {
    let dt = time.delta_secs();
    for (mut tf, rot) in &mut rotor_q {
        tf.rotate_y(rot.speed * dt);
    }
}
