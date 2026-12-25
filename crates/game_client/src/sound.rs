use crate::updater::xdg_app_data_dir;
use bevy::prelude::*;
use lewton::inside_ogg::OggStreamReader;
use rmp3::{Decoder as Mp3Decoder, Frame as Mp3Frame, MAX_SAMPLES_PER_FRAME, RawDecoder as Mp3RawDecoder};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::Read;
#[cfg(target_os = "linux")]
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SAMPLE_RATE: u32 = 44100;
const CHUNK_FRAMES: usize = 2048;

pub const OLD_FORGE_RADIO_GLOBAL_STREAM: &str = "https://radio.oldforge.tech/listen/global/radio.mp3";
pub const OLD_FORGE_RADIO_GLOBAL_API: &str = "https://radio.oldforge.tech/api/nowplaying/global";
pub const OLD_FORGE_RADIO_UK_STREAM: &str = "https://radio.oldforge.tech/listen/uk/radio.mp3";
pub const OLD_FORGE_RADIO_UK_API: &str = "https://radio.oldforge.tech/api/nowplaying/uk";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    UiClick,
    BuildPlace,
    Demolish,
    /// Manual player trade at the Coastal Contor
    CoinChime,
    /// Passive town stall sales (separate toggle, default OFF, cooldown-throttled)
    MarketSaleChime,
    TierUpgrade,
    RaidHorn,
    /// A roll of thunder after a lightning flash (plays with the ambience settings).
    Thunder,
    /// The Fire Watch's hand bell, rung when a fire breaks out (an alert).
    FireBell,
    /// Two soft, low notes when a fever breaks out (an alert).
    FeverChime,
    /// A round rung on four church bells when a stage of a monument is finished.
    CathedralBells,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MusicSource {
    BuiltInMedieval,
    OldForgeRadioGlobal,
    OldForgeRadioUk,
    CustomFolder,
    CustomRadioUrl,
}

impl MusicSource {
    pub fn label(self) -> &'static str {
        match self {
            MusicSource::BuiltInMedieval => "Lute and folk (comes with the game)",
            MusicSource::OldForgeRadioGlobal => "Old Forge Radio, worldwide (classical and old records)",
            MusicSource::OldForgeRadioUk => "Old Forge Radio, UK only (adds jazz and blues)",
            MusicSource::CustomFolder => "A folder of your own (OGG, MP3 or WAV)",
            MusicSource::CustomRadioUrl => "A radio station of your own (MP3 address)",
        }
    }

    pub fn is_radio(self) -> bool {
        matches!(
            self,
            MusicSource::OldForgeRadioGlobal
                | MusicSource::OldForgeRadioUk
                | MusicSource::CustomRadioUrl
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSettings {
    #[serde(default)]
    pub master_muted: bool,
    #[serde(default = "default_master_vol")]
    pub master_volume: f32,
    #[serde(default = "default_true")]
    pub ocean_enabled: bool,
    #[serde(default = "default_ocean_vol")]
    pub ocean_volume: f32,
    #[serde(default = "default_true")]
    pub music_enabled: bool,
    #[serde(default = "default_music_vol")]
    pub music_volume: f32,
    #[serde(default = "default_true")]
    pub ui_build_sfx_enabled: bool,
    #[serde(default = "default_ui_vol")]
    pub ui_build_sfx_volume: f32,
    #[serde(default)]
    pub market_chimes_enabled: bool,
    #[serde(default = "default_chime_vol")]
    pub market_chimes_volume: f32,
    #[serde(default = "default_true")]
    pub alerts_sfx_enabled: bool,
    #[serde(default = "default_alert_vol")]
    pub alerts_sfx_volume: f32,
    #[serde(default = "default_music_source")]
    pub music_source: MusicSource,
    #[serde(default)]
    pub custom_music_dir: String,
    #[serde(default = "default_custom_url")]
    pub custom_radio_url: String,
}

fn default_true() -> bool {
    true
}
fn default_master_vol() -> f32 {
    0.85
}
fn default_ocean_vol() -> f32 {
    0.55
}
fn default_music_vol() -> f32 {
    0.72
}
fn default_ui_vol() -> f32 {
    0.75
}
fn default_chime_vol() -> f32 {
    0.40
}
fn default_alert_vol() -> f32 {
    0.85
}
fn default_music_source() -> MusicSource {
    MusicSource::BuiltInMedieval
}
fn default_custom_url() -> String {
    OLD_FORGE_RADIO_GLOBAL_STREAM.to_string()
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_muted: false,
            master_volume: default_master_vol(),
            ocean_enabled: true,
            ocean_volume: default_ocean_vol(),
            music_enabled: true,
            music_volume: default_music_vol(),
            ui_build_sfx_enabled: true,
            ui_build_sfx_volume: default_ui_vol(),
            market_chimes_enabled: false, // Prevents constant stall "bing bing" spam by default!
            market_chimes_volume: default_chime_vol(),
            alerts_sfx_enabled: true,
            alerts_sfx_volume: default_alert_vol(),
            music_source: MusicSource::BuiltInMedieval,
            custom_music_dir: String::new(),
            custom_radio_url: default_custom_url(),
        }
    }
}

#[derive(Clone)]
struct TrackEntry {
    path: PathBuf,
    title: String,
}

struct ActiveSfx {
    samples: Arc<Vec<i16>>,
    cursor: usize,
    gain: f32,
}

#[derive(Clone, Copy)]
struct MixerLevels {
    master_muted: bool,
    master_vol: f32,
    ocean_enabled: bool,
    ocean_vol: f32,
    music_enabled: bool,
    music_vol: f32,
    music_source: MusicSource,
}

struct AudioSharedState {
    levels: Mutex<MixerLevels>,
    sfx_queue: Mutex<VecDeque<ActiveSfx>>,
    sfx_banks: [Arc<Vec<i16>>; 10],
    /// How hard it is raining, 0 to 1, as f32 bits; the mixer plays a rain hiss to match.
    rain_level: AtomicU32,
    last_market_chime: Mutex<Option<Instant>>,
    // Playlist & track state for built-in + custom folders
    builtin_playlist: Vec<TrackEntry>,
    custom_playlist: Mutex<Vec<TrackEntry>>,
    track_skip_delta: Mutex<i32>,
    track_reload_gen: AtomicU64,
    // Live radio streaming PCM ring buffer & generation
    radio_ring: Mutex<VecDeque<i16>>,
    radio_gen: AtomicU64,
    // Display telemetry
    now_playing: Mutex<String>,
    radio_status: Mutex<String>,
    // Combat layer: a looping battle track that takes over from the music while the player fights
    combat_active: AtomicBool,
    combat_pcm: Mutex<Option<Arc<Vec<i16>>>>,
    stinger_victory: Mutex<Option<Arc<Vec<i16>>>>,
    stinger_defeat: Mutex<Option<Arc<Vec<i16>>>>,
}

#[derive(Resource)]
pub struct SoundSystem {
    pub settings: AudioSettings,
    shared: Arc<AudioSharedState>,
    stop_flag: Arc<AtomicBool>,
    active_radio_key: Option<(MusicSource, String)>,
}

fn audio_settings_path() -> PathBuf {
    xdg_app_data_dir().join("audio_settings.json")
}

