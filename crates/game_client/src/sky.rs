//! The sky over the isles. The light, the haze on the horizon and the colour of the sea follow
//! the weather: grey and close in rain, dark with lightning in a storm, warm and hazy in a
//! drought. Rain is drawn as thin falling streaks around the part of the map in view.
//!
//! In plain terms, the scene has three lights: the sun (one directional light that casts the
//! shadows), the ambient light (a soft fill from every side, so shadows are never black) and
//! the clear colour (the sky behind everything). A "look" is one set of values for all three,
//! plus the distance fog and the sea's tint; the sky blends between looks a little each frame.

use bevy::light::NotShadowCaster;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use sim_core::WeatherKind;

use crate::sound::{SoundEffect, SoundSystem};
use crate::state::{AssetBank, CameraRig, GameSim};

/// Streaks in the pool; a storm shows them all, light rain fewer.
pub const RAIN_DROPS: usize = 760;

/// Marks the sun, so the sky can dim and warm it.
#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct RainDrop {
    resting: bool,
}

#[derive(Resource)]
pub struct SkyState {
    /// How wet, stormy and dry the sky looks now, each 0 to 1; they ease towards the weather.
    pub wet: f32,
    pub storm: f32,
    pub dry: f32,
    /// A lightning flash, 1 at the strike and fading fast.
    pub flash: f32,
    next_flash: f32,
    thunder_in: Option<f32>,
    rng: u32,
    pool_spawned: bool,
}

impl Default for SkyState {
    fn default() -> Self {
        Self {
            wet: 0.0,
            storm: 0.0,
            dry: 0.0,
            flash: 0.0,
            next_flash: 2.0,
            thunder_in: None,
            rng: 0x9E37_79B9,
            pool_spawned: false,
        }
    }
}

impl SkyState {
    fn rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    /// No lightning for this long (the showcase holds it off while it takes a picture).
    pub fn hold_lightning(&mut self, secs: f32) {
        self.flash = 0.0;
        self.next_flash = secs;
        self.thunder_in = None;
    }

    /// Jumps straight to the look of this weather (the showcase uses it for its pictures).
    pub fn settle_on(&mut self, kind: WeatherKind) {
        let (wet, storm, dry) = targets(kind);
        self.wet = wet;
        self.storm = storm;
        self.dry = dry;
    }
}

fn targets(kind: WeatherKind) -> (f32, f32, f32) {
    match kind {
        WeatherKind::Fair => (0.0, 0.0, 0.0),
        WeatherKind::Rain => (0.65, 0.0, 0.0),
        WeatherKind::Storm => (1.0, 1.0, 0.0),
        WeatherKind::Drought => (0.0, 0.0, 1.0),
    }
}

#[derive(Clone, Copy)]
struct Look {
    clear: Vec3,
    ambient_color: Vec3,
    ambient: f32,
    sun_color: Vec3,
    sun: f32,
    fog_color: Vec3,
    fog_start: f32,
    fog_end: f32,
    sea: Vec4,
}

/// The fair-weather look: the same values `main.rs` sets up at start.
const FAIR: Look = Look {
    clear: Vec3::new(0.46, 0.66, 0.82),
    ambient_color: Vec3::new(0.76, 0.87, 1.0),
    ambient: 520.0,
    sun_color: Vec3::new(1.0, 0.93, 0.80),
    sun: 16500.0,
    fog_color: Vec3::new(0.62, 0.78, 0.88),
    fog_start: 68.0,
    fog_end: 195.0,
    sea: Vec4::new(0.11, 0.44, 0.62, 0.62),
};

const RAIN: Look = Look {
    clear: Vec3::new(0.50, 0.57, 0.64),
    ambient_color: Vec3::new(0.78, 0.84, 0.92),
    ambient: 470.0,
    sun_color: Vec3::new(0.90, 0.92, 0.95),
    sun: 8200.0,
    fog_color: Vec3::new(0.58, 0.64, 0.70),
    fog_start: 40.0,
    fog_end: 150.0,
    sea: Vec4::new(0.12, 0.36, 0.48, 0.66),
};

