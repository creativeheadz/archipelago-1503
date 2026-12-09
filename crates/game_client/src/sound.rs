use crate::updater::xdg_app_data_dir;
use bevy::prelude::*;
use lewton::inside_ogg::OggStreamReader;
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SAMPLE_RATE: u32 = 44100;
const CHUNK_FRAMES: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    UiClick,
    BuildPlace,
    Demolish,
    CoinChime,
    TierUpgrade,
    RaidHorn,
}

#[derive(Resource)]
pub struct SoundSystem {
    pub enabled: bool,
    pub music_enabled: bool,
    shared: Arc<AudioSharedState>,
    stop_flag: Arc<AtomicBool>,
}

struct ActiveSfx {
    samples: Arc<Vec<i16>>,
    cursor: usize,
    gain: f32,
}

struct AudioSharedState {
    enabled: AtomicBool,
    music_enabled: AtomicBool,
    sfx_queue: Mutex<VecDeque<ActiveSfx>>,
    sfx_banks: [Arc<Vec<i16>>; 6],
}

impl SoundSystem {
    pub fn initialize(assets_dir: &Path) -> Self {
        cleanup_legacy_generated_audio();

        let sounds_dir = assets_dir.join("sounds");
        let sfx_banks = [
            Arc::new(synth_ui_click()),
            Arc::new(synth_build_place()),
            Arc::new(synth_demolish()),
            Arc::new(synth_coin_chime()),
            Arc::new(synth_tier_upgrade()),
            Arc::new(synth_raid_horn()),
        ];

        let shared = Arc::new(AudioSharedState {
            enabled: AtomicBool::new(true),
            music_enabled: AtomicBool::new(true),
            sfx_queue: Mutex::new(VecDeque::new()),
            sfx_banks,
        });
        let stop_flag = Arc::new(AtomicBool::new(false));

        spawn_audio_engine_thread(sounds_dir, Arc::clone(&shared), Arc::clone(&stop_flag));

        Self {
            enabled: true,
            music_enabled: true,
            shared,
            stop_flag,
        }
    }

    pub fn play(&self, fx: SoundEffect) {
        if !self.enabled {
            return;
        }
        let (idx, gain) = match fx {
            SoundEffect::UiClick => (0, 0.34),
            SoundEffect::BuildPlace => (1, 0.52),
            SoundEffect::Demolish => (2, 0.48),
            SoundEffect::CoinChime => (3, 0.36),
            SoundEffect::TierUpgrade => (4, 0.56),
            SoundEffect::RaidHorn => (5, 0.54),
        };
        if let Ok(mut q) = self.shared.sfx_queue.lock() {
            q.push_back(ActiveSfx {
                samples: Arc::clone(&self.shared.sfx_banks[idx]),
                cursor: 0,
                gain,
            });
        }
    }

    pub fn sync_toggles(&self) {
        self.shared.enabled.store(self.enabled, Ordering::Relaxed);
        self.shared
            .music_enabled
            .store(self.music_enabled, Ordering::Relaxed);
    }
}

