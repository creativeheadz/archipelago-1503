//! A feast in the world: garlands and lanterns round the Marketplace, dancers about a maypole on
//! the nearest open ground, paper streamers by day and fireworks by night, and for the Regatta
//! small boats racing round a buoy off the shore.

use crate::state::{CameraRig, GameSim, UiState};
use crate::world_render::tile_surface_y;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use sim_core::{BuildingEntity, FeastKind, Simulation};
use std::f32::consts::TAU;

/// Everything put up for one feast; it all comes down together.
#[derive(Component)]
pub struct FeastDecor;

/// Something that goes round in a ring: a dancer about the maypole, or a racing boat.
#[derive(Component)]
pub struct Circling {
    centre: Vec3,
    radius: Vec2,
    /// Turns a second.
    pace: f32,
    phase: f32,
    kind: Mover,
}

#[derive(Clone, Copy, PartialEq)]
enum Mover {
    Dancer,
    Boat,
}

#[derive(Component)]
pub struct Pennant {
    seed: f32,
    rest: Quat,
}

#[derive(Component)]
pub struct FeastLamp {
    seed: f32,
}

/// A scrap of paper or a spark of a firework.
#[derive(Component)]
pub struct Spark {
    vel: Vec3,
    age: f32,
    life: f32,
    size: f32,
    paper: bool,
}

const COLOURS: [[f32; 3]; 6] = [
    [0.82, 0.24, 0.20],
    [0.93, 0.72, 0.24],
    [0.22, 0.52, 0.62],
    [0.95, 0.91, 0.80],
    [0.36, 0.58, 0.30],
    [0.60, 0.34, 0.58],
];

pub struct FeastKit {
    cube: Handle<Mesh>,
    sphere: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    pennant: Handle<Mesh>,
    sail: Handle<Mesh>,
    cloth: Vec<Handle<StandardMaterial>>,
    glow: Vec<Handle<StandardMaterial>>,
    lantern: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    pale: Handle<StandardMaterial>,
    skin: Handle<StandardMaterial>,
}

impl FeastKit {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut plain = |c: [f32; 3], both_sides: bool| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(c[0], c[1], c[2]),
                perceptual_roughness: 0.85,
                double_sided: both_sides,
                cull_mode: if both_sides { None } else { Some(bevy::render::render_resource::Face::Back) },
                ..default()
            })
        };
        let cloth = COLOURS.iter().map(|c| plain(*c, true)).collect();
        let wood = plain([0.36, 0.25, 0.16], false);
        let pale = plain([0.93, 0.89, 0.79], false);
        let skin = plain([0.91, 0.76, 0.62], false);
        let glow = COLOURS
            .iter()
            .map(|c| {
                materials.add(StandardMaterial {
                    // Deepened first: a bright pale colour comes out white on the screen.
                    base_color: Color::LinearRgba(LinearRgba::rgb(c[0].powi(3) * 3.2, c[1].powi(3) * 3.2, c[2].powi(3) * 3.2)),
                    unlit: true,
                    fog_enabled: false,
                    ..default()
                })
            })
            .collect();
        let lantern = materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.58, 0.22),
            emissive: LinearRgba::rgb(0.95, 0.42, 0.08),
            ..default()
        });
        Self {
            cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
            sphere: meshes.add(Sphere::new(0.5)),
            cylinder: meshes.add(Cylinder::new(0.5, 1.0)),
            pennant: meshes.add(Triangle2d::new(Vec2::new(-0.5, 0.0), Vec2::new(0.0, -1.0), Vec2::new(0.5, 0.0))),
            sail: meshes.add(Triangle2d::new(Vec2::new(0.0, 0.0), Vec2::new(0.7, 0.05), Vec2::new(0.0, 1.0))),
            cloth,
            glow,
            lantern,
            wood,
            pale,
            skin,
        }
    }
}

/// The realm's own explored Marketplaces, the one nearest `from` first.
pub(crate) fn squares(sim: &Simulation, from: Vec3) -> Vec<&BuildingEntity> {
    let mut all: Vec<&BuildingEntity> = sim
        .buildings
        .iter()
        .filter(|b| b.owner_culture_id.is_none() && b.def_id == "marketplace" && sim.map.get(b.tile_x, b.tile_y).explored)
        .collect();
    let far = |b: &BuildingEntity| {
        let (x, z) = b.center();
        (x - from.x).powi(2) + (z - from.z).powi(2)
    };
    all.sort_by(|a, b| far(a).total_cmp(&far(b)));
    all
}