const STORM: Look = Look {
    clear: Vec3::new(0.25, 0.29, 0.35),
    ambient_color: Vec3::new(0.66, 0.74, 0.90),
    ambient: 400.0,
    sun_color: Vec3::new(0.80, 0.86, 0.98),
    sun: 4200.0,
    fog_color: Vec3::new(0.32, 0.36, 0.42),
    fog_start: 24.0,
    fog_end: 115.0,
    sea: Vec4::new(0.10, 0.24, 0.30, 0.74),
};

const DROUGHT: Look = Look {
    clear: Vec3::new(0.80, 0.74, 0.58),
    ambient_color: Vec3::new(1.0, 0.90, 0.74),
    ambient: 560.0,
    sun_color: Vec3::new(1.0, 0.84, 0.60),
    sun: 19000.0,
    fog_color: Vec3::new(0.86, 0.78, 0.60),
    fog_start: 46.0,
    fog_end: 165.0,
    sea: Vec4::new(0.14, 0.46, 0.56, 0.60),
};

fn mix(a: Look, b: Look, t: f32) -> Look {
    let t = t.clamp(0.0, 1.0);
    Look {
        clear: a.clear.lerp(b.clear, t),
        ambient_color: a.ambient_color.lerp(b.ambient_color, t),
        ambient: a.ambient + (b.ambient - a.ambient) * t,
        sun_color: a.sun_color.lerp(b.sun_color, t),
        sun: a.sun + (b.sun - a.sun) * t,
        fog_color: a.fog_color.lerp(b.fog_color, t),
        fog_start: a.fog_start + (b.fog_start - a.fog_start) * t,
        fog_end: a.fog_end + (b.fog_end - a.fog_end) * t,
        sea: a.sea.lerp(b.sea, t),
    }
}

fn rgb(v: Vec3) -> Color {
    Color::srgb(v.x.clamp(0.0, 1.0), v.y.clamp(0.0, 1.0), v.z.clamp(0.0, 1.0))
}

/// Eases the light, haze and sea towards today's weather, and throws the lightning.
#[allow(clippy::too_many_arguments)]
pub fn update_sky(
    time: Res<Time>,
    game: Res<GameSim>,
    bank: Option<Res<AssetBank>>,
    sound: Res<SoundSystem>,
    mut sky: ResMut<SkyState>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sun_q: Query<&mut DirectionalLight, With<SunLight>>,
    mut fog_q: Query<&mut DistanceFog>,
) {
    let dt = time.delta_secs().min(0.25);
    let kind = game.sim.weather.kind;
    let (wet_t, storm_t, dry_t) = targets(kind);
    let k = 1.0 - (-dt * 0.45).exp();
    sky.wet += (wet_t - sky.wet) * k;
    sky.storm += (storm_t - sky.storm) * k;
    sky.dry += (dry_t - sky.dry) * k;

    // Lightning: a white flash now and then, and the thunder a moment later.
    if sky.storm > 0.6 && !game.sim.paused {
        sky.next_flash -= dt;
        if sky.next_flash <= 0.0 {
            sky.flash = 1.0;
            sky.next_flash = 3.5 + sky.rand() * 6.5;
            sky.thunder_in = Some(0.35 + sky.rand() * 1.4);
        }
    }
    sky.flash *= (-dt * 7.5).exp();
    if let Some(t) = sky.thunder_in.as_mut() {
        *t -= dt;
        if *t <= 0.0 {
            sky.thunder_in = None;
            sound.play(SoundEffect::Thunder);
        }
    }
    sound.set_rain(if game.sim.paused { 0.0 } else { sky.wet * (0.55 + 0.45 * sky.storm) });

    let mut look = FAIR;
    look = mix(look, RAIN, sky.wet * (1.0 - sky.storm));
    look = mix(look, STORM, sky.storm);
    look = mix(look, DROUGHT, sky.dry);
    let f = sky.flash;

    clear.0 = rgb(look.clear + Vec3::new(0.40, 0.42, 0.48) * f);
    ambient.color = rgb(look.ambient_color.lerp(Vec3::ONE, f));
    ambient.brightness = look.ambient + 2400.0 * f;
    for mut sun in &mut sun_q {
        sun.color = rgb(look.sun_color.lerp(Vec3::new(0.92, 0.95, 1.0), f));
        sun.illuminance = look.sun + 9000.0 * f;
    }
    for mut fog in &mut fog_q {
        fog.color = rgb(look.fog_color + Vec3::splat(0.25) * f).with_alpha(1.0);
        fog.falloff = FogFalloff::Linear {
            start: look.fog_start,
            end: look.fog_end,
        };
    }
    if let Some(bank) = bank {
        if let Some(mut sea) = materials.get_mut(&bank.mat_water) {
            let s = look.sea;
            sea.base_color = Color::srgba(s.x, s.y, s.z, s.w);
        }
    }
}