fn load_audio_settings() -> AudioSettings {
    let p = audio_settings_path();
    if let Ok(text) = fs::read_to_string(p) {
        if let Ok(cfg) = serde_json::from_str::<AudioSettings>(&text) {
            return cfg;
        }
    }
    AudioSettings::default()
}

fn save_audio_settings(settings: &AudioSettings) {
    let p = audio_settings_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(p, json);
    }
}

fn expand_tilde(path_str: &str) -> PathBuf {
    let trimmed = path_str.trim();
    let home_os = || std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    if let Some(rest) = trimmed.strip_prefix("~/").or_else(|| trimmed.strip_prefix("~\\")) {
        if let Some(home) = home_os() {
            return PathBuf::from(home).join(rest);
        }
    } else if trimmed == "~" {
        if let Some(home) = home_os() {
            return PathBuf::from(home);
        }
    }
    PathBuf::from(trimmed)
}

fn scan_music_directory(dir: &Path) -> Result<Vec<TrackEntry>, String> {
    if !dir.exists() {
        return Err(format!("Folder does not exist: {}", dir.display()));
    }
    if !dir.is_dir() {
        return Err(format!("Path is not a directory: {}", dir.display()));
    }
    let mut found = Vec::new();
    collect_audio_files(dir, 0, &mut found);
    found.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(found)
}

fn collect_audio_files(dir: &Path, depth: usize, out: &mut Vec<TrackEntry>) {
    if depth > 2 || out.len() >= 500 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_audio_files(&path, depth + 1, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let ext_low = ext.to_ascii_lowercase();
            if matches!(ext_low.as_str(), "ogg" | "mp3" | "wav") {
                let title = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Track")
                    .replace('_', " ");
                out.push(TrackEntry { path, title });
                if out.len() >= 500 {
                    break;
                }
            }
        }
    }
}

fn build_builtin_playlist(sounds_dir: &Path) -> Vec<TrackEntry> {
    let specs = [
        ("music_old_tower_inn.ogg", "The Old Tower Inn"),
        ("music_market_day.ogg", "Market Day"),
        ("music_minstrel_dance.ogg", "Minstrel Dance"),
        ("music_bards_tale.ogg", "The Bard's Tale"),
        ("music_exploration.ogg", "Exploration"),
        ("music_harvest_season.ogg", "Harvest Season"),
        ("music_kings_feast.ogg", "King's Feast"),
        ("music_rejoicing.ogg", "Rejoicing"),
        ("music_rising_moon.ogg", "Rising Moon"),
        ("music_lament.ogg", "Lament for a Warrior's Soul"),
    ];
    let mut out = Vec::new();
    for (file, title) in specs {
        let p = sounds_dir.join(file);
        if p.exists() {
            out.push(TrackEntry {
                path: p,
                title: title.to_string(),
            });
        }
    }
    out
}

impl SoundSystem {
    pub fn initialize(assets_dir: &Path) -> Self {
        cleanup_legacy_generated_audio();

        let settings = load_audio_settings();
        let sounds_dir = assets_dir.join("sounds");
        let builtin_playlist = build_builtin_playlist(&sounds_dir);

        let initial_custom = if !settings.custom_music_dir.trim().is_empty() {
            scan_music_directory(&expand_tilde(&settings.custom_music_dir)).unwrap_or_default()
        } else {
            Vec::new()
        };

        let sfx_banks = [
            Arc::new(synth_ui_click()),
            Arc::new(synth_build_place()),
            Arc::new(synth_demolish()),
            Arc::new(synth_coin_chime()),
            Arc::new(synth_tier_upgrade()),
            Arc::new(synth_raid_horn()),
            Arc::new(synth_thunder()),
            Arc::new(synth_fire_bell()),
            Arc::new(synth_fever_chime()),
            Arc::new(synth_cathedral_bells()),
        ];

        let levels = MixerLevels {
            master_muted: settings.master_muted,
            master_vol: settings.master_volume,
            ocean_enabled: settings.ocean_enabled,
            ocean_vol: settings.ocean_volume,
            music_enabled: settings.music_enabled,
            music_vol: settings.music_volume,
            music_source: settings.music_source,
        };

        let shared = Arc::new(AudioSharedState {
            levels: Mutex::new(levels),
            sfx_queue: Mutex::new(VecDeque::new()),
            sfx_banks,
            rain_level: AtomicU32::new(0),
            last_market_chime: Mutex::new(None),
            builtin_playlist,
            custom_playlist: Mutex::new(initial_custom),
            track_skip_delta: Mutex::new(0),
            track_reload_gen: AtomicU64::new(1),
            radio_ring: Mutex::new(VecDeque::new()),
            radio_gen: AtomicU64::new(0),
            now_playing: Mutex::new("Starting audio...".to_string()),
            radio_status: Mutex::new("Idle".to_string()),
            combat_active: AtomicBool::new(false),
            combat_pcm: Mutex::new(None),
            stinger_victory: Mutex::new(None),
            stinger_defeat: Mutex::new(None),
        });
        let stop_flag = Arc::new(AtomicBool::new(false));

        // Decode the combat cues off the main thread; they are only needed once a fight starts.
        {
            let shared = Arc::clone(&shared);
            let dir = sounds_dir.clone();
            std::thread::spawn(move || {
                for (file, slot) in [
                    ("music_battle.ogg", &shared.combat_pcm),
                    ("music_victory_theme.ogg", &shared.stinger_victory),
                    ("music_defeat_theme.ogg", &shared.stinger_defeat),
                ] {
                    if let Ok(pcm) = decode_ogg_stereo_44100(&dir.join(file)) {
                        if pcm.len() >= 2 {
                            if let Ok(mut guard) = slot.lock() {
                                *guard = Some(Arc::new(pcm));
                            }
                        }
                    }
                }
            });
        }

        spawn_audio_engine_thread(sounds_dir, Arc::clone(&shared), Arc::clone(&stop_flag));

        let mut sys = Self {
            settings,
            shared,
            stop_flag,
            active_radio_key: None,
        };
        sys.reconcile_radio_worker();
        sys
    }