/// The nearest square of open, level tiles to a point, by its centre: `wet` asks for sea, otherwise
/// for land without a building.
pub(crate) fn open_ground(sim: &Simulation, from: (f32, f32), size: i32, reach: i32, wet: bool) -> Option<(f32, f32)> {
    let (w, h) = (sim.map.width as i32, sim.map.height as i32);
    let mut best: Option<(f32, (f32, f32))> = None;
    for ty in (from.1 as i32 - reach).max(1)..(from.1 as i32 + reach).min(h - size - 1) {
        for tx in (from.0 as i32 - reach).max(1)..(from.0 as i32 + reach).min(w - size - 1) {
            let mut low = f32::MAX;
            let mut high = f32::MIN;
            let fits = (0..size * size).all(|i| {
                let t = sim.map.get((tx + i % size) as u16, (ty + i / size) as u16);
                let y = tile_surface_y(t.terrain, t.elevation);
                low = low.min(y);
                high = high.max(y);
                let ground = matches!(t.terrain, sim_core::TerrainKind::Grass | sim_core::TerrainKind::Sand);
                t.explored && if wet { t.terrain.is_water() } else { ground && t.building_id.is_none() }
            });
            if !fits || (!wet && high - low > 0.12) {
                continue;
            }
            let c = (tx as f32 + size as f32 * 0.5, ty as f32 + size as f32 * 0.5);
            // Nobody races through ships at anchor.
            let clear = size as f32 * 0.5 + 0.8;
            if wet && sim.units.iter().any(|u| (u.x - c.0).abs() < clear && (u.y - c.1).abs() < clear) {
                continue;
            }
            let d = (c.0 - from.0).powi(2) + (c.1 - from.1).powi(2);
            if best.is_none_or(|(b, _)| d < b) {
                best = Some((d, c));
            }
        }
    }
    best.map(|(_, c)| c)
}