/// Moves the rain streaks: they fall slanted with the wind around the part of the map in view.
#[allow(clippy::too_many_arguments)]
pub fn update_rain(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameSim>,
    rig: Res<CameraRig>,
    mut sky: ResMut<SkyState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drops: Query<(&mut Transform, &mut Visibility, &mut RainDrop)>,
) {
    if !sky.pool_spawned {
        sky.pool_spawned = true;
        let mesh = meshes.add(Cuboid::new(0.020, 0.58, 0.020));
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgba(0.80, 0.86, 0.95, 0.34),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        for _ in 0..RAIN_DROPS {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz(0.0, -50.0, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
                RainDrop { resting: true },
            ));
        }
        return;
    }

    let dt = time.delta_secs().min(0.1);
    let active = ((sky.wet * RAIN_DROPS as f32) as usize).min(RAIN_DROPS);
    if active == 0 && sky.wet < 0.01 {
        for (_, mut vis, mut drop) in &mut drops {
            if !drop.resting {
                *vis = Visibility::Hidden;
                drop.resting = true;
            }
        }
        return;
    }

    // The volume of rain: a box around the focus, nudged towards the camera.
    let toward_cam = Vec3::new(rig.yaw.sin(), 0.0, rig.yaw.cos());
    let centre = rig.focus + toward_cam * rig.distance * 0.25;
    let reach = (rig.distance * 0.75).clamp(10.0, 36.0);
    let cam_y = rig.focus.y + rig.distance * rig.pitch.sin();
    let top = (cam_y - 1.5).clamp(6.0, 22.0);
    let wind = Vec2::new(game.sim.wind_angle_rad.cos(), game.sim.wind_angle_rad.sin())
        * game.sim.wind_strength;
    let push = 2.0 + 6.0 * sky.storm;
    let vel = Vec3::new(wind.x * push, -(15.0 + 5.0 * sky.storm), wind.y * push);
    let tilt = Quat::from_rotation_arc(Vec3::Y, -vel.normalize());
    let k = (rig.distance / 18.0).clamp(1.0, 3.2);
    let scale = Vec3::new(k, 1.0 + (k - 1.0) * 0.5, k);
    let paused = game.sim.paused;

    for (i, (mut tf, mut vis, mut drop)) in drops.iter_mut().enumerate() {
        if i >= active {
            if !drop.resting {
                *vis = Visibility::Hidden;
                drop.resting = true;
            }
            continue;
        }
        let out_of_box = (tf.translation.x - centre.x).abs() > reach * 1.2
            || (tf.translation.z - centre.z).abs() > reach * 1.2;
        if drop.resting || tf.translation.y < 0.0 || out_of_box {
            let fresh = drop.resting || out_of_box;
            let x = centre.x + (sky.rand() * 2.0 - 1.0) * reach;
            let z = centre.z + (sky.rand() * 2.0 - 1.0) * reach;
            let y = if fresh { sky.rand() * top } else { top * (0.75 + sky.rand() * 0.25) };
            tf.translation = Vec3::new(x, y, z);
            drop.resting = false;
            *vis = Visibility::Visible;
        } else if !paused {
            tf.translation += vel * dt;
        }
        tf.rotation = tilt;
        tf.scale = scale;
    }
}
