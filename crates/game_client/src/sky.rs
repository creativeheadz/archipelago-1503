//! The sky over the isles. The light, the haze on the horizon and the colour of the sea follow
//! the time of day (a ten-minute day from morning through the golden afternoon to dusk and a
//! blue night) and the weather on top of it: grey and close in rain, dark with lightning in a
//! storm, warm and hazy in a drought. Rain is drawn as thin falling streaks around the part of
//! the map in view. After dark the windows and lamps glow brighter and the Great Lighthouse
//! sweeps its beams over the sea.
//!
//! In plain terms, the scene has three lights: the sun (one directional light that casts the
//! shadows), the ambient light (a soft fill from every side, so shadows are never black) and
//! the clear colour (the sky behind everything). A "look" is one set of values for all three,
//! plus the distance fog and the sea's tint; the sky blends between looks a little each frame.

use bevy::light::NotShadowCaster;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use sim_core::WeatherKind;

use crate::building_art::MatKind;
use crate::entity_render::EntityVisualMap;
use crate::sound::{SoundEffect, SoundSystem};
use crate::state::{AssetBank, CameraRig, GameSim, UiState};

/// Streaks in the pool; a storm shows them all, light rain fewer.
pub const RAIN_DROPS: usize = 760;

/// Seconds of play (at normal speed) for one whole day and night.
pub const DAY_SECONDS: f32 = 600.0;

/// The golden afternoon: where every game starts, and the time held when the cycle is off.
pub const AFTERNOON: f32 = 0.42;

/// Marks the sun, so the sky can dim and warm it (by night it is the moon).
#[derive(Component)]
pub struct SunLight;

/// A beam of light from the lighthouse lens, shown after dark.
#[derive(Component)]
pub struct LighthouseBeam;

/// A lamp that lights up at night with this many lumens.
#[derive(Component)]
pub struct NightLamp {
    pub lumens: f32,
}

/// The name of the time of day, for the top bar.
pub fn phase_name(t: f32) -> &'static str {
    match t.rem_euclid(1.0) {
        x if x < 0.20 => "Night",
        x if x < 0.30 => "Dawn",
        x if x < 0.40 => "Morning",
        x if x < 0.62 => "Afternoon",
        x if x < 0.72 => "Evening",
        x if x < 0.84 => "Dusk",
        _ => "Night",
    }
}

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
    /// Time of day, 0 to 1 from midnight; it runs with the game clock.
    pub time_of_day: f32,
    /// When set, the sky shows this time and the clock stands still (the showcase uses it).
    pub fixed_time: Option<f32>,
    /// How dark it is, 0 by day and 1 at night: windows, lamps and the lighthouse follow it.
    pub glow: f32,
    applied_glow: f32,
    applied_cache_len: usize,
    rain_mat: Option<Handle<StandardMaterial>>,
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
            time_of_day: AFTERNOON,
            fixed_time: None,
            glow: 0.0,
            applied_glow: -1.0,
            applied_cache_len: 0,
            rain_mat: None,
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

const MORNING: Look = Look {
    clear: Vec3::new(0.72, 0.81, 0.90),
    ambient_color: Vec3::new(0.82, 0.88, 1.0),
    ambient: 480.0,
    sun_color: Vec3::new(1.0, 0.94, 0.84),
    sun: 11000.0,
    fog_color: Vec3::new(0.80, 0.85, 0.90),
    fog_start: 38.0,
    fog_end: 170.0,
    sea: Vec4::new(0.14, 0.46, 0.62, 0.62),
};

const DUSK: Look = Look {
    clear: Vec3::new(0.55, 0.58, 0.77),
    ambient_color: Vec3::new(0.88, 0.76, 0.86),
    ambient: 380.0,
    sun_color: Vec3::new(1.0, 0.72, 0.47),
    sun: 7000.0,
    fog_color: Vec3::new(0.90, 0.70, 0.60),
    fog_start: 40.0,
    fog_end: 160.0,
    sea: Vec4::new(0.16, 0.30, 0.46, 0.66),
};