fn is_dark(phase: f32) -> bool {
    matches!(crate::sky::phase_name(phase), "Night" | "Dusk")
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_feast(
    mut commands: Commands,
    game: Res<GameSim>,
    ui: Res<UiState>,
    rig: Res<CameraRig>,
    decor_q: Query<Entity, With<FeastDecor>>,
    mut moving: ParamSet<(
        Query<(&mut Transform, &Circling)>,
        Query<(&mut Transform, &Pennant)>,
        Query<(Entity, &mut Transform, &mut Spark)>,
    )>,
    mut lamps: Query<(&mut PointLight, &FeastLamp)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut kit: Local<Option<FeastKit>>,
    // The feast that is up (realm and number), the clock it runs by, and when to throw the next lot.
    mut up: Local<Option<(u64, u32)>>,
    mut clock: Local<(f32, f32, u32)>,
    time: Res<Time>,
) {
    let on = game.sim.feast_on();
    let wanted = on.map(|_| (game.sim.seed, game.sim.feast.held));
    if *up != wanted {
        for e in &decor_q {
            commands.entity(e).despawn();
        }
        *up = wanted;
        if let Some(kind) = on {
            let kit = kit.get_or_insert_with(|| FeastKit::new(&mut meshes, &mut materials));
            for (i, b) in squares(&game.sim, rig.focus).into_iter().take(6).enumerate() {
                dress_square(&mut commands, kit, &game.sim, b);
                // The dancing is at the square the player is looking at.
                if i == 0 {
                    // On the green if there is one, in the street if not; a tight town dances in a
                    // smaller ring.
                    let floor = [3, 2].iter().find_map(|n| Some((*n, open_ground(&game.sim, b.center(), *n, 7, false)?)));
                    if let Some((n, c)) = floor {
                        raise_maypole(&mut commands, kit, &game.sim, c, n as f32 * 0.37);
                    }
                    if kind == FeastKind::Regatta {
                        if let Some(c) = open_ground(&game.sim, b.center(), 6, 24, true) {
                            start_race(&mut commands, kit, c);
                        }
                    }
                }
            }
        }
        return;
    }
    let Some(_) = on else { return };
    let Some(kit) = kit.as_ref() else { return };
    let dt = if game.sim.paused || ui.menu_open() { 0.0 } else { time.delta_secs().min(0.1) };
    clock.0 += dt;
    let t = clock.0;

    for (mut tf, c) in &mut moving.p0() {
        let a = (t * c.pace + c.phase) * TAU;
        let at = |a: f32| c.centre + Vec3::new(a.cos() * c.radius.x, 0.0, a.sin() * c.radius.y);
        let (here, ahead) = (at(a), at(a + 0.05));
        tf.translation = here;
        tf.rotation = Quat::from_rotation_y((ahead.x - here.x).atan2(ahead.z - here.z));
        match c.kind {
            Mover::Dancer => tf.translation.y += (t * 7.0 + c.phase * TAU).sin().abs() * 0.10,
            Mover::Boat => {
                tf.translation.y += (t * 2.1 + c.phase * 9.0).sin() * 0.03;
                tf.rotation *= Quat::from_rotation_z(0.10 + (t * 1.3 + c.phase * 5.0).sin() * 0.07);
            }
        }
    }
    for (mut tf, p) in &mut moving.p1() {
        tf.rotation = p.rest * Quat::from_rotation_x((t * 3.1 + p.seed).sin() * 0.30);
    }
    let dark = is_dark(ui.day_phase);
    for (mut light, lamp) in &mut lamps {
        let flicker = 0.9 + 0.1 * (t * 9.0 + lamp.seed).sin();
        light.intensity = if dark { 420_000.0 * flicker } else { 0.0 };
    }
    for (e, mut tf, mut s) in &mut moving.p2() {
        s.age += dt;
        if s.age >= s.life {
            commands.entity(e).despawn();
            continue;
        }
        let left = 1.0 - s.age / s.life;
        if s.paper {
            s.vel.y = (s.vel.y - 2.4 * dt).max(-0.55);
            let still = 1.0 - 0.9 * dt;
            s.vel.x *= still;
            s.vel.z *= still;
            tf.rotate_local_x(6.0 * dt);
            tf.rotate_local_z(4.0 * dt);
            tf.scale = Vec3::new(s.size, 0.012, s.size * 1.6) * left.min(0.25) * 4.0;
        } else {
            s.vel *= 1.0 - 1.1 * dt;
            s.vel.y -= 1.1 * dt;
            tf.scale = Vec3::splat(s.size * left.sqrt());
        }
        let step = s.vel * dt;
        tf.translation += step;
    }

    clock.1 -= dt;
    if clock.1 > 0.0 || dt <= 0.0 {
        return;
    }
    clock.2 = clock.2.wrapping_add(1);
    let shot = clock.2;
    let markets = squares(&game.sim, rig.focus);
    let Some(b) = markets.get(shot as usize % markets.len().clamp(1, 2)) else { return };
    let (cx, cz) = b.center();
    let tile = game.sim.map.get(b.tile_x, b.tile_y);
    let ground = tile_surface_y(tile.terrain, tile.elevation);
    // A cheap scatter, the same on every machine.
    let toss = |i: u32, salt: u32| {
        let x = (i.wrapping_mul(0x9E37_79B9) ^ shot.wrapping_mul(0x85EB_CA6B) ^ salt.wrapping_mul(0xC2B2_AE35)).wrapping_mul(0x27D4_EB2F);
        (x >> 8) as f32 / (1u32 << 24) as f32
    };
    if dark {
        clock.1 = 0.75;
        let at = Vec3::new(cx + (toss(0, 1) - 0.5) * 6.0, ground + 3.4 + toss(0, 2) * 1.4, cz + (toss(0, 3) - 0.5) * 6.0);
        let mat = &kit.glow[(toss(0, 4) * 5.99) as usize];
        let n = 64;
        for i in 0..n {
            // Even over the sphere
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
            let a = i as f32 * 2.399_963;
            let r = (1.0 - y * y).sqrt();
            commands.spawn((
                Mesh3d(kit.sphere.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(at).with_scale(Vec3::splat(0.01)),
                NotShadowCaster,
                Spark {
                    vel: Vec3::new(a.cos() * r, y, a.sin() * r) * (2.3 + toss(i, 5) * 0.4),
                    age: 0.0,
                    life: 1.5 + toss(i, 6) * 0.5,
                    size: 0.10,
                    paper: false,
                },
                FeastDecor,
            ));
        }
    } else {
        clock.1 = 0.55;
        for i in 0..16 {
            let a = toss(i, 1) * TAU;
            let out = 0.7 + toss(i, 2) * 1.3;
            commands.spawn((
                Mesh3d(kit.cube.clone()),
                MeshMaterial3d(kit.cloth[(toss(i, 3) * 5.99) as usize].clone()),
                Transform::from_xyz(cx, ground + 2.3, cz).with_scale(Vec3::splat(0.01)),
                NotShadowCaster,
                Spark {
                    vel: Vec3::new(a.cos() * out, 2.2 + toss(i, 4) * 1.1, a.sin() * out),
                    age: 0.0,
                    life: 4.2 + toss(i, 5) * 1.4,
                    size: 0.08,
                    paper: true,
                },
                FeastDecor,
            ));
        }
    }
}

/// Four poles at the corners of the square, garlands of pennants between them and a lantern on each.
fn dress_square(commands: &mut Commands, kit: &FeastKit, sim: &Simulation, b: &BuildingEntity) {
    const TOP: f32 = 2.05;
    let (cx, cz) = b.center();
    let tile = sim.map.get(b.tile_x, b.tile_y);
    let ground = tile_surface_y(tile.terrain, tile.elevation);
    let (hx, hz) = (b.width as f32 * 0.5 - 0.10, b.height as f32 * 0.5 - 0.10);
    let corners = [(-hx, -hz), (hx, -hz), (hx, hz), (-hx, hz)];
    commands
        .spawn((Transform::from_xyz(cx, ground, cz), Visibility::default(), FeastDecor))
        .with_children(|p| {
            for (i, (x, z)) in corners.iter().enumerate() {
                p.spawn((
                    Mesh3d(kit.cylinder.clone()),
                    MeshMaterial3d(kit.pale.clone()),
                    Transform::from_xyz(*x, TOP * 0.5, *z).with_scale(Vec3::new(0.09, TOP, 0.09)),
                ));
                for band in 0..3 {
                    p.spawn((
                        Mesh3d(kit.cylinder.clone()),
                        MeshMaterial3d(kit.cloth[i % kit.cloth.len()].clone()),
                        Transform::from_xyz(*x, 0.45 + band as f32 * 0.55, *z).with_scale(Vec3::new(0.105, 0.20, 0.105)),
                    ));
                }
                p.spawn((
                    Mesh3d(kit.sphere.clone()),
                    MeshMaterial3d(kit.lantern.clone()),
                    Transform::from_xyz(*x, TOP + 0.09, *z).with_scale(Vec3::new(0.19, 0.23, 0.19)),
                    NotShadowCaster,
                ));
                // One garland to the next corner and one to the opposite one, over the square
                let next = corners[(i + 1) % 4];
                hang_garland(p, kit, Vec3::new(*x, TOP, *z), Vec3::new(next.0, TOP, next.1), 0.42, i as f32);
            }
            p.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.76, 0.42),
                    intensity: 0.0,
                    range: 9.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, TOP + 0.4, hz * 0.6),
                FeastLamp { seed: b.id as f32 },
            ));
        });
}

