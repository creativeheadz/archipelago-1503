use crate::updater::xdg_app_data_dir;
use bevy::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    UiClick,
    BuildPlace,
    Demolish,
    CoinChime,
    TierUpgrade,
    RaidHorn,
    LuteNote(u8),
}

#[derive(Resource)]
pub struct SoundSystem {
    pub enabled: bool,
    pub music_enabled: bool,
    pub sounds_dir: PathBuf,
    pub ambient_timer: f32,
    pub lute_timer: f32,
    pub lute_step: u8,
    backend: AudioBackend,
    ocean_child: Arc<Mutex<Option<Child>>>,
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
enum AudioBackend {
    PwPlay,
    Paplay,
    Aplay,
    Afplay,
    None,
}

impl AudioBackend {
    fn detect() -> Self {
        #[cfg(target_os = "macos")]
        {
            if command_exists("afplay") {
                return Self::Afplay;
            }
        }
        #[cfg(target_os = "linux")]
        {
            if command_exists("pw-play") {
                return Self::PwPlay;
            }
            if command_exists("paplay") {
                return Self::Paplay;
            }
            if command_exists("aplay") {
                return Self::Aplay;
            }
        }
        Self::None
    }

    fn spawn_play(self, path: &Path, volume_01: f32) -> Option<Child> {
        let p = path.to_string_lossy().into_owned();
        match self {
            AudioBackend::PwPlay => Command::new("pw-play")
                .args(["--volume", &format!("{:.2}", volume_01), &p])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok(),
            AudioBackend::Paplay => {
                let vol = ((volume_01.clamp(0.0, 1.0)) * 65536.0) as u32;
                Command::new("paplay")
                    .args(["--volume", &vol.to_string(), &p])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .ok()
            }
            AudioBackend::Aplay => Command::new("aplay")
                .args(["-q", &p])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok(),
            AudioBackend::Afplay => Command::new("afplay")
                .args(["-v", &format!("{:.2}", volume_01), &p])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok(),
            AudioBackend::None => None,
        }
    }
}

fn command_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

impl SoundSystem {
    pub fn initialize(assets_dir: &Path) -> Self {
        let custom_dir = assets_dir.join("sounds");
        let generated_dir = xdg_app_data_dir().join("soundpack");
        let _ = fs::create_dir_all(&generated_dir);

        generate_soundpack_if_missing(&generated_dir);

        let sounds_dir = if custom_dir.join("ocean_ambience.wav").exists() {
            custom_dir
        } else {
            generated_dir
        };

        Self {
            enabled: true,
            music_enabled: true,
            sounds_dir,
            ambient_timer: 0.5,
            lute_timer: 1.5,
            lute_step: 0,
            backend: AudioBackend::detect(),
            ocean_child: Arc::new(Mutex::new(None)),
        }
    }

    pub fn play(&self, fx: SoundEffect) {
        if !self.enabled {
            return;
        }
        let (filename, vol) = match fx {
            SoundEffect::UiClick => ("ui_click.wav", 0.35),
            SoundEffect::BuildPlace => ("build_place.wav", 0.55),
            SoundEffect::Demolish => ("demolish.wav", 0.45),
            SoundEffect::CoinChime => ("coin_chime.wav", 0.35),
            SoundEffect::TierUpgrade => ("tier_upgrade.wav", 0.65),
            SoundEffect::RaidHorn => ("raid_horn.wav", 0.60),
            SoundEffect::LuteNote(idx) => {
                if !self.music_enabled {
                    return;
                }
                let name = match idx % 4 {
                    0 => "lute_0.wav",
                    1 => "lute_1.wav",
                    2 => "lute_2.wav",
                    _ => "lute_3.wav",
                };
                (name, 0.28)
            }
        };
        let path = self.sounds_dir.join(filename);
        if path.exists() {
            let backend = self.backend;
            std::thread::spawn(move || {
                if let Some(mut child) = backend.spawn_play(&path, vol) {
                    let _ = child.wait();
                }
            });
        }
    }

    pub fn tick_ambience(&mut self, dt: f32) {
        if !self.enabled {
            self.stop_ocean();
            return;
        }

        // Loop gentle ocean surf + seagull ambience every ~8s
        self.ambient_timer -= dt;
        if self.ambient_timer <= 0.0 {
            self.ambient_timer = 7.8;
            let ocean_path = self.sounds_dir.join("ocean_ambience.wav");
            if ocean_path.exists() {
                let mut guard = self.ocean_child.lock().unwrap();
                let still_running = guard
                    .as_mut()
                    .and_then(|c| c.try_wait().ok())
                    .map_or(false, |status| status.is_none());
                if !still_running {
                    *guard = self.backend.spawn_play(&ocean_path, 0.11);
                }
            }
        }

        // Calm medieval lute chord phrases every few seconds
        if self.music_enabled {
            self.lute_timer -= dt;
            if self.lute_timer <= 0.0 {
                self.lute_timer = 5.5;
                self.play(SoundEffect::LuteNote(self.lute_step));
                self.lute_step = self.lute_step.wrapping_add(1);
            }
        }
    }