/// Night stays readable: a deep blue fill and a pale moon, never black.
const NIGHT: Look = Look {
    clear: Vec3::new(0.165, 0.20, 0.31),
    ambient_color: Vec3::new(0.52, 0.62, 0.92),
    ambient: 250.0,
    sun_color: Vec3::new(0.56, 0.65, 0.84),
    sun: 1900.0,
    fog_color: Vec3::new(0.13, 0.17, 0.28),
    fog_start: 50.0,
    fog_end: 175.0,
    sea: Vec4::new(0.05, 0.13, 0.24, 0.72),
};

/// One key of the day: when, its look, the sun's bearing and height (radians), how dark.
struct DayKey {
    t: f32,
    look: Look,
    yaw: f32,
    elev: f32,
    glow: f32,
}

const SUN_YAW: f32 = 0.72;
const SUN_ELEV: f32 = 0.78;
const MOON_YAW: f32 = SUN_YAW + 1.4;

const DAY_KEYS: [DayKey; 8] = [
    DayKey { t: 0.00, look: NIGHT, yaw: MOON_YAW, elev: 0.85, glow: 1.0 },
    DayKey { t: 0.18, look: NIGHT, yaw: MOON_YAW, elev: 0.85, glow: 1.0 },
    DayKey { t: 0.28, look: MORNING, yaw: SUN_YAW - 1.3, elev: 0.30, glow: 0.12 },
    DayKey { t: AFTERNOON, look: FAIR, yaw: SUN_YAW, elev: 0.78, glow: 0.0 },
    DayKey { t: 0.62, look: FAIR, yaw: SUN_YAW + 0.30, elev: 0.62, glow: 0.0 },
    DayKey { t: 0.74, look: DUSK, yaw: SUN_YAW + 0.85, elev: 0.16, glow: 0.55 },
    DayKey { t: 0.84, look: NIGHT, yaw: MOON_YAW, elev: 0.85, glow: 1.0 },
    DayKey { t: 1.00, look: NIGHT, yaw: MOON_YAW, elev: 0.85, glow: 1.0 },
];

/// The look, sun bearing, sun height and darkness at this time of day.
fn day_look(t: f32) -> (Look, f32, f32, f32) {
    let t = t.rem_euclid(1.0);
    for w in DAY_KEYS.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if t >= a.t && t <= b.t {
            let f = if b.t > a.t { (t - a.t) / (b.t - a.t) } else { 0.0 };
            let f = f * f * (3.0 - 2.0 * f);
            return (
                mix(a.look, b.look, f),
                a.yaw + (b.yaw - a.yaw) * f,
                a.elev + (b.elev - a.elev) * f,
                a.glow + (b.glow - a.glow) * f,
            );
        }
    }
    (FAIR, SUN_YAW, 0.78, 0.0)
}

/// Lays a weather look over the time of day. Weather looks are drawn for the afternoon, so each
/// is applied as its change from the fair afternoon: a storm at night is darker than a night.
fn with_weather(day: Look, weather: Look, amount: f32) -> Look {
    let a = amount.clamp(0.0, 1.0);
    let ratio = |w: Vec3, f: Vec3| Vec3::ONE.lerp(w / f, a);
    let ratio1 = |w: f32, f: f32| 1.0 + (w / f - 1.0) * a;
    Look {
        clear: day.clear * ratio(weather.clear, FAIR.clear),
        ambient_color: day.ambient_color * ratio(weather.ambient_color, FAIR.ambient_color),
        ambient: day.ambient * ratio1(weather.ambient, FAIR.ambient),
        sun_color: day.sun_color * ratio(weather.sun_color, FAIR.sun_color),
        sun: day.sun * ratio1(weather.sun, FAIR.sun),
        fog_color: day.fog_color * ratio(weather.fog_color, FAIR.fog_color),
        fog_start: day.fog_start * ratio1(weather.fog_start, FAIR.fog_start),
        fog_end: day.fog_end * ratio1(weather.fog_end, FAIR.fog_end),
        sea: day.sea * Vec4::ONE.lerp(weather.sea / FAIR.sea, a),
    }
}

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