/// Pennants along a sagging line from one point to another.
fn hang_garland(p: &mut ChildSpawnerCommands, kit: &FeastKit, from: Vec3, to: Vec3, sag: f32, seed: f32) {
    let along = to - from;
    let n = ((along.length() / 0.26) as usize).max(4);
    let turn = Quat::from_rotation_y((-along.z).atan2(along.x));
    let at = |u: f32| from + along * u - Vec3::Y * (4.0 * u * (1.0 - u) * sag);
    for i in 0..n {
        let (a, b) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
        let mid = (a + b) * 0.5;
        let slope = Quat::from_rotation_z((b.y - a.y).atan2(Vec2::new(b.x - a.x, b.z - a.z).length()));
        p.spawn((
            Mesh3d(kit.cube.clone()),
            MeshMaterial3d(kit.wood.clone()),
            Transform::from_translation(mid)
                .with_rotation(turn * slope)
                .with_scale(Vec3::new((b - a).length(), 0.018, 0.018)),
            NotShadowCaster,
        ));
        let colour = (i + seed as usize * 2) % kit.cloth.len();
        p.spawn((
            Mesh3d(kit.pennant.clone()),
            MeshMaterial3d(kit.cloth[colour].clone()),
            Transform::from_translation(mid).with_rotation(turn).with_scale(Vec3::new(0.20, 0.26, 1.0)),
            Pennant { seed: seed * 3.0 + i as f32 * 0.8, rest: turn },
        ));
    }
}