impl Drop for SoundSystem {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

pub fn tick_sound_system(sound: Res<SoundSystem>) {
    sound.sync_toggles();
}

/// Remove old v1/v2 procedural surf/lute WAVs from XDG cache so users don't carry unused files.
fn cleanup_legacy_generated_audio() {
    let legacy_dir = xdg_app_data_dir().join("soundpack");
    if legacy_dir.exists() {
        let _ = fs::remove_dir_all(&legacy_dir);
    }
}

fn spawn_audio_engine_thread(
    sounds_dir: PathBuf,
    shared: Arc<AudioSharedState>,
    stop_flag: Arc<AtomicBool>,
) {
    std::thread::Builder::new()
        .name("archipelago-audio-mixer".into())
        .spawn(move || {
            #[cfg(target_os = "linux")]
            {
                run_linux_pcm_stream_loop(sounds_dir, shared, stop_flag);
            }
            #[cfg(not(target_os = "linux"))]
            {
                run_fallback_file_loop(sounds_dir, shared, stop_flag);
            }
        })
        .ok();
}

#[cfg(target_os = "linux")]
fn spawn_linux_pcm_sink() -> Option<Child> {
    if command_exists("pw-cat") {
        if let Ok(child) = Command::new("pw-cat")
            .args([
                "--playback",
                "--media-category",
                "Playback",
                "--media-role",
                "Music",
                "--rate",
                "44100",
                "--channels",
                "2",
                "--format",
                "s16",
                "--latency",
                "100ms",
                "-",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            return Some(child);
        }
    }
    if command_exists("pacat") {
        if let Ok(child) = Command::new("pacat")
            .args([
                "--playback",
                "--client-name=Archipelago 1503",
                "--rate=44100",
                "--channels=2",
                "--format=s16le",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            return Some(child);
        }
    }
    if command_exists("aplay") {
        if let Ok(child) = Command::new("aplay")
            .args(["-q", "-f", "S16_LE", "-c", "2", "-r", "44100", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            return Some(child);
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn run_linux_pcm_stream_loop(
    sounds_dir: PathBuf,
    shared: Arc<AudioSharedState>,
    stop_flag: Arc<AtomicBool>,
) {
    let Some(mut sink) = spawn_linux_pcm_sink() else {
        return;
    };
    let Some(mut stdin) = sink.stdin.take() else {
        let _ = sink.kill();
        return;
    };

    // Decode ocean seascape first so serene coastline waves fade in immediately,
    // then lazily decode the medieval folk playlist on a helper thread.
    let ocean = decode_ogg_stereo_44100(&sounds_dir.join("ocean_ambience.ogg")).unwrap_or_default();
    let music_tracks: Arc<Mutex<Vec<Vec<i16>>>> = Arc::new(Mutex::new(Vec::new()));
    {
        let tracks_ref = Arc::clone(&music_tracks);
        let dir = sounds_dir.clone();
        std::thread::spawn(move || {
            for name in [
                "music_old_tower_inn.ogg",
                "music_market_day.ogg",
                "music_minstrel_dance.ogg",
            ] {
                if let Ok(pcm) = decode_ogg_stereo_44100(&dir.join(name)) {
                    if !pcm.is_empty() {
                        if let Ok(mut guard) = tracks_ref.lock() {
                            guard.push(pcm);
                        }
                    }
                }
            }
        });
    }

    let mut ocean_cursor: usize = 0;
    let mut track_idx: usize = 0;
    let mut music_cursor: usize = 0;
    let mut track_plays_left: u8 = 2; // Play each medieval loop cleanly twice, then rotate tracks
    let mut ocean_fade: f32 = 0.0;
    let mut active_sfx: Vec<ActiveSfx> = Vec::new();
    let mut byte_buf = vec![0u8; CHUNK_FRAMES * 4];

    let chunk_dur = Duration::from_secs_f64(CHUNK_FRAMES as f64 / SAMPLE_RATE as f64);
    let mut next_deadline = Instant::now();

    while !stop_flag.load(Ordering::Relaxed) {
        let enabled = shared.enabled.load(Ordering::Relaxed);
        let music_enabled = enabled && shared.music_enabled.load(Ordering::Relaxed);

        if let Ok(mut q) = shared.sfx_queue.lock() {
            while let Some(sfx) = q.pop_front() {
                active_sfx.push(sfx);
            }
        }

        // Pull snapshot length & current track slice inside short lock per chunk
        let music_guard = music_tracks.lock().ok();
        let num_tracks = music_guard.as_ref().map_or(0, |v| v.len());
        let cur_track: Option<&[i16]> = music_guard
            .as_ref()
            .and_then(|v| if v.is_empty() { None } else { Some(v[track_idx % v.len()].as_slice()) });

        let target_ocean_fade = if enabled { 1.0 } else { 0.0 };

        for frame in 0..CHUNK_FRAMES {
            ocean_fade += (target_ocean_fade - ocean_fade) * 0.0008;

            let mut l: f32 = 0.0;
            let mut r: f32 = 0.0;

            if ocean.len() >= 2 && ocean_fade > 0.001 {
                let gain = 0.24 * ocean_fade;
                l += ocean[ocean_cursor] as f32 * gain;
                r += ocean[ocean_cursor + 1] as f32 * gain;
                ocean_cursor += 2;
                if ocean_cursor >= ocean.len() {
                    ocean_cursor = 0;
                }
            }

            if music_enabled {
                if let Some(track) = cur_track {
                    if track.len() >= 2 {
                        let fade_samples = (SAMPLE_RATE as usize * 2) * 2; // ~2s gentle fade when entering/leaving track
                        let mut track_env = 0.38_f32;
                        if track_plays_left == 2 && music_cursor < fade_samples {
                            track_env *= music_cursor as f32 / fade_samples as f32;
                        } else if track_plays_left <= 1 && music_cursor + fade_samples > track.len() {
                            let rem = track.len().saturating_sub(music_cursor);
                            track_env *= rem as f32 / fade_samples as f32;
                        }

                        l += track[music_cursor] as f32 * track_env;
                        r += track[music_cursor + 1] as f32 * track_env;
                        music_cursor += 2;
                        if music_cursor >= track.len() {
                            music_cursor = 0;
                            track_plays_left = track_plays_left.saturating_sub(1);
                            if track_plays_left == 0 && num_tracks > 0 {
                                track_idx = (track_idx + 1) % num_tracks;
                                track_plays_left = 2;
                            }
                        }
                    }
                }
            }

            if enabled && !active_sfx.is_empty() {
                for sfx in &mut active_sfx {
                    if sfx.cursor + 1 < sfx.samples.len() {
                        l += sfx.samples[sfx.cursor] as f32 * sfx.gain;
                        r += sfx.samples[sfx.cursor + 1] as f32 * sfx.gain;
                        sfx.cursor += 2;
                    }
                }
            }

            let li = (l.clamp(-32767.0, 32767.0)) as i16;
            let ri = (r.clamp(-32767.0, 32767.0)) as i16;
            let bi = frame * 4;
            byte_buf[bi..bi + 2].copy_from_slice(&li.to_le_bytes());
            byte_buf[bi + 2..bi + 4].copy_from_slice(&ri.to_le_bytes());
        }
        drop(music_guard);

        active_sfx.retain(|s| s.cursor + 1 < s.samples.len());

        if stdin.write_all(&byte_buf).is_err() {
            break;
        }

        // PipeWire blocks writes once buffered, so pacing avoids burst CPU wakeups if paused
        next_deadline += chunk_dur;
        let now = Instant::now();
        if now + Duration::from_millis(8) < next_deadline {
            std::thread::sleep(Duration::from_millis(2));
        } else if now > next_deadline + chunk_dur * 4 {
            next_deadline = now;
        }
    }

    drop(stdin);
    let _ = sink.kill();
    let _ = sink.wait();
}

#[cfg(not(target_os = "linux"))]
fn run_fallback_file_loop(
    sounds_dir: PathBuf,
    shared: Arc<AudioSharedState>,
    stop_flag: Arc<AtomicBool>,
) {
    // Non-Linux fallback: decode OGG ocean & first medieval track into temp WAVs in XDG cache
    let cache_dir = xdg_app_data_dir().join("audio_cache");
    let _ = fs::create_dir_all(&cache_dir);
    let ocean_wav = cache_dir.join("ocean_ambience.wav");
    if !ocean_wav.exists() {
        if let Ok(pcm) = decode_ogg_stereo_44100(&sounds_dir.join("ocean_ambience.ogg")) {
            write_pcm_wav(&ocean_wav, SAMPLE_RATE, &pcm);
        }
    }
    let music_wav = cache_dir.join("music_old_tower_inn.wav");
    if !music_wav.exists() {
        if let Ok(pcm) = decode_ogg_stereo_44100(&sounds_dir.join("music_old_tower_inn.ogg")) {
            write_pcm_wav(&music_wav, SAMPLE_RATE, &pcm);
        }
    }

    let mut last_ocean = Instant::now() - Duration::from_secs(60);
    let mut last_music = Instant::now() - Duration::from_secs(60);
    while !stop_flag.load(Ordering::Relaxed) {
        let enabled = shared.enabled.load(Ordering::Relaxed);
        let music_enabled = enabled && shared.music_enabled.load(Ordering::Relaxed);

        if enabled && ocean_wav.exists() && last_ocean.elapsed() >= Duration::from_secs(41) {
            spawn_simple_file_play(&ocean_wav);
            last_ocean = Instant::now();
        }
        if music_enabled && music_wav.exists() && last_music.elapsed() >= Duration::from_secs(49) {
            spawn_simple_file_play(&music_wav);
            last_music = Instant::now();
        }
        if let Ok(mut q) = shared.sfx_queue.lock() {
            while let Some(sfx) = q.pop_front() {
                if enabled {
                    let tmp = cache_dir.join("sfx_tmp.wav");
                    write_pcm_wav(&tmp, SAMPLE_RATE, &sfx.samples);
                    spawn_simple_file_play(&tmp);
                }
            }
        }
        std::thread::sleep(Duration::from_millis(80));
    }
}

#[cfg(not(target_os = "linux"))]
fn spawn_simple_file_play(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("afplay").arg(path).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let p = path.to_string_lossy().replace('\'', "''");
        let _ = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!("(New-Object Media.SoundPlayer '{}').Play()", p),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

#[cfg(target_os = "linux")]
fn command_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn decode_ogg_stereo_44100(path: &Path) -> Result<Vec<i16>, String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut reader =
        OggStreamReader::new(file).map_err(|e| format!("ogg header {}: {e}", path.display()))?;
    let channels = reader.ident_hdr.audio_channels as usize;
    let src_rate = reader.ident_hdr.audio_sample_rate;

    let mut raw: Vec<i16> = Vec::new();
    while let Some(pkt) = reader
        .read_dec_packet_itl()
        .map_err(|e| format!("decode {}: {e}", path.display()))?
    {
        if channels == 2 {
            raw.extend_from_slice(&pkt);
        } else if channels == 1 {
            for s in pkt {
                raw.push(s);
                raw.push(s);
            }
        } else if channels > 2 {
            for frame in pkt.chunks_exact(channels) {
                raw.push(frame[0]);
                raw.push(frame[1]);
            }
        }
    }

    if src_rate == SAMPLE_RATE || raw.len() < 4 {
        return Ok(raw);
    }

    // Simple linear resampler to 44100 Hz stereo if a custom user OGG differs
    let src_frames = raw.len() / 2;
    let dst_frames = ((src_frames as f64) * (SAMPLE_RATE as f64 / src_rate as f64)) as usize;
    let mut out = Vec::with_capacity(dst_frames * 2);
    for i in 0..dst_frames {
        let pos = (i as f64) * (src_rate as f64 / SAMPLE_RATE as f64);
        let idx = (pos as usize).min(src_frames.saturating_sub(2));
        let frac = (pos - idx as f64) as f32;
        let l0 = raw[idx * 2] as f32;
        let r0 = raw[idx * 2 + 1] as f32;
        let l1 = raw[(idx + 1) * 2] as f32;
        let r1 = raw[(idx + 1) * 2 + 1] as f32;
        out.push((l0 + (l1 - l0) * frac) as i16);
        out.push((r0 + (r1 - r0) * frac) as i16);
    }
    Ok(out)
}

#[cfg(not(target_os = "linux"))]
fn write_pcm_wav(path: &Path, sample_rate: u32, stereo_i16: &[i16]) {
    let data_bytes = (stereo_i16.len() * 2) as u32;
    let mut buf = Vec::with_capacity((44 + data_bytes) as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 4).to_le_bytes());
    buf.extend_from_slice(&4u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in stereo_i16 {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    let _ = fs::write(path, buf);
}

fn synth_stereo<F: Fn(f32) -> f32>(duration_secs: f32, f: F) -> Vec<i16> {
    let n = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut out = Vec::with_capacity(n * 2);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let s = (f(t).clamp(-1.0, 1.0) * 32760.0) as i16;
        out.push(s);
        out.push(s);
    }
    out
}

fn synth_ui_click() -> Vec<i16> {
    synth_stereo(0.065, |t| {
        let env = (-t * 68.0).exp();
        let f = 540.0 * (-t * 9.0).exp();
        (t * f * std::f32::consts::TAU).sin() * env * 0.55
    })
}

fn synth_build_place() -> Vec<i16> {
    synth_stereo(0.24, |t| {
        let thud = (t * 118.0 * (-t * 9.0).exp() * std::f32::consts::TAU).sin() * (-t * 18.0).exp();
        let tap = if t > 0.085 {
            let dt = t - 0.085;
            (dt * 440.0 * std::f32::consts::TAU).sin() * (-dt * 30.0).exp() * 0.45
        } else {
            0.0
        };
        (thud * 0.72 + tap) * 0.7
    })
}

fn synth_demolish() -> Vec<i16> {
    synth_stereo(0.28, |t| {
        let low1 = (t * 82.0 * (-t * 4.5).exp() * std::f32::consts::TAU).sin();
        let low2 = (t * 145.0 * std::f32::consts::TAU).sin() * 0.42;
        (low1 * 0.65 + low2 * 0.35) * (-t * 11.0).exp() * 0.60
    })
}

fn synth_coin_chime() -> Vec<i16> {
    synth_stereo(0.28, |t| {
        let c1 = (t * 1760.0 * std::f32::consts::TAU).sin() * (-t * 16.0).exp();
        let c2 = if t > 0.05 {
            let dt = t - 0.05;
            (dt * 2349.0 * std::f32::consts::TAU).sin() * (-dt * 15.0).exp()
        } else {
            0.0
        };
        (c1 * 0.45 + c2 * 0.55) * 0.42
    })
}

fn synth_tier_upgrade() -> Vec<i16> {
    synth_stereo(0.95, |t| {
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
    })
}

fn synth_raid_horn() -> Vec<i16> {
    synth_stereo(0.85, |t| {
        let env = (t * 8.0).min(1.0) * (-(t - 0.1).max(0.0) * 3.0).exp();
        let f = 130.81 + (t * 14.0).sin() * 1.8;
        let brass = (t * f * std::f32::consts::TAU).sin() * 0.6
            + (t * f * 2.0 * std::f32::consts::TAU).sin() * 0.35
            + (t * f * 3.0 * std::f32::consts::TAU).sin() * 0.18;
        brass * env * 0.55
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_bundled_cc0_ogg_soundscape_and_music() {
        let sounds_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("assets/sounds");

        for (file, min_secs) in [
            ("ocean_ambience.ogg", 30.0_f32),
            ("music_old_tower_inn.ogg", 40.0),
            ("music_market_day.ogg", 55.0),
            ("music_minstrel_dance.ogg", 45.0),
        ] {
            let pcm = decode_ogg_stereo_44100(&sounds_dir.join(file))
                .unwrap_or_else(|e| panic!("failed to decode {file}: {e}"));
            let secs = pcm.len() as f32 / (SAMPLE_RATE as f32 * 2.0);
            assert!(
                secs >= min_secs,
                "{file} decoded duration too short: {secs:.2}s < {min_secs}s"
            );
            let rms = (pcm.iter().map(|&s| (s as f32 / 32768.0).powi(2)).sum::<f32>()
                / pcm.len() as f32)
                .sqrt();
            assert!(rms > 0.01, "{file} RMS too quiet: {rms}");
        }
    }
}