    pub fn play(&self, fx: SoundEffect) {
        if self.settings.master_muted || self.settings.master_volume <= 0.001 {
            return;
        }
        let master = self.settings.master_volume.clamp(0.0, 1.0);
        let (idx, base_gain) = match fx {
            SoundEffect::UiClick => {
                if !self.settings.ui_build_sfx_enabled {
                    return;
                }
                (0, 0.34 * self.settings.ui_build_sfx_volume)
            }
            SoundEffect::BuildPlace => {
                if !self.settings.ui_build_sfx_enabled {
                    return;
                }
                (1, 0.52 * self.settings.ui_build_sfx_volume)
            }
            SoundEffect::Demolish => {
                if !self.settings.ui_build_sfx_enabled {
                    return;
                }
                (2, 0.48 * self.settings.ui_build_sfx_volume)
            }
            SoundEffect::CoinChime => {
                if !self.settings.ui_build_sfx_enabled {
                    return;
                }
                (3, 0.34 * self.settings.ui_build_sfx_volume)
            }
            SoundEffect::MarketSaleChime => {
                if !self.settings.market_chimes_enabled {
                    return;
                }
                // Rate-limit passive stall chimes to at most 1 every 3.5 seconds so big towns never spam
                if let Ok(mut last) = self.shared.last_market_chime.lock() {
                    let now = Instant::now();
                    if let Some(prev) = *last {
                        if now.duration_since(prev) < Duration::from_millis(3500) {
                            return;
                        }
                    }
                    *last = Some(now);
                }
                (3, 0.28 * self.settings.market_chimes_volume)
            }
            SoundEffect::TierUpgrade => {
                if !self.settings.alerts_sfx_enabled {
                    return;
                }
                (4, 0.56 * self.settings.alerts_sfx_volume)
            }
            SoundEffect::RaidHorn => {
                if !self.settings.alerts_sfx_enabled {
                    return;
                }
                (5, 0.54 * self.settings.alerts_sfx_volume)
            }
            SoundEffect::Thunder => {
                if !self.settings.ocean_enabled {
                    return;
                }
                (6, 0.62 * self.settings.ocean_volume)
            }
            SoundEffect::FireBell => {
                if !self.settings.alerts_sfx_enabled {
                    return;
                }
                (7, 0.46 * self.settings.alerts_sfx_volume)
            }
            SoundEffect::FeverChime => {
                if !self.settings.alerts_sfx_enabled {
                    return;
                }
                (8, 0.50 * self.settings.alerts_sfx_volume)
            }
            SoundEffect::CathedralBells => {
                if !self.settings.alerts_sfx_enabled {
                    return;
                }
                (9, 0.52 * self.settings.alerts_sfx_volume)
            }
        };

        let gain = (base_gain * master).clamp(0.0, 1.0);
        if gain <= 0.002 {
            return;
        }
        if let Ok(mut q) = self.shared.sfx_queue.lock() {
            if q.len() < 16 {
                q.push_back(ActiveSfx {
                    samples: Arc::clone(&self.shared.sfx_banks[idx]),
                    cursor: 0,
                    gain,
                });
            }
        }
    }