/// A maypole with ribbons, and eight people dancing round it.
fn raise_maypole(commands: &mut Commands, kit: &FeastKit, sim: &Simulation, (x, z): (f32, f32), ring: f32) {
    let tile = sim.map.get(x as u16, z as u16);
    let centre = Vec3::new(x, tile_surface_y(tile.terrain, tile.elevation), z);
    const H: f32 = 2.6;
    commands
        .spawn((Transform::from_translation(centre), Visibility::default(), FeastDecor))
        .with_children(|p| {
            p.spawn((
                Mesh3d(kit.cylinder.clone()),
                MeshMaterial3d(kit.pale.clone()),
                Transform::from_xyz(0.0, H * 0.5, 0.0).with_scale(Vec3::new(0.10, H, 0.10)),
            ));
            p.spawn((
                Mesh3d(kit.sphere.clone()),
                MeshMaterial3d(kit.cloth[1].clone()),
                Transform::from_xyz(0.0, H + 0.08, 0.0).with_scale(Vec3::splat(0.22)),
            ));
            p.spawn((
                Mesh3d(kit.cylinder.clone()),
                MeshMaterial3d(kit.cloth[4].clone()),
                Transform::from_xyz(0.0, H - 0.22, 0.0).with_scale(Vec3::new(0.52, 0.09, 0.52)),
            ));
        });
    let dancers = if ring > 0.9 { 8 } else { 6 };
    for i in 0..dancers {
        let phase = i as f32 / dancers as f32;
        commands
            .spawn((
                Transform::from_translation(centre),
                Visibility::default(),
                Circling { centre, radius: Vec2::splat(ring), pace: 0.13, phase, kind: Mover::Dancer },
                FeastDecor,
            ))
            .with_children(|p| dancer(p, kit, i, H, ring));
    }
}

/// One dancer, facing along +Z with the maypole to the side, and the ribbon they hold.
fn dancer(p: &mut ChildSpawnerCommands, kit: &FeastKit, i: usize, pole: f32, ring: f32) {
    let coat = kit.cloth[i % kit.cloth.len()].clone();
    let part = |p: &mut ChildSpawnerCommands, mat: &Handle<StandardMaterial>, at: Vec3, size: Vec3| {
        p.spawn((
            Mesh3d(kit.cube.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(at).with_scale(size),
        ));
    };
    if i % 2 == 0 {
        // A wide skirt
        part(p, &coat, Vec3::new(0.0, 0.14, 0.0), Vec3::new(0.27, 0.22, 0.27));
    } else {
        for x in [-0.05_f32, 0.05] {
            part(p, &kit.wood, Vec3::new(x, 0.11, 0.0), Vec3::new(0.07, 0.22, 0.08));
        }
    }
    part(p, &coat, Vec3::new(0.0, 0.34, 0.0), Vec3::new(0.20, 0.22, 0.14));
    part(p, &kit.skin, Vec3::new(0.0, 0.52, 0.0), Vec3::splat(0.14));
    part(p, &kit.wood, Vec3::new(0.0, 0.60, -0.015), Vec3::new(0.16, 0.05, 0.17));
    // The ring turns so that the pole is on the dancer's right (-X); that arm is raised.
    let hand = Vec3::new(-0.20, 0.52, 0.0);
    p.spawn((
        Mesh3d(kit.cube.clone()),
        MeshMaterial3d(coat.clone()),
        Transform::from_xyz(-0.14, 0.45, 0.0)
            .with_rotation(Quat::from_rotation_z(0.8))
            .with_scale(Vec3::new(0.05, 0.20, 0.05)),
    ));
    let top = Vec3::new(-ring + 0.04, pole - 0.24, 0.0);
    let ribbon = top - hand;
    p.spawn((
        Mesh3d(kit.cube.clone()),
        MeshMaterial3d(kit.cloth[(i + 1) % kit.cloth.len()].clone()),
        Transform::from_translation((hand + top) * 0.5)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, ribbon.normalize()))
            .with_scale(Vec3::new(0.012, ribbon.length(), 0.05)),
        NotShadowCaster,
    ));
}