/// Moves the time of day on, eases the light, haze and sea towards the hour and the weather,
/// and throws the lightning.
#[allow(clippy::too_many_arguments)]
pub fn update_sky(
    time: Res<Time>,
    game: Res<GameSim>,
    bank: Option<Res<AssetBank>>,
    sound: Res<SoundSystem>,
    mut ui: ResMut<UiState>,
    mut sky: ResMut<SkyState>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut fog_q: Query<&mut DistanceFog>,
) {
    let dt = time.delta_secs().min(0.25);
    if sky.fixed_time.is_none() && !game.sim.paused {
        sky.time_of_day = (sky.time_of_day + dt * game.sim.speed_multiplier / DAY_SECONDS).rem_euclid(1.0);
    }
    let shown = match sky.fixed_time {
        Some(t) => t,
        None if ui.ui_settings.hold_afternoon => AFTERNOON,
        None => sky.time_of_day,
    };
    ui.day_phase = shown;
    let (day, sun_yaw, sun_elev, glow) = day_look(shown);
    sky.glow = glow;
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

    let mut look = day;
    look = with_weather(look, RAIN, sky.wet * (1.0 - sky.storm));
    look = with_weather(look, STORM, sky.storm);
    look = with_weather(look, DROUGHT, sky.dry);
    let f = sky.flash;

    clear.0 = rgb(look.clear + Vec3::new(0.40, 0.42, 0.48) * f);
    ambient.color = rgb(look.ambient_color.lerp(Vec3::ONE, f));
    ambient.brightness = look.ambient + 2400.0 * f;
    // Keep the shadow-casting directional light on a steady bearing during live play so
    // origin-pivoted shadow cascades stay texel-locked across large maps instead of sweeping
    // across shadow texels every frame. Fixed-time showcase shots still use their posed angle.
    let (want_yaw, want_elev) = if sky.fixed_time.is_some() {
        (sun_yaw, sun_elev)
    } else {
        (SUN_YAW, SUN_ELEV)
    };
    let want_rot = Quat::from_euler(EulerRot::YXZ, want_yaw, -want_elev, 0.0);
    for (mut sun, mut tf) in &mut sun_q {
        sun.color = rgb(look.sun_color.lerp(Vec3::new(0.92, 0.95, 1.0), f));
        sun.illuminance = look.sun + 9000.0 * f;
        if tf.rotation.angle_between(want_rot) > 1e-5 {
            tf.rotation = want_rot;
        }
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
        sky.rain_mat = Some(mat.clone());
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
    // Rain is lit by the sky: pale by day, dim blue by night, white in a lightning flash.
    if let Some(mut mat) = sky.rain_mat.as_ref().and_then(|h| materials.get_mut(h)) {
        let c = Vec3::new(0.80, 0.86, 0.95).lerp(Vec3::new(0.30, 0.36, 0.50), sky.glow * 0.9);
        let c = c.lerp(Vec3::ONE, sky.flash);
        mat.base_color = Color::srgba(c.x, c.y, c.z, 0.34);
    }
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

/// After dark: windows and lamps glow brighter, the lighthouse beams show and its lamp lights
/// the water. Materials are only touched when the darkness changes, or new ones appear.
pub fn update_night_lights(
    mut sky: ResMut<SkyState>,
    vis_map: Res<EntityVisualMap>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut beams: Query<&mut Visibility, With<LighthouseBeam>>,
    mut lamps: Query<(&mut PointLight, &NightLamp)>,
) {
    let glow = sky.glow;
    let beam_on = glow > 0.25;
    for mut vis in &mut beams {
        let want = if beam_on { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
    }
    for (mut light, lamp) in &mut lamps {
        light.intensity = lamp.lumens * glow * glow;
    }
    let cache_len = vis_map.mat_cache.len();
    if (glow - sky.applied_glow).abs() < 0.004 && cache_len == sky.applied_cache_len {
        return;
    }
    sky.applied_glow = glow;
    sky.applied_cache_len = cache_len;
    for ((kind, key), handle) in &vis_map.mat_cache {
        let rgb = [key[0] as f32 / 255.0, key[1] as f32 / 255.0, key[2] as f32 / 255.0];
        let Some(mut mat) = materials.get_mut(handle) else {
            continue;
        };
        match kind {
            MatKind::WarmWindow => {
                let k = 1.0 + 2.6 * glow;
                mat.emissive = LinearRgba::new(rgb[0] * 1.35 * k, rgb[1] * 0.92 * k, rgb[2] * 0.32 * k, 1.0);
            }
            MatKind::CyanGlow => {
                let k = 1.0 + 1.4 * glow;
                mat.emissive = LinearRgba::new(0.25 * k, 1.45 * k, 1.85 * k, 1.0);
            }
            MatKind::Beam => {
                let a = 0.085 * ((glow - 0.25) / 0.75).clamp(0.0, 1.0);
                mat.base_color = Color::srgba(rgb[0], rgb[1], rgb[2], a);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).abs().max_element() < 1e-4
    }

    #[test]
    fn the_afternoon_is_the_fair_look_and_night_stays_readable() {
        let (look, yaw, elev, glow) = day_look(AFTERNOON);
        assert!(close(look.clear, FAIR.clear) && close(look.sun_color, FAIR.sun_color));
        assert!((look.sun - FAIR.sun).abs() < 1e-2 && (look.ambient - FAIR.ambient).abs() < 1e-2);
        assert!((yaw - SUN_YAW).abs() < 1e-5 && (elev - 0.78).abs() < 1e-5);
        assert_eq!(glow, 0.0, "no lamps needed in the afternoon");

        let (night, _, _, night_glow) = day_look(0.0);
        assert_eq!(night_glow, 1.0);
        assert!(night.ambient >= 200.0, "night is lit by a blue fill, never black");
        assert!(night.clear.max_element() > 0.15, "the night sky is deep blue, not black");
        let (dusk, _, _, dusk_glow) = day_look(0.74);
        assert!(dusk_glow > 0.3 && dusk_glow < 1.0, "windows come on at dusk");
        assert!(dusk.sun < FAIR.sun);

        // The day wraps round without a jump at midnight.
        let (late, _, _, g1) = day_look(0.9999);
        assert!(close(late.clear, night.clear) && (g1 - night_glow).abs() < 1e-3);
        // Every hour of the day is between night and the afternoon in brightness.
        for i in 0..100 {
            let (l, _, _, g) = day_look(i as f32 / 100.0);
            assert!(l.sun >= NIGHT.sun - 1.0 && l.sun <= FAIR.sun + 1.0, "hour {i}");
            assert!((0.0..=1.0).contains(&g));
        }
    }

    #[test]
    fn weather_lays_over_the_hour() {
        let storm = with_weather(FAIR, STORM, 1.0);
        assert!(close(storm.clear, STORM.clear) && (storm.sun - STORM.sun).abs() < 1e-2);
        let none = with_weather(NIGHT, STORM, 0.0);
        assert!(close(none.clear, NIGHT.clear));
        let night_storm = with_weather(NIGHT, STORM, 1.0);
        assert!(night_storm.sun < NIGHT.sun && night_storm.clear.max_element() < NIGHT.clear.max_element());
    }

    #[test]
    fn the_hours_have_plain_names() {
        assert_eq!(phase_name(AFTERNOON), "Afternoon");
        assert_eq!(phase_name(0.0), "Night");
        assert_eq!(phase_name(0.95), "Night");
        assert_eq!(phase_name(0.25), "Dawn");
        assert_eq!(phase_name(0.78), "Dusk");
    }
}