    /// How hard it is raining (0 to 1); the mixer blends in a rain hiss with the sea ambience.
    pub fn set_rain(&self, level: f32) {
        self.shared
            .rain_level
            .store(level.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// Tells the mixer whether the player is in a fight; battle music then replaces the playlist.
    pub fn set_combat(&self, active: bool) {
        self.shared.combat_active.store(active, Ordering::Relaxed);
    }

    /// Plays the victory or defeat cue once, at music volume.
    pub fn play_stinger(&self, victory: bool) {
        if self.settings.master_muted || !self.settings.music_enabled {
            return;
        }
        let gain = (0.48 * self.settings.music_volume * self.settings.master_volume).clamp(0.0, 1.0);
        if gain <= 0.002 {
            return;
        }
        let slot = if victory {
            &self.shared.stinger_victory
        } else {
            &self.shared.stinger_defeat
        };
        let Some(samples) = slot.lock().ok().and_then(|g| g.clone()) else {
            return;
        };
        if let Ok(mut q) = self.shared.sfx_queue.lock() {
            q.push_back(ActiveSfx {
                samples,
                cursor: 0,
                gain,
            });
        }
    }

    pub fn sync_toggles(&mut self) {
        if let Ok(mut lv) = self.shared.levels.lock() {
            lv.master_muted = self.settings.master_muted;
            lv.master_vol = self.settings.master_volume.clamp(0.0, 1.0);
            lv.ocean_enabled = self.settings.ocean_enabled;
            lv.ocean_vol = self.settings.ocean_volume.clamp(0.0, 1.0);
            lv.music_enabled = self.settings.music_enabled;
            lv.music_vol = self.settings.music_volume.clamp(0.0, 1.0);
            lv.music_source = self.settings.music_source;
        }
        self.reconcile_radio_worker();
    }

    pub fn sync_and_save(&mut self) {
        self.sync_toggles();
        save_audio_settings(&self.settings);
    }

    pub fn set_music_source(&mut self, source: MusicSource) {
        if self.settings.music_source != source {
            self.settings.music_source = source;
            self.shared.track_reload_gen.fetch_add(1, Ordering::Relaxed);
            self.sync_and_save();
        }
    }

    pub fn next_track(&self) {
        if let Ok(mut d) = self.shared.track_skip_delta.lock() {
            *d += 1;
        }
    }

    pub fn prev_track(&self) {
        if let Ok(mut d) = self.shared.track_skip_delta.lock() {
            *d -= 1;
        }
    }

    pub fn reload_custom_folder(&mut self) -> Result<usize, String> {
        let expanded = expand_tilde(&self.settings.custom_music_dir);
        let tracks = scan_music_directory(&expanded)?;
        let count = tracks.len();
        if count == 0 {
            return Err(format!(
                "No .ogg, .mp3, or .wav files found in {}",
                expanded.display()
            ));
        }
        if let Ok(mut guard) = self.shared.custom_playlist.lock() {
            *guard = tracks;
        }
        self.settings.music_source = MusicSource::CustomFolder;
        self.settings.music_enabled = true;
        self.shared.track_reload_gen.fetch_add(1, Ordering::Relaxed);
        self.sync_and_save();
        Ok(count)
    }

    pub fn reconnect_radio(&mut self) {
        self.active_radio_key = None;
        self.reconcile_radio_worker();
    }

    pub fn now_playing(&self) -> String {
        self.shared
            .now_playing
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn radio_status(&self) -> String {
        self.shared
            .radio_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn custom_track_count(&self) -> usize {
        self.shared
            .custom_playlist
            .lock()
            .map(|v| v.len())
            .unwrap_or(0)
    }

    pub fn builtin_track_count(&self) -> usize {
        self.shared.builtin_playlist.len()
    }

    fn desired_radio_stream(&self) -> Option<(MusicSource, String, Option<String>)> {
        if self.settings.master_muted || !self.settings.music_enabled {
            return None;
        }
        match self.settings.music_source {
            MusicSource::OldForgeRadioGlobal => Some((
                MusicSource::OldForgeRadioGlobal,
                OLD_FORGE_RADIO_GLOBAL_STREAM.to_string(),
                Some(OLD_FORGE_RADIO_GLOBAL_API.to_string()),
            )),
            MusicSource::OldForgeRadioUk => Some((
                MusicSource::OldForgeRadioUk,
                OLD_FORGE_RADIO_UK_STREAM.to_string(),
                Some(OLD_FORGE_RADIO_UK_API.to_string()),
            )),
            MusicSource::CustomRadioUrl => {
                let url = self.settings.custom_radio_url.trim().to_string();
                if url.starts_with("http://") || url.starts_with("https://") {
                    Some((MusicSource::CustomRadioUrl, url, None))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn reconcile_radio_worker(&mut self) {
        let desired = self.desired_radio_stream();
        let desired_key = desired.as_ref().map(|(s, u, _)| (*s, u.clone()));
        if desired_key == self.active_radio_key {
            return;
        }

        // Stop any existing radio worker cleanly by bumping generation and flushing ring buffer
        let new_gen = self.shared.radio_gen.fetch_add(1, Ordering::SeqCst) + 1;
        if let Ok(mut ring) = self.shared.radio_ring.lock() {
            ring.clear();
        }
        self.active_radio_key = desired_key;

        if let Some((source, stream_url, api_url)) = desired {
            let shared = Arc::clone(&self.shared);
            let stop_flag = Arc::clone(&self.stop_flag);
            spawn_radio_stream_worker(source, stream_url, api_url, new_gen, shared, stop_flag);
        } else if let Ok(mut st) = self.shared.radio_status.lock() {
            *st = "Idle".to_string();
        }
    }
}

impl Drop for SoundSystem {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

pub fn tick_sound_system(mut sound: ResMut<SoundSystem>) {
    sound.sync_toggles();
}

/// Remove old procedural/fallback WAV caches so users don't carry unused files.
fn cleanup_legacy_generated_audio() {
    for legacy in ["soundpack", "audio_cache"] {
        let dir = xdg_app_data_dir().join(legacy);
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
    }
}

fn spawn_radio_stream_worker(
    source: MusicSource,
    stream_url: String,
    api_url: Option<String>,
    my_gen: u64,
    shared: Arc<AudioSharedState>,
    stop_flag: Arc<AtomicBool>,
) {
    let station_label = match source {
        MusicSource::OldForgeRadioGlobal => "Old Forge Radio (Global)",
        MusicSource::OldForgeRadioUk => "Old Forge Radio (UK)",
        _ => "Custom Radio Stream",
    };

    // Optional AzuraCast Now-Playing poller thread
    if let Some(api) = api_url {
        let shared_meta = Arc::clone(&shared);
        let stop_meta = Arc::clone(&stop_flag);
        let label = station_label.to_string();
        std::thread::Builder::new()
            .name("archipelago-radio-meta".into())
            .spawn(move || {
                while !stop_meta.load(Ordering::Relaxed)
                    && shared_meta.radio_gen.load(Ordering::Relaxed) == my_gen
                {
                    if let Some(track_line) = fetch_azuracast_now_playing(&api) {
                        if shared_meta.radio_gen.load(Ordering::Relaxed) == my_gen {
                            if let Ok(mut np) = shared_meta.now_playing.lock() {
                                *np = format!("{} — {}", label, track_line);
                            }
                        }
                    }
                    for _ in 0..250 {
                        if stop_meta.load(Ordering::Relaxed)
                            || shared_meta.radio_gen.load(Ordering::Relaxed) != my_gen
                        {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(100));
                    }
                }
            })
            .ok();
    }

    // Live HTTP MP3 stream reader + pure-Rust frame decoder
    std::thread::Builder::new()
        .name("archipelago-radio-stream".into())
        .spawn(move || {
            let agent = ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(10))
                .timeout_read(Duration::from_secs(15))
                .build();

            while !stop_flag.load(Ordering::Relaxed)
                && shared.radio_gen.load(Ordering::Relaxed) == my_gen
            {
                if let Ok(mut st) = shared.radio_status.lock() {
                    *st = format!("Connecting to {}...", station_label);
                }
                if let Ok(mut np) = shared.now_playing.lock() {
                    if !np.starts_with(station_label) {
                        *np = format!("{} (buffering...)", station_label);
                    }
                }

                match agent
                    .get(&stream_url)
                    .set("User-Agent", "Archipelago/0.2")
                    .call()
                {
                    Ok(resp) => {
                        if let Ok(mut st) = shared.radio_status.lock() {
                            *st = format!("Streaming live ({})", station_label);
                        }
                        let mut reader = resp.into_reader();
                        let mut decoder = Mp3RawDecoder::new();
                        let mut pcm_buf = [0i16; MAX_SAMPLES_PER_FRAME];
                        let mut net_buf: Vec<u8> = Vec::with_capacity(32768);
                        let mut chunk = [0u8; 8192];

                        while !stop_flag.load(Ordering::Relaxed)
                            && shared.radio_gen.load(Ordering::Relaxed) == my_gen
                        {
                            // Backpressure so the audio ring buffer stays around ~1.5s–2.5s
                            let buffered = shared.radio_ring.lock().map_or(0, |r| r.len());
                            if buffered > (SAMPLE_RATE as usize * 2 * 2) {
                                std::thread::sleep(Duration::from_millis(35));
                                continue;
                            }

                            match reader.read(&mut chunk) {
                                Ok(0) => break,
                                Ok(n) => {
                                    net_buf.extend_from_slice(&chunk[..n]);
                                    while net_buf.len() >= 4096 {
                                        if let Some((frame, consumed)) =
                                            decoder.next(&net_buf, &mut pcm_buf)
                                        {
                                            if let Mp3Frame::Audio(audio) = frame {
                                                let stereo = normalize_to_stereo_44100(
                                                    audio.samples(),
                                                    audio.channels() as usize,
                                                    audio.sample_rate(),
                                                );
                                                if let Ok(mut ring) = shared.radio_ring.lock() {
                                                    ring.extend(stereo);
                                                    let max_cap = SAMPLE_RATE as usize * 2 * 4;
                                                    while ring.len() > max_cap {
                                                        ring.pop_front();
                                                    }
                                                }
                                            }
                                            let drain_n = consumed.min(net_buf.len());
                                            net_buf.drain(..drain_n);
                                        } else {
                                            let skip = net_buf.len().min(256);
                                            net_buf.drain(..skip);
                                            break;
                                        }
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                    }
                    Err(ureq::Error::Status(451, _)) => {
                        if let Ok(mut st) = shared.radio_status.lock() {
                            *st = "UK-only stream (HTTP 451) — switch to Old Forge Radio Global"
                                .to_string();
                        }
                        if let Ok(mut np) = shared.now_playing.lock() {
                            *np = "Old Forge Radio UK unavailable outside UK (use Global)"
                                .to_string();
                        }
                        return;
                    }
                    Err(e) => {
                        if let Ok(mut st) = shared.radio_status.lock() {
                            *st = format!("Stream error ({e}) — retrying...");
                        }
                    }
                }

                for _ in 0..30 {
                    if stop_flag.load(Ordering::Relaxed)
                        || shared.radio_gen.load(Ordering::Relaxed) != my_gen
                    {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        })
        .ok();
}

fn fetch_azuracast_now_playing(api_url: &str) -> Option<String> {
    let resp = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(6))
        .build()
        .get(api_url)
        .set("User-Agent", "Archipelago/0.2")
        .call()
        .ok()?;
    let val: serde_json::Value = resp.into_json().ok()?;
    let song = val.get("now_playing")?.get("song")?;
    let artist = song.get("artist").and_then(|v| v.as_str()).unwrap_or("").trim();
    let title = song.get("title").and_then(|v| v.as_str()).unwrap_or("").trim();
    if !artist.is_empty() && !title.is_empty() {
        Some(format!("{} · {}", artist, title))
    } else if !title.is_empty() {
        Some(title.to_string())
    } else {
        None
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
                run_cpal_pcm_stream_loop(sounds_dir, shared, stop_flag);
            }
        })
        .ok();
}

/// Real-time 44.1 kHz stereo PCM software mixer shared across Linux, Windows, and macOS.
struct PcmMixer {
    ocean: Vec<i16>,
    loaded_track: Arc<Mutex<Option<(u64, String, Vec<i16>)>>>,
    load_ticket: Arc<AtomicU64>,
    ocean_cursor: usize,
    ocean_fade: f32,
    rain_fade: f32,
    rain_noise: RainNoise,
    music_fade: f32,
    combat_pcm: Option<Arc<Vec<i16>>>,
    combat_cursor: usize,
    combat_fade: f32,
    active_sfx: Vec<ActiveSfx>,
    cur_source: Option<MusicSource>,
    last_reload_gen: u64,
    track_idx: usize,
    cur_track_pcm: Vec<i16>,
    cur_track_cursor: usize,
    pending_ticket: u64,
}

impl PcmMixer {
    fn new(sounds_dir: &Path) -> Self {
        let ocean =
            decode_ogg_stereo_44100(&sounds_dir.join("ocean_ambience.ogg")).unwrap_or_default();
        Self {
            ocean,
            loaded_track: Arc::new(Mutex::new(None)),
            load_ticket: Arc::new(AtomicU64::new(0)),
            ocean_cursor: 0,
            ocean_fade: 0.0,
            rain_fade: 0.0,
            rain_noise: RainNoise::default(),
            music_fade: 0.0,
            combat_pcm: None,
            combat_cursor: 0,
            combat_fade: 0.0,
            active_sfx: Vec::new(),
            cur_source: None,
            last_reload_gen: 0,
            track_idx: 0,
            cur_track_pcm: Vec::new(),
            cur_track_cursor: 0,
            pending_ticket: 0,
        }
    }

    fn request_track_decode(&self, entry: TrackEntry, np_slot: &Arc<AudioSharedState>) -> u64 {
        let my_ticket = self.load_ticket.fetch_add(1, Ordering::SeqCst) + 1;
        if let Ok(mut np) = np_slot.now_playing.lock() {
            *np = format!("Loading: {}...", entry.title);
        }
        let slot_c = Arc::clone(&self.loaded_track);
        let ticket_c = Arc::clone(&self.load_ticket);
        let shared_c = Arc::clone(np_slot);
        std::thread::spawn(move || {
            if let Ok(pcm) = decode_audio_file_stereo_44100(&entry.path) {
                if !pcm.is_empty() && ticket_c.load(Ordering::Relaxed) == my_ticket {
                    if let Ok(mut g) = slot_c.lock() {
                        *g = Some((my_ticket, entry.title.clone(), pcm));
                    }
                    if let Ok(mut np) = shared_c.now_playing.lock() {
                        *np = entry.title;
                    }
                }
            }
        });
        my_ticket
    }

    fn mix_stereo_44100(&mut self, shared: &Arc<AudioSharedState>, out: &mut [(i16, i16)]) {
        let levels = shared
            .levels
            .lock()
            .map(|g| *g)
            .unwrap_or(MixerLevels {
                master_muted: false,
                master_vol: 0.85,
                ocean_enabled: true,
                ocean_vol: 0.55,
                music_enabled: true,
                music_vol: 0.72,
                music_source: MusicSource::BuiltInMedieval,
            });

        if let Ok(mut q) = shared.sfx_queue.lock() {
            while let Some(sfx) = q.pop_front() {
                self.active_sfx.push(sfx);
            }
        }

        let reload_gen = shared.track_reload_gen.load(Ordering::Relaxed);
        let skip_delta = shared
            .track_skip_delta
            .lock()
            .map(|mut d| {
                let v = *d;
                *d = 0;
                v
            })
            .unwrap_or(0);

        let source_changed =
            self.cur_source != Some(levels.music_source) || reload_gen != self.last_reload_gen;
        if source_changed {
            self.cur_source = Some(levels.music_source);
            self.last_reload_gen = reload_gen;
            self.track_idx = 0;
            self.cur_track_pcm.clear();
            self.cur_track_cursor = 0;
            self.pending_ticket = 0;
        }

        if !levels.music_source.is_radio() && levels.music_enabled && !levels.master_muted {
            let playlist: Vec<TrackEntry> = match levels.music_source {
                MusicSource::BuiltInMedieval => shared.builtin_playlist.clone(),
                MusicSource::CustomFolder => shared
                    .custom_playlist
                    .lock()
                    .map(|v| v.clone())
                    .unwrap_or_default(),
                _ => Vec::new(),
            };

            if playlist.is_empty() {
                self.cur_track_pcm.clear();
                if let Ok(mut np) = shared.now_playing.lock() {
                    *np = if levels.music_source == MusicSource::CustomFolder {
                        "No folder loaded (choose a music folder)".to_string()
                    } else {
                        "No built-in tracks found".to_string()
                    };
                }
            } else {
                if skip_delta != 0 {
                    let len = playlist.len() as isize;
                    self.track_idx = ((self.track_idx as isize + skip_delta as isize)
                        .rem_euclid(len)) as usize;
                    self.cur_track_pcm.clear();
                    self.cur_track_cursor = 0;
                    self.pending_ticket = 0;
                }

                if self.pending_ticket != 0 {
                    if let Ok(mut slot) = self.loaded_track.lock() {
                        if let Some((tkt, _title, pcm)) = slot.take() {
                            if tkt == self.pending_ticket {
                                self.cur_track_pcm = pcm;
                                self.cur_track_cursor = 0;
                                self.pending_ticket = 0;
                            }
                        }
                    }
                }

                if self.cur_track_pcm.is_empty() && self.pending_ticket == 0 {
                    let entry = playlist[self.track_idx % playlist.len()].clone();
                    self.pending_ticket = self.request_track_decode(entry, shared);
                }
            }
        }

        let master = if levels.master_muted {
            0.0
        } else {
            levels.master_vol
        };
        let target_ocean = if levels.ocean_enabled {
            0.30 * levels.ocean_vol * master
        } else {
            0.0
        };
        let target_rain = if levels.ocean_enabled {
            0.34 * levels.ocean_vol
                * master
                * f32::from_bits(shared.rain_level.load(Ordering::Relaxed))
        } else {
            0.0
        };
        let target_music = if levels.music_enabled {
            0.48 * levels.music_vol * master
        } else {
            0.0
        };

        let mut radio_guard = if levels.music_source.is_radio() {
            shared.radio_ring.lock().ok()
        } else {
            None
        };

        let mut finished_track = false;

        if self.combat_pcm.is_none() {
            self.combat_pcm = shared.combat_pcm.lock().ok().and_then(|g| g.clone());
        }
        let combat_target = if shared.combat_active.load(Ordering::Relaxed)
            && self.combat_pcm.as_ref().is_some_and(|p| p.len() >= 2)
        {
            1.0
        } else {
            0.0
        };

        for slot in out.iter_mut() {
            self.ocean_fade += (target_ocean - self.ocean_fade) * 0.0012;
            self.music_fade += (target_music - self.music_fade) * 0.0015;
            self.combat_fade += (combat_target - self.combat_fade) * 0.00002;
            let duck = 1.0 - self.combat_fade;

            let mut l: f32 = 0.0;
            let mut r: f32 = 0.0;

            if self.ocean.len() >= 2 && self.ocean_fade > 0.0005 {
                l += self.ocean[self.ocean_cursor] as f32 * self.ocean_fade;
                r += self.ocean[self.ocean_cursor + 1] as f32 * self.ocean_fade;
                self.ocean_cursor += 2;
                if self.ocean_cursor >= self.ocean.len() {
                    self.ocean_cursor = 0;
                }
            }

            if self.music_fade > 0.0005 {
                if levels.music_source.is_radio() {
                    if let Some(ref mut ring) = radio_guard {
                        if ring.len() >= 2 {
                            let sl = ring.pop_front().unwrap_or(0) as f32;
                            let sr = ring.pop_front().unwrap_or(0) as f32;
                            l += sl * self.music_fade * duck;
                            r += sr * self.music_fade * duck;
                        }
                    }
                } else if self.cur_track_pcm.len() >= 2
                    && self.cur_track_cursor + 1 < self.cur_track_pcm.len()
                {
                    let fade_samples = (SAMPLE_RATE as usize * 2) * 2;
                    let mut env = self.music_fade * duck;
                    if self.cur_track_cursor < fade_samples {
                        env *= self.cur_track_cursor as f32 / fade_samples as f32;
                    } else if self.cur_track_cursor + fade_samples > self.cur_track_pcm.len() {
                        let rem = self
                            .cur_track_pcm
                            .len()
                            .saturating_sub(self.cur_track_cursor);
                        env *= rem as f32 / fade_samples as f32;
                    }
                    l += self.cur_track_pcm[self.cur_track_cursor] as f32 * env;
                    r += self.cur_track_pcm[self.cur_track_cursor + 1] as f32 * env;
                    self.cur_track_cursor += 2;
                    if self.cur_track_cursor + 1 >= self.cur_track_pcm.len() {
                        finished_track = true;
                    }
                }
            }

            if self.combat_fade > 0.0005 {
                if let Some(pcm) = &self.combat_pcm {
                    let g = self.music_fade * self.combat_fade;
                    l += pcm[self.combat_cursor] as f32 * g;
                    r += pcm[self.combat_cursor + 1] as f32 * g;
                    self.combat_cursor += 2;
                    if self.combat_cursor + 1 >= pcm.len() {
                        self.combat_cursor = 0;
                    }
                }
            } else if combat_target == 0.0 {
                self.combat_cursor = 0;
            }

            self.rain_fade += (target_rain - self.rain_fade) * 0.0004;
            if self.rain_fade > 0.0005 {
                let (rl, rr) = self.rain_noise.next();
                l += rl * 24000.0 * self.rain_fade;
                r += rr * 24000.0 * self.rain_fade;
            }

            if !levels.master_muted && !self.active_sfx.is_empty() {
                for sfx in &mut self.active_sfx {
                    if sfx.cursor + 1 < sfx.samples.len() {
                        l += sfx.samples[sfx.cursor] as f32 * sfx.gain;
                        r += sfx.samples[sfx.cursor + 1] as f32 * sfx.gain;
                        sfx.cursor += 2;
                    }
                }
            }

            let li = l.clamp(-32767.0, 32767.0) as i16;
            let ri = r.clamp(-32767.0, 32767.0) as i16;
            *slot = (li, ri);
        }
        drop(radio_guard);

        if finished_track {
            let playlist_len = match levels.music_source {
                MusicSource::BuiltInMedieval => shared.builtin_playlist.len(),
                MusicSource::CustomFolder => {
                    shared.custom_playlist.lock().map_or(0, |v| v.len())
                }
                _ => 0,
            };
            if playlist_len > 0 {
                self.track_idx = (self.track_idx + 1) % playlist_len;
            }
            self.cur_track_pcm.clear();
            self.cur_track_cursor = 0;
            self.pending_ticket = 0;
        }

        self.active_sfx.retain(|s| s.cursor + 1 < s.samples.len());
    }
}

/// Zero-allocation streaming resampler adapting 44.1 kHz stereo mixer frames to any output device rate.
#[cfg_attr(target_os = "linux", allow(dead_code))]
struct DeviceResampler {
    mixer: PcmMixer,
    step: f64,
    frac: f64,
    prev: (f32, f32),
    curr: (f32, f32),
    primed: bool,
    src_buf: Vec<(i16, i16)>,
    src_pos: usize,
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
impl DeviceResampler {
    fn new(mixer: PcmMixer, device_sample_rate: u32) -> Self {
        let rate = device_sample_rate.max(8000) as f64;
        Self {
            mixer,
            step: SAMPLE_RATE as f64 / rate,
            frac: 0.0,
            prev: (0.0, 0.0),
            curr: (0.0, 0.0),
            primed: false,
            src_buf: vec![(0, 0); 512],
            src_pos: 512,
        }
    }

    fn pull_source_sample(&mut self, shared: &Arc<AudioSharedState>) -> (f32, f32) {
        if self.src_pos >= self.src_buf.len() {
            self.mixer.mix_stereo_44100(shared, &mut self.src_buf);
            self.src_pos = 0;
        }
        let (li, ri) = self.src_buf[self.src_pos];
        self.src_pos += 1;
        (li as f32 / 32768.0, ri as f32 / 32768.0)
    }

    fn next_stereo_f32(&mut self, shared: &Arc<AudioSharedState>) -> (f32, f32) {
        if !self.primed {
            self.prev = self.pull_source_sample(shared);
            self.curr = self.pull_source_sample(shared);
            self.primed = true;
        }
        let t = self.frac as f32;
        let l = self.prev.0 + (self.curr.0 - self.prev.0) * t;
        let r = self.prev.1 + (self.curr.1 - self.prev.1) * t;

        self.frac += self.step;
        while self.frac >= 1.0 {
            self.frac -= 1.0;
            self.prev = self.curr;
            self.curr = self.pull_source_sample(shared);
        }
        (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0))
    }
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
                "--client-name=Archipelago",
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

    let mut mixer = PcmMixer::new(&sounds_dir);
    let mut frames = vec![(0i16, 0i16); CHUNK_FRAMES];
    let mut byte_buf = vec![0u8; CHUNK_FRAMES * 4];

    let chunk_dur = Duration::from_secs_f64(CHUNK_FRAMES as f64 / SAMPLE_RATE as f64);
    let mut next_deadline = Instant::now();

    while !stop_flag.load(Ordering::Relaxed) {
        mixer.mix_stereo_44100(&shared, &mut frames);
        for (i, &(li, ri)) in frames.iter().enumerate() {
            let bi = i * 4;
            byte_buf[bi..bi + 2].copy_from_slice(&li.to_le_bytes());
            byte_buf[bi + 2..bi + 4].copy_from_slice(&ri.to_le_bytes());
        }

        if stdin.write_all(&byte_buf).is_err() {
            break;
        }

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
fn run_cpal_pcm_stream_loop(
    sounds_dir: PathBuf,
    shared: Arc<AudioSharedState>,
    stop_flag: Arc<AtomicBool>,
) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

    let host = cpal::default_host();
    let Some(device) = host.default_output_device() else {
        return;
    };
    let Ok(supported) = device.default_output_config() else {
        return;
    };

    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let resampler = DeviceResampler::new(PcmMixer::new(&sounds_dir), config.sample_rate);

    let stream_res = match sample_format {
        cpal::SampleFormat::F32 => build_cpal_mixer_stream::<f32>(&device, config, resampler, shared),
        cpal::SampleFormat::I16 => build_cpal_mixer_stream::<i16>(&device, config, resampler, shared),
        cpal::SampleFormat::U16 => build_cpal_mixer_stream::<u16>(&device, config, resampler, shared),
        cpal::SampleFormat::I32 => build_cpal_mixer_stream::<i32>(&device, config, resampler, shared),
        cpal::SampleFormat::U32 => build_cpal_mixer_stream::<u32>(&device, config, resampler, shared),
        cpal::SampleFormat::F64 => build_cpal_mixer_stream::<f64>(&device, config, resampler, shared),
        cpal::SampleFormat::I8 => build_cpal_mixer_stream::<i8>(&device, config, resampler, shared),
        cpal::SampleFormat::U8 => build_cpal_mixer_stream::<u8>(&device, config, resampler, shared),
        _ => return,
    };

    let Ok(stream) = stream_res else {
        return;
    };
    if stream.play().is_err() {
        return;
    }

    while !stop_flag.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(not(target_os = "linux"))]
fn build_cpal_mixer_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut resampler: DeviceResampler,
    shared: Arc<AudioSharedState>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    use cpal::traits::DeviceTrait;

    let channels = (config.channels as usize).max(1);
    device.build_output_stream(
        config,
        move |output: &mut [T], _: &cpal::OutputCallbackInfo| {
            let zero = T::from_sample(0.0);
            for frame in output.chunks_mut(channels) {
                let (l, r) = resampler.next_stereo_f32(&shared);
                if frame.len() == 1 {
                    frame[0] = T::from_sample((l + r) * 0.5);
                } else {
                    frame[0] = T::from_sample(l);
                    frame[1] = T::from_sample(r);
                    for extra in &mut frame[2..] {
                        *extra = zero;
                    }
                }
            }
        },
        |_err| {},
        None,
    )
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

pub fn decode_audio_file_stereo_44100(path: &Path) -> Result<Vec<i16>, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "ogg" => decode_ogg_stereo_44100(path),
        "mp3" => decode_mp3_stereo_44100(path),
        "wav" => decode_wav_stereo_44100(path),
        _ => Err(format!("unsupported audio format: {}", path.display())),
    }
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
        push_interleaved_stereo(&pkt, channels, &mut raw);
    }

    Ok(resample_stereo(raw, src_rate))
}

pub fn decode_mp3_stereo_44100(path: &Path) -> Result<Vec<i16>, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut decoder = Mp3Decoder::new(&bytes);
    let mut out = Vec::new();
    while let Some(frame) = decoder.next() {
        if let Mp3Frame::Audio(audio) = frame {
            let chunk = normalize_to_stereo_44100(
                audio.samples(),
                audio.channels() as usize,
                audio.sample_rate(),
            );
            out.extend_from_slice(&chunk);
        }
    }
    if out.is_empty() {
        return Err(format!("no MP3 audio frames decoded from {}", path.display()));
    }
    Ok(out)
}

pub fn decode_wav_stereo_44100(path: &Path) -> Result<Vec<i16>, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(format!("not a RIFF WAVE file: {}", path.display()));
    }
    let mut channels = 2usize;
    let mut src_rate = SAMPLE_RATE;
    let mut bits_per_sample = 16u16;
    let mut pos = 12usize;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let sz = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let body_start = pos + 8;
        let body_end = (body_start + sz).min(bytes.len());
        if id == b"fmt " && body_end - body_start >= 16 {
            let fmt_tag = u16::from_le_bytes([bytes[body_start], bytes[body_start + 1]]);
            if fmt_tag != 1 {
                return Err("only uncompressed PCM WAV is supported".into());
            }
            channels = u16::from_le_bytes([bytes[body_start + 2], bytes[body_start + 3]]) as usize;
            src_rate = u32::from_le_bytes([
                bytes[body_start + 4],
                bytes[body_start + 5],
                bytes[body_start + 6],
                bytes[body_start + 7],
            ]);
            bits_per_sample =
                u16::from_le_bytes([bytes[body_start + 14], bytes[body_start + 15]]);
        } else if id == b"data" {
            data_slice = Some(&bytes[body_start..body_end]);
            break;
        }
        pos = body_end + (sz % 2);
    }

    if bits_per_sample != 16 {
        return Err(format!("unsupported WAV bit depth: {bits_per_sample}"));
    }
    let data = data_slice.ok_or_else(|| "WAV missing data chunk".to_string())?;
    let mut samples = Vec::with_capacity(data.len() / 2);
    for pair in data.chunks_exact(2) {
        samples.push(i16::from_le_bytes([pair[0], pair[1]]));
    }
    Ok(normalize_to_stereo_44100(&samples, channels, src_rate))
}

fn push_interleaved_stereo(pkt: &[i16], channels: usize, out: &mut Vec<i16>) {
    if channels == 2 {
        out.extend_from_slice(pkt);
    } else if channels == 1 {
        out.reserve(pkt.len() * 2);
        for &s in pkt {
            out.push(s);
            out.push(s);
        }
    } else if channels > 2 {
        for frame in pkt.chunks_exact(channels) {
            out.push(frame[0]);
            out.push(frame[1]);
        }
    }
}

fn normalize_to_stereo_44100(pkt: &[i16], channels: usize, src_rate: u32) -> Vec<i16> {
    let mut stereo = Vec::with_capacity(if channels == 1 { pkt.len() * 2 } else { pkt.len() });
    push_interleaved_stereo(pkt, channels, &mut stereo);
    resample_stereo(stereo, src_rate)
}

fn resample_stereo(raw: Vec<i16>, src_rate: u32) -> Vec<i16> {
    if src_rate == SAMPLE_RATE || src_rate == 0 || raw.len() < 4 {
        return raw;
    }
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
    out
}

/// Soft rain: two channels of noise, filtered to a hiss, with the odd heavier drop.
#[derive(Default)]
struct RainNoise {
    rng: u32,
    lp_l: f32,
    lp_r: f32,
    lo_l: f32,
    lo_r: f32,
    drop: f32,
}

impl RainNoise {
    fn white(&mut self) -> f32 {
        if self.rng == 0 {
            self.rng = 0x1234_5679;
        }
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }

    fn next(&mut self) -> (f32, f32) {
        let (a, b) = (self.white(), self.white());
        self.lp_l += (a - self.lp_l) * 0.30;
        self.lp_r += (b - self.lp_r) * 0.30;
        self.lo_l += (self.lp_l - self.lo_l) * 0.04;
        self.lo_r += (self.lp_r - self.lo_r) * 0.04;
        if self.white() > 0.9994 {
            self.drop = 0.6;
        }
        self.drop *= 0.996;
        let d = self.drop * self.white();
        (
            (self.lp_l - self.lo_l) * 0.8 + d * 0.3,
            (self.lp_r - self.lo_r) * 0.8 + d * 0.3,
        )
    }
}

/// A roll of thunder: a crack, then a long low rumble that swells and dies away.
fn synth_thunder() -> Vec<i16> {
    let secs = 3.2_f32;
    let n = (SAMPLE_RATE as f32 * secs) as usize;
    let mut out = Vec::with_capacity(n * 2);
    let mut noise = RainNoise::default();
    let (mut lp1, mut lp2, mut crack) = (0.0_f32, 0.0_f32, 0.0_f32);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let w = noise.white();
        lp1 += (w - lp1) * 0.020;
        lp2 += (lp1 - lp2) * 0.020;
        crack += (w - crack) * 0.35;
        let swell = (t * 3.0).min(1.0) * (-(t - 0.3).max(0.0) * 1.15).exp();
        let rolls = 0.75 + 0.25 * (t * 5.3).sin() * (t * 2.1).cos();
        let crack_env = (-t * 22.0).exp();
        let s = lp2 * 9.0 * swell * rolls + crack * crack_env * 0.35;
        let v = (s.clamp(-1.0, 1.0) * 30000.0) as i16;
        out.push(v);
        out.push(v);
    }
    out
}

/// A brass hand bell rung four times: a bell's uneven partials, each strike dying away.
fn synth_fire_bell() -> Vec<i16> {
    use std::f32::consts::TAU;
    const PARTIALS: [(f32, f32, f32); 5] =
        [(1.0, 1.0, 2.6), (2.0, 0.55, 3.4), (2.76, 0.42, 4.2), (5.40, 0.22, 7.0), (8.93, 0.10, 10.0)];
    synth_stereo(2.2, |t| {
        let mut s = 0.0;
        for k in 0..4 {
            let dt = t - k as f32 * 0.27;
            if dt < 0.0 {
                continue;
            }
            let strike = 1.0 - k as f32 * 0.08;
            for (ratio, amp, decay) in PARTIALS {
                s += (dt * 784.0 * ratio * TAU).sin() * amp * (-dt * decay).exp() * strike;
            }
            // The clapper's knock
            s += (dt * 2400.0 * TAU).sin() * (-dt * 90.0).exp() * 0.3 * strike;
        }
        s * 0.22
    })
}

/// Two soft, falling notes on a muted chime (A3 then F3): news to take seriously, not an alarm.
fn synth_fever_chime() -> Vec<i16> {
    use std::f32::consts::TAU;
    synth_stereo(2.0, |t| {
        let mut s = 0.0;
        for (start, freq) in [(0.0_f32, 220.0_f32), (0.42, 174.6)] {
            let dt = t - start;
            if dt < 0.0 {
                continue;
            }
            let attack = (dt * 60.0).min(1.0);
            let env = attack * (-dt * 2.4).exp();
            s += ((dt * freq * TAU).sin() + 0.35 * (dt * freq * 2.0 * TAU).sin() + 0.12 * (dt * freq * 3.01 * TAU).sin())
                * env;
        }
        s * 0.30
    })
}

/// Four church bells rung in a round, treble to tenor, then the round again: deep bells with a
/// bell's hum, strike note and minor-third partials, each dying slowly away.
fn synth_cathedral_bells() -> Vec<i16> {
    use std::f32::consts::TAU;
    // A bell's partials as ratios of its strike note: hum, prime, tierce, quint, nominal
    const PARTIALS: [(f32, f32, f32); 5] = [(0.5, 0.55, 0.9), (1.0, 1.0, 1.5), (1.2, 0.45, 2.1), (1.5, 0.30, 2.6), (2.0, 0.40, 3.2)];
    // E4, D4, C4 and the tenor A3, a descending round
    const BELLS: [f32; 4] = [329.6, 293.7, 261.6, 220.0];
    synth_stereo(4.6, |t| {
        let mut s = 0.0;
        for round in 0..2 {
            for (i, freq) in BELLS.iter().enumerate() {
                let start = round as f32 * 1.7 + i as f32 * 0.38;
                let dt = t - start;
                if dt < 0.0 {
                    continue;
                }
                let attack = (dt * 200.0).min(1.0);
                for (ratio, amp, decay) in PARTIALS {
                    s += (dt * freq * ratio * TAU).sin() * amp * (-dt * decay).exp() * attack;
                }
            }
        }
        s * 0.11
    })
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
            ("music_bards_tale.ogg", 45.0),
            ("music_exploration.ogg", 60.0),
            ("music_harvest_season.ogg", 60.0),
            ("music_kings_feast.ogg", 45.0),
            ("music_rejoicing.ogg", 90.0),
            ("music_rising_moon.ogg", 200.0),
            ("music_lament.ogg", 150.0),
            ("music_battle.ogg", 70.0),
            ("music_victory_theme.ogg", 30.0),
            ("music_defeat_theme.ogg", 40.0),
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

    #[test]
    fn test_audio_settings_defaults_prevent_stall_chime_spam() {
        let cfg = AudioSettings::default();
        assert!(cfg.ocean_enabled);
        assert!(cfg.music_enabled);
        assert!(cfg.ui_build_sfx_enabled);
        assert!(cfg.alerts_sfx_enabled);
        assert!(
            !cfg.market_chimes_enabled,
            "Passive market stall coin chimes should default OFF so towns don't bing nonstop"
        );
    }

    #[test]
    fn test_device_resampler_streams_clean_stereo_at_44100_and_48000_hz() {
        let sounds_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("assets/sounds");
        let sfx_banks = [
            Arc::new(synth_ui_click()),
            Arc::new(synth_build_place()),
            Arc::new(synth_demolish()),
            Arc::new(synth_coin_chime()),
            Arc::new(synth_tier_upgrade()),
            Arc::new(synth_raid_horn()),
            Arc::new(synth_thunder()),
            Arc::new(synth_fire_bell()),
            Arc::new(synth_fever_chime()),
            Arc::new(synth_cathedral_bells()),
        ];
        let shared = Arc::new(AudioSharedState {
            levels: Mutex::new(MixerLevels {
                master_muted: false,
                master_vol: 0.85,
                ocean_enabled: true,
                ocean_vol: 0.55,
                music_enabled: false,
                music_vol: 0.0,
                music_source: MusicSource::BuiltInMedieval,
            }),
            sfx_queue: Mutex::new(VecDeque::from([ActiveSfx {
                samples: Arc::clone(&sfx_banks[3]),
                cursor: 0,
                gain: 0.6,
            }])),
            sfx_banks,
            rain_level: AtomicU32::new(0.5_f32.to_bits()),
            last_market_chime: Mutex::new(None),
            builtin_playlist: Vec::new(),
            custom_playlist: Mutex::new(Vec::new()),
            track_skip_delta: Mutex::new(0),
            track_reload_gen: AtomicU64::new(1),
            radio_ring: Mutex::new(VecDeque::new()),
            radio_gen: AtomicU64::new(0),
            now_playing: Mutex::new(String::new()),
            radio_status: Mutex::new(String::new()),
            combat_active: AtomicBool::new(false),
            combat_pcm: Mutex::new(None),
            stinger_victory: Mutex::new(None),
            stinger_defeat: Mutex::new(None),
        });

        for rate in [44100_u32, 48000_u32] {
            let mut resampler = DeviceResampler::new(PcmMixer::new(&sounds_dir), rate);
            let mut peak = 0.0_f32;
            for _ in 0..4096 {
                let (l, r) = resampler.next_stereo_f32(&shared);
                assert!(l.is_finite() && r.is_finite());
                assert!((-1.0..=1.0).contains(&l) && (-1.0..=1.0).contains(&r));
                peak = peak.max(l.abs()).max(r.abs());
            }
            assert!(peak > 0.01, "expected audible mixed output at {rate} Hz, peak={peak}");
        }
    }
}