/// Five small boats racing round a buoy.
fn start_race(commands: &mut Commands, kit: &FeastKit, (x, z): (f32, f32)) {
    let centre = Vec3::new(x, tile_surface_y(sim_core::TerrainKind::Water, 0.0) + 0.16, z);
    commands
        .spawn((Transform::from_translation(centre), Visibility::default(), FeastDecor))
        .with_children(|p| {
            p.spawn((
                Mesh3d(kit.sphere.clone()),
                MeshMaterial3d(kit.cloth[0].clone()),
                Transform::from_scale(Vec3::splat(0.42)),
            ));
            p.spawn((
                Mesh3d(kit.cylinder.clone()),
                MeshMaterial3d(kit.wood.clone()),
                Transform::from_xyz(0.0, 0.55, 0.0).with_scale(Vec3::new(0.05, 0.9, 0.05)),
            ));
            p.spawn((
                Mesh3d(kit.pennant.clone()),
                MeshMaterial3d(kit.cloth[1].clone()),
                Transform::from_xyz(0.0, 0.84, 0.0)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.3, 0.42, 1.0)),
            ));
        });
    for i in 0..5 {
        let lane = 1.7 + (i % 3) as f32 * 0.42;
        commands
            .spawn((
                Transform::from_translation(centre),
                Visibility::default(),
                Circling {
                    centre,
                    radius: Vec2::new(lane + 0.3, lane),
                    pace: 0.052 - (i % 3) as f32 * 0.004,
                    phase: i as f32 * 0.17,
                    kind: Mover::Boat,
                },
                FeastDecor,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(kit.sphere.clone()),
                    MeshMaterial3d(kit.wood.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.30, 0.26, 0.92)),
                ));
                p.spawn((
                    Mesh3d(kit.cube.clone()),
                    MeshMaterial3d(kit.pale.clone()),
                    Transform::from_xyz(0.0, 0.10, -0.02).with_scale(Vec3::new(0.20, 0.03, 0.60)),
                ));
                p.spawn((
                    Mesh3d(kit.cylinder.clone()),
                    MeshMaterial3d(kit.pale.clone()),
                    Transform::from_xyz(0.0, 0.60, 0.06).with_scale(Vec3::new(0.035, 1.05, 0.035)),
                ));
                // Mainsail aft of the mast, jib before it
                let across = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
                p.spawn((
                    Mesh3d(kit.sail.clone()),
                    MeshMaterial3d(kit.cloth[i].clone()),
                    Transform::from_xyz(0.0, 0.18, 0.04).with_rotation(across).with_scale(Vec3::new(0.72, 0.90, 1.0)),
                ));
                p.spawn((
                    Mesh3d(kit.sail.clone()),
                    MeshMaterial3d(kit.cloth[3].clone()),
                    Transform::from_xyz(0.0, 0.18, 0.10)
                        .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2))
                        .with_scale(Vec3::new(0.48, 0.72, 1.0)),
                ));
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_realm_has_a_green_for_the_maypole_and_water_for_the_race() {
        let packs = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        let sim = Simulation::new(packs, None, 1503, true).unwrap();
        let square = squares(&sim, Vec3::ZERO)[0].center();
        let green = open_ground(&sim, square, 3, 7, false).expect("open ground by the square");
        let t = sim.map.get(green.0 as u16, green.1 as u16);
        assert!(t.building_id.is_none() && !t.terrain.is_water());
        let race = open_ground(&sim, square, 6, 24, true).expect("open water in reach");
        assert!(sim.map.get(race.0 as u16, race.1 as u16).terrain.is_water());
    }
}