    pub fn stop_ocean(&self) {
        if let Ok(mut guard) = self.ocean_child.lock() {
            if let Some(mut c) = guard.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
    }
}

impl Drop for SoundSystem {
    fn drop(&mut self) {
        self.stop_ocean();
    }
}

pub fn tick_sound_system(mut sound: ResMut<SoundSystem>, time: Res<Time>) {
    sound.tick_ambience(time.delta_secs());
}

fn generate_soundpack_if_missing(dir: &Path) {
    let sr = 22050_u32;
    let ver_file = dir.join(".version");
    let force_regen = fs::read_to_string(&ver_file).ok().as_deref() != Some("v2");
    if force_regen {
        let _ = fs::write(&ver_file, "v2");
    }

    // 1. UI Click: crisp warm wood tap
    write_wav(&dir.join("ui_click.wav"), force_regen, sr, 0.07, |t| {
        let env = (-t * 65.0).exp();
        let f = 520.0 * (-t * 8.0).exp();
        (t * f * std::f32::consts::TAU).sin() * env * 0.55
    });

    // 2. Build Place: sturdy wooden thud + hammer tap
    write_wav(&dir.join("build_place.wav"), force_regen, sr, 0.24, |t| {
        let thud = (t * 115.0 * (-t * 9.0).exp() * std::f32::consts::TAU).sin() * (-t * 18.0).exp();
        let tap = if t > 0.09 {
            let dt = t - 0.09;
            (dt * 440.0 * std::f32::consts::TAU).sin() * (-dt * 32.0).exp() * 0.45
        } else {
            0.0
        };
        (thud * 0.75 + tap) * 0.7
    });

    // 3. Demolish: warm timber thud (no unfiltered white-noise hiss)
    write_wav(&dir.join("demolish.wav"), force_regen, sr, 0.28, |t| {
        let low1 = (t * 82.0 * (-t * 4.5).exp() * std::f32::consts::TAU).sin();
        let low2 = (t * 145.0 * std::f32::consts::TAU).sin() * 0.45;
        (low1 * 0.65 + low2 * 0.35) * (-t * 11.0).exp() * 0.60
    });

    // 4. Coin Chime: bright metallic double clink
    write_wav(&dir.join("coin_chime.wav"), force_regen, sr, 0.28, |t| {
        let c1 = (t * 1760.0 * std::f32::consts::TAU).sin() * (-t * 16.0).exp();
        let c2 = if t > 0.05 {
            let dt = t - 0.05;
            (dt * 2349.0 * std::f32::consts::TAU).sin() * (-dt * 15.0).exp()
        } else {
            0.0
        };
        (c1 * 0.45 + c2 * 0.55) * 0.45
    });

    // 5. Tier Upgrade Fanfare: uplifting medieval D-major arpeggio
    write_wav(&dir.join("tier_upgrade.wav"), force_regen, sr, 0.95, |t| {
        let notes = [(0.0, 293.66), (0.14, 369.99), (0.28, 440.0), (0.42, 587.33)];
        let mut s = 0.0_f32;
        for (start, freq) in notes {
            if t >= start {
                let dt = t - start;
                let env = (1.0 - (-dt * 40.0).exp()) * (-dt * 4.5).exp();
                let harm = (dt * freq * std::f32::consts::TAU).sin()
                    + 0.35 * (dt * freq * 2.0 * std::f32::consts::TAU).sin();
                s += harm * env * 0.30;
            }
        }
        s
    });

    // 6. Raid Horn: deep brass warning note
    write_wav(&dir.join("raid_horn.wav"), force_regen, sr, 0.85, |t| {
        let env = (t * 8.0).min(1.0) * (-(t - 0.1).max(0.0) * 3.0).exp();
        let f = 130.81 + (t * 14.0).sin() * 1.8;
        let brass = (t * f * std::f32::consts::TAU).sin() * 0.6
            + (t * f * 2.0 * std::f32::consts::TAU).sin() * 0.35
            + (t * f * 3.0 * std::f32::consts::TAU).sin() * 0.18;
        brass * env * 0.55
    });

    // 7. Gentle Acoustic Lute Phrases (D Dorian / Anno-style calm chords)
    let phrases: [[f32; 4]; 4] = [
        [293.66, 349.23, 440.00, 523.25], // Dm7
        [261.63, 329.63, 392.00, 493.88], // Cmaj7
        [220.00, 293.66, 349.23, 440.00], // Am/Dm
        [246.94, 293.66, 392.00, 440.00], // G6
    ];
    for (idx, chord) in phrases.iter().enumerate() {
        write_wav(&dir.join(format!("lute_{}.wav", idx)), force_regen, sr, 2.8, |t| {
            let mut s = 0.0_f32;
            for (ni, &freq) in chord.iter().enumerate() {
                let start = ni as f32 * 0.24;
                if t >= start {
                    let dt = t - start;
                    let env = (1.0 - (-dt * 70.0).exp()) * (-dt * 1.9).exp();
                    let pluck = (dt * freq * std::f32::consts::TAU).sin() * 0.72
                        + (dt * freq * 2.0 * std::f32::consts::TAU).sin() * 0.22 * (-dt * 5.0).exp();
                    s += pluck * env * 0.26;
                }
            }
            s
        });
    }

    // 8. Ocean Surf & Seagull Ambience (deep 3-pole low-pass filtered surf swell < 220 Hz, zero white-noise hiss!)
    let ocean_path = dir.join("ocean_ambience.wav");
    if force_regen || !ocean_path.exists() {
        let dur = 8.0_f32;
        let num_samples = (sr as f32 * dur) as u32;
        let mut lp1 = 0.0_f32;
        let mut lp2 = 0.0_f32;
        let mut lp3 = 0.0_f32;
        let mut rng_state: u32 = 0x5150_3153;
        write_wav_samples(&ocean_path, sr, num_samples, |i| {
            let t = i as f32 / sr as f32;
            // Xorshift32 white source -> 3-stage cascaded low-pass at ~180-260 Hz (soft deep ocean roll)
            rng_state ^= rng_state << 13;
            rng_state ^= rng_state >> 17;
            rng_state ^= rng_state << 5;
            let white = (rng_state as i32) as f32 / i32::MAX as f32;

            let wave_phase = (t / dur) * std::f32::consts::PI;
            let wave_swell = wave_phase.sin().powi(2); // smooth 0 -> 1 -> 0 over 8s
            let alpha = 0.032 + 0.030 * wave_swell; // ~110-215 Hz cutoff (zero hairdryer hiss!)

            lp1 += alpha * (white - lp1);
            lp2 += alpha * (lp1 - lp2);
            lp3 += alpha * (lp2 - lp3);

            // Warm deep ocean surf swell + soft harmonic sea-breeze drone (D2/A2)
            let surf = lp3 * 2.4 * (0.20 + 0.80 * wave_swell);
            let drone = ((t * 73.42 * std::f32::consts::TAU).sin() * 0.55
                + (t * 110.00 * std::f32::consts::TAU).sin() * 0.35)
                * 0.055
                * (0.35 + 0.65 * wave_swell);

            // Soft edge fade to prevent loop clicks
            let edge = (t / 0.35).min(1.0).min(((dur - t) / 0.35).min(1.0)).max(0.0);

            // One gentle distant seagull call around t = 4.0..4.5
            let gull = if (4.0..4.52).contains(&t) {
                let gt = t - 4.0;
                let genv = (gt * 14.0).min(1.0) * (1.0 - (gt / 0.52)).max(0.0);
                let gf = 1320.0 - gt * 520.0;
                (gt * gf * std::f32::consts::TAU).sin() * genv * 0.08
            } else {
                0.0
            };

            (surf + drone + gull) * edge * 0.75
        });
    }
}

fn write_wav<F: Fn(f32) -> f32>(
    path: &Path,
    overwrite: bool,
    sample_rate: u32,
    duration_secs: f32,
    synth: F,
) {
    if path.exists() && !overwrite {
        return;
    }
    let num_samples = (sample_rate as f32 * duration_secs) as u32;
    write_wav_samples(path, sample_rate, num_samples, |i| {
        synth(i as f32 / sample_rate as f32)
    });
}

fn write_wav_samples<F: FnMut(u32) -> f32>(
    path: &Path,
    sample_rate: u32,
    num_samples: u32,
    mut synth: F,
) {
    let data_bytes = num_samples * 2;
    let mut buf = Vec::with_capacity((44 + data_bytes) as usize);

    // RIFF header
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // Linear PCM
    buf.extend_from_slice(&1u16.to_le_bytes()); // Mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());

    for i in 0..num_samples {
        let sample = (synth(i).clamp(-1.0, 1.0) * 32760.0) as i16;
        buf.extend_from_slice(&sample.to_le_bytes());
    }
    let _ = fs::write(path, buf);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_soundpack_v2_no_hairdryer_hiss() {
        let dir = xdg_app_data_dir().join("soundpack");
        let _ = fs::create_dir_all(&dir);
        generate_soundpack_if_missing(&dir);

        assert_eq!(fs::read_to_string(dir.join(".version")).unwrap(), "v2");
        let ocean = fs::read(dir.join("ocean_ambience.wav")).unwrap();
        assert_eq!(&ocean[0..4], b"RIFF");

        let samples: Vec<f32> = ocean[44..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
            .collect();
        let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
        let diff_rms = (samples
            .windows(2)
            .map(|w| (w[1] - w[0]).powi(2))
            .sum::<f32>()
            / (samples.len() - 1) as f32)
            .sqrt();
        assert!(rms > 0.005, "ocean ambience should be audible");
        assert!(
            diff_rms < rms * 0.18,
            "high-frequency hiss ratio too high: diff_rms={diff_rms}, rms={rms}"
        );
    }
}
