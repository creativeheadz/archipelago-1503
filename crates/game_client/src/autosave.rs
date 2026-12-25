//! Saved realms on disk: the player's own saves, the autosaves, and what the load screens need to
//! tell them apart.
//!
//! A save is `<stem>.json` with a small `<stem>.meta.json` beside it, so a list of saves never has
//! to open the saves themselves. All writing happens on a background thread from a copy of the
//! realm, one file at a time.

use crate::updater::xdg_app_data_dir;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim_core::{Simulation, TerrainKind};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const AUTOSAVE_INTERVAL_SECS: f32 = 90.0;
/// Each realm keeps this many autosaves.
pub const AUTOSAVES_PER_REALM: usize = 3;
/// Autosave files in all, shared between the realms.
pub const AUTOSAVE_SLOTS: u8 = 12;
/// The newest autosave is replaced until the one before it is this old, so the three reach back
/// about half an hour instead of a few minutes.
const AUTOSAVE_SPREAD_SECS: u64 = 600;

/// One writer at a time, so two saves never pick the same slot.
static WRITING: Mutex<()> = Mutex::new(());
/// Saves handed to a background thread and not yet on disk.
static PENDING: AtomicUsize = AtomicUsize::new(0);
/// The last save that failed, for the player to be told about.
static LAST_ERROR: Mutex<Option<String>> = Mutex::new(None);

#[derive(Resource)]
pub struct AutosaveState {
    pub timer: f32,
    /// Off while the showcase runs; the player's own switch is `UiSettings::autosave_off`.
    pub enabled: bool,
    /// The realm's clock when it was last saved or loaded, so an unchanged realm is not saved again.
    pub saved_at_sim_time: f32,
    /// Incremented whenever any save (manual or autosave) is scheduled so the UI refreshes its cached list.
    pub saves_revision: u64,
    /// Incremented by background save worker threads once the final `.json` atomic rename completes.
    pub disk_revision: Arc<AtomicU64>,
    /// Whether older saves have been given their charts and details this session.
    pub backfill_started: bool,
}

impl AutosaveState {
    pub fn effective_revision(&self) -> u64 {
        self.saves_revision
            .wrapping_add(self.disk_revision.load(Ordering::Relaxed))
    }
}

impl Default for AutosaveState {
    fn default() -> Self {
        Self {
            timer: AUTOSAVE_INTERVAL_SECS,
            enabled: true,
            saved_at_sim_time: -1.0,
            saves_revision: 0,
            disk_revision: Arc::new(AtomicU64::new(0)),
            backfill_started: false,
        }
    }
}

/// What makes two saves the same realm: its seed and the size of its map.
pub type RealmKey = (u64, u16, u16);

pub fn realm_key(sim: &Simulation) -> RealmKey {
    (sim.seed, sim.map.width, sim.map.height)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveMetadata {
    pub display_name: String,
    pub map_width: u16,
    pub map_height: u16,
    pub map_size_name: String,
    pub population: i32,
    pub gold: i32,
    pub seed: u64,
    pub peaceful_mode: bool,
    pub sim_time: f32,
    pub saved_unix_secs: u64,
    #[serde(default)]
    pub is_autosave: bool,
    /// The highest tier housed, by display name ("Guildfolk").
    #[serde(default)]
    pub tier_name: Option<String>,
    /// The chronicle's date ("Summer 1551").
    #[serde(default)]
    pub date_label: Option<String>,
    /// The realm's own name, which every save of it shares.
    #[serde(default)]
    pub realm_name: Option<String>,
    /// A small chart of the isles (see [`Chart`]).
    #[serde(default)]
    pub chart: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SaveEntry {
    pub path: PathBuf,
    pub stem: String,
    pub display_name: String,
    pub is_autosave: bool,
    pub is_legacy: bool,
    pub modified_unix_secs: u64,
    pub meta: Option<SaveMetadata>,
}

impl SaveEntry {
    pub fn realm_key(&self) -> Option<RealmKey> {
        self.meta.as_ref().map(|m| (m.seed, m.map_width, m.map_height))
    }
}

/// All the saves of one realm, for the load screens.
#[derive(Debug, Clone)]
pub struct RealmShelf {
    pub key: Option<RealmKey>,
    pub name: String,
    /// The player's own saves, newest first.
    pub saves: Vec<SaveEntry>,
    /// The autosaves, newest first.
    pub autosaves: Vec<SaveEntry>,
}

impl RealmShelf {
    pub fn newest(&self) -> Option<&SaveEntry> {
        self.saves
            .first()
            .into_iter()
            .chain(self.autosaves.first())
            .max_by_key(|e| e.modified_unix_secs)
    }
}

/// Sorts saves into realms: the realm in play first, then the one played most recently.
/// `entries` must be newest first, as [`list_saves`] returns them.
pub fn shelve_by_realm(entries: &[SaveEntry], in_play: Option<RealmKey>) -> Vec<RealmShelf> {
    let mut shelves: Vec<RealmShelf> = Vec::new();
    for e in entries {
        let key = e.realm_key();
        let i = match shelves.iter().position(|s| s.key == key) {
            Some(i) => i,
            None => {
                shelves.push(RealmShelf {
                    key,
                    name: String::new(),
                    saves: Vec::new(),
                    autosaves: Vec::new(),
                });
                shelves.len() - 1
            }
        };
        if e.is_autosave {
            shelves[i].autosaves.push(e.clone());
        } else {
            shelves[i].saves.push(e.clone());
        }
    }
    for s in &mut shelves {
        s.name = if s.key.is_none() {
            "Older saves".to_string()
        } else {
            shelf_realm_name(s).unwrap_or_else(|| "A realm without a name".to_string())
        };
    }
    shelves.sort_by_key(|s| {
        (
            !(in_play.is_some() && s.key == in_play),
            std::cmp::Reverse(s.newest().map(|e| e.modified_unix_secs).unwrap_or(0)),
        )
    });
    shelves
}

/// The name on the realm's saves, or for saves from before realms had names, the name the player
/// last gave one of them.
fn shelf_realm_name(shelf: &RealmShelf) -> Option<String> {
    let mut all: Vec<&SaveEntry> = shelf.saves.iter().chain(&shelf.autosaves).collect();
    all.sort_by_key(|e| std::cmp::Reverse(e.modified_unix_secs));
    all.iter()
        .filter_map(|e| e.meta.as_ref()?.realm_name.clone())
        .find(|n| !n.trim().is_empty())
        .or_else(|| shelf.saves.iter().find(|e| !e.is_legacy).map(|e| e.display_name.clone()))
}

/// What a loaded realm should be called if its save carries no name.
pub fn name_for_realm(entries: &[SaveEntry], key: RealmKey) -> Option<String> {
    shelve_by_realm(entries, None)
        .iter()
        .find(|s| s.key == Some(key))
        .and_then(shelf_realm_name)
}

/// A chart of the isles a few dozen cells across, small enough to sit in a save's details.
/// One letter a cell, row by row: what fills most of that patch of the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chart {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<u8>,
}

impl Chart {
    const MAX_W: usize = 56;

    pub const UNKNOWN: u8 = b'?';
    pub const DEEP: u8 = b'~';
    pub const SHALLOW: u8 = b'-';
    pub const SAND: u8 = b'.';
    pub const GRASS: u8 = b'g';
    pub const FOREST: u8 = b'f';
    pub const ROCK: u8 = b'm';
    pub const ROAD: u8 = b'r';
    pub const TOWN: u8 = b'T';
    pub const RIVAL: u8 = b'R';

    pub fn of(sim: &Simulation) -> Self {
        let (mw, mh) = (sim.map.width as usize, sim.map.height as usize);
        let width = mw.min(Self::MAX_W);
        let height = ((mh * width) as f32 / mw as f32).round().max(1.0) as usize;
        let rivals: std::collections::HashSet<u32> =
            sim.buildings.iter().filter(|b| b.owner_culture_id.is_some()).map(|b| b.id).collect();
        let mut cells = Vec::with_capacity(width * height);
        for cy in 0..height {
            for cx in 0..width {
                let mut counts: Vec<(u8, u32)> = Vec::new();
                let (x0, x1) = (cx * mw / width, ((cx + 1) * mw).div_ceil(width).min(mw));
                let (y0, y1) = (cy * mh / height, ((cy + 1) * mh).div_ceil(height).min(mh));
                for y in y0..y1 {
                    for x in x0..x1 {
                        let t = sim.map.get(x as u16, y as u16);
                        // What the player has built outweighs the ground around it.
                        let (c, weight) = if !t.explored {
                            (Self::UNKNOWN, 1)
                        } else if let Some(id) = t.building_id {
                            (if rivals.contains(&id) { Self::RIVAL } else { Self::TOWN }, 4)
                        } else if t.has_road {
                            (Self::ROAD, 2)
                        } else {
                            let c = match t.terrain {
                                TerrainKind::DeepWater => Self::DEEP,
                                TerrainKind::Water => Self::SHALLOW,
                                TerrainKind::Sand => Self::SAND,
                                TerrainKind::Grass => Self::GRASS,
                                TerrainKind::Forest => Self::FOREST,
                                TerrainKind::Mountain
                                | TerrainKind::StoneDeposit
                                | TerrainKind::IronDeposit
                                | TerrainKind::SaltDeposit => Self::ROCK,
                            };
                            (c, 1)
                        };
                        match counts.iter_mut().find(|(k, _)| *k == c) {
                            Some((_, n)) => *n += weight,
                            None => counts.push((c, weight)),
                        }
                    }
                }
                cells.push(counts.iter().max_by_key(|(_, n)| *n).map(|(c, _)| *c).unwrap_or(Self::UNKNOWN));
            }
        }
        Self { width, height, cells }
    }

    /// `"56:"` and then the cells.
    pub fn encode(&self) -> String {
        format!("{}:{}", self.width, String::from_utf8_lossy(&self.cells))
    }

    pub fn decode(raw: &str) -> Option<Self> {
        let (w, cells) = raw.split_once(':')?;
        let width: usize = w.parse().ok()?;
        let cells = cells.as_bytes().to_vec();
        if width == 0 || cells.is_empty() || cells.len() % width != 0 {
            return None;
        }
        Some(Self { width, height: cells.len() / width, cells })
    }
}

pub fn saves_dir() -> PathBuf {
    xdg_app_data_dir().join("saves")
}

pub fn legacy_save_path() -> PathBuf {
    xdg_app_data_dir().join("savegame.json")
}

pub fn meta_path_for(save_path: &Path) -> PathBuf {
    save_path.with_extension("meta.json")
}

/// The slot number in an autosave's file name, if it is one.
fn autosave_slot_of(stem: &str) -> Option<u8> {
    stem.to_ascii_lowercase().strip_prefix("autosave_")?.parse().ok()
}

pub fn is_reserved_autosave_stem(stem: &str) -> bool {
    stem.to_ascii_lowercase()
        .strip_prefix("autosave_")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Which slot a realm's next autosave goes into. A realm only ever replaces its own autosaves
/// while there is room, and never `spare`, the file being loaded.
pub fn choose_autosave_slot(entries: &[SaveEntry], key: RealmKey, now: u64, spare: Option<&Path>) -> u8 {
    let autos: Vec<(u8, &SaveEntry)> = entries
        .iter()
        .filter(|e| spare != Some(e.path.as_path()))
        .filter_map(|e| Some((autosave_slot_of(&e.stem)?, e)))
        .filter(|(n, _)| (1..=AUTOSAVE_SLOTS).contains(n))
        .collect();
    let mut own: Vec<(u8, u64)> = autos
        .iter()
        .filter(|(_, e)| e.realm_key() == Some(key))
        .map(|(n, e)| (*n, e.modified_unix_secs))
        .collect();
    own.sort_by_key(|(_, t)| std::cmp::Reverse(*t));
    if own.len() >= AUTOSAVES_PER_REALM {
        // Newest first: keep refreshing the newest until the one before it has aged.
        let settled = now.saturating_sub(own[1].1) >= AUTOSAVE_SPREAD_SECS;
        return if settled { own[own.len() - 1].0 } else { own[0].0 };
    }
    let spare_slot = spare
        .and_then(|p| p.file_stem()?.to_str())
        .and_then(autosave_slot_of);
    if let Some(free) =
        (1..=AUTOSAVE_SLOTS).find(|n| Some(*n) != spare_slot && !autos.iter().any(|(m, _)| m == n))
    {
        return free;
    }
    // Every slot is taken: the oldest autosave of a realm with others to fall back on makes way,
    // and failing that the oldest of all.
    let has_newer = |e: &SaveEntry| {
        autos
            .iter()
            .any(|(_, o)| o.realm_key() == e.realm_key() && o.modified_unix_secs > e.modified_unix_secs)
    };
    autos
        .iter()
        .filter(|(_, e)| has_newer(e))
        .min_by_key(|(_, e)| e.modified_unix_secs)
        .or_else(|| autos.iter().min_by_key(|(_, e)| e.modified_unix_secs))
        .map(|(n, _)| *n)
        .unwrap_or(1)
}

pub fn map_size_short_name(width: u16, height: u16) -> String {
    match (width, height) {
        (72, 56) => "Standard (72×56)".to_string(),
        (128, 96) => "Large (128×96)".to_string(),
        (192, 144) => "Huge (192×144)".to_string(),
        (256, 192) => "Grand (256×192)".to_string(),
        (320, 240) => "Continental (320×240)".to_string(),
        _ => format!("{}×{}", width, height),
    }
}

pub fn map_size_base_title(width: u16, height: u16) -> String {
    match (width, height) {
        (72, 56) => "Standard Archipelago".to_string(),
        (128, 96) => "Large Archipelago".to_string(),
        (192, 144) => "Huge Archipelago".to_string(),
        (256, 192) => "Grand Archipelago".to_string(),
        (320, 240) => "Continental Archipelago".to_string(),
        _ => format!("Archipelago {}x{}", width, height),
    }
}

/// Suggests a save name: the realm's own name, or its map size for a realm without one, avoiding
/// names already used for saves of other realms.
pub fn suggest_save_name(sim: &Simulation, existing: &[SaveEntry]) -> String {
    let named = sim.realm_name.trim();
    let base = if sanitize_save_stem(named).is_empty() {
        map_size_base_title(sim.map.width, sim.map.height)
    } else {
        named.to_string()
    };
    let base_stem = sanitize_save_stem(&base);
    let collides_other = |stem: &str| {
        existing.iter().any(|e| {
            if !e.stem.eq_ignore_ascii_case(stem) {
                return false;
            }
            // If metadata matches same seed & map dimensions, reusing that slot is fine; otherwise pick a fresh suffix.
            match &e.meta {
                Some(m) => {
                    m.seed != sim.seed
                        || m.map_width != sim.map.width
                        || m.map_height != sim.map.height
                }
                None => true,
            }
        })
    };

    if !collides_other(&base_stem) {
        return base;
    }
    for n in 2..=99 {
        let candidate = format!("{} {}", base, n);
        let stem = sanitize_save_stem(&candidate);
        if !collides_other(&stem) {
            return candidate;
        }
    }
    format!("{} {}", base, sim.seed % 10_000)
}

/// Converts a user-entered save name into a safe cross-platform filename stem (without `.json`).
pub fn sanitize_save_stem(raw_name: &str) -> String {
    let mut out = String::new();
    let mut prev_sep = false;
    for ch in raw_name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_sep = false;
        } else if ch == '-' || ch == '_' || ch.is_whitespace() {
            let sep = if ch == '-' { '-' } else { '_' };
            if !out.is_empty() && !prev_sep {
                out.push(sep);
                prev_sep = true;
            }
        }
        if out.len() >= 64 {
            break;
        }
    }
    out.trim_matches(|c| c == '_' || c == '-' || c == '.').to_string()
}

pub fn resolve_named_save_in(
    dir: &Path,
    raw_name: &str,
) -> Result<(PathBuf, String, String), String> {
    let display = raw_name.trim().to_string();
    if display.is_empty() {
        return Err("Enter a name for your saved game.".to_string());
    }
    let stem = sanitize_save_stem(&display);
    if stem.is_empty() {
        return Err("Save name must contain at least one letter or number.".to_string());
    }
    if is_reserved_autosave_stem(&stem) {
        return Err(
            "That name is kept for autosaves. Please choose another."
                .to_string(),
        );
    }
    Ok((dir.join(format!("{}.json", stem)), display, stem))
}

pub fn resolve_named_save(raw_name: &str) -> Result<(PathBuf, String, String), String> {
    resolve_named_save_in(&saves_dir(), raw_name)
}

pub fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn build_save_metadata(
    sim: &Simulation,
    display_name: String,
    is_autosave: bool,
) -> SaveMetadata {
    SaveMetadata {
        display_name,
        map_width: sim.map.width,
        map_height: sim.map.height,
        map_size_name: map_size_short_name(sim.map.width, sim.map.height),
        population: sim.economy.total_population,
        gold: sim.economy.gold as i32,
        seed: sim.seed,
        peaceful_mode: sim.peaceful_mode,
        sim_time: sim.sim_time,
        saved_unix_secs: now_unix_secs(),
        is_autosave,
        tier_name: sim.registry.tiers.get(&sim.economy.highest_tier_id).map(|t| t.name.clone()),
        date_label: (sim.chronicle.year > 0).then(|| {
            format!(
                "{} {}",
                sim_core::Chronicle::season_name(sim.chronicle.season()),
                sim.chronicle.year
            )
        }),
        realm_name: Some(sim.realm_name.trim().to_string()).filter(|n| !n.is_empty()),
        chart: Some(Chart::of(sim).encode()),
    }
}

fn write_atomic(dest: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let fname = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("save");
    let tmp = dest.with_file_name(format!(".{}.tmp", fname));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, dest)?;
    Ok(())
}

/// Writes a realm and its details. The details go last, so they never describe a save that
/// failed to reach the disk.
fn write_save(sim: &Simulation, dest: &Path, meta: &SaveMetadata) -> Result<(), String> {
    let json = sim.save_json().map_err(|e| e.to_string())?;
    write_atomic(dest, json.as_bytes()).map_err(|e| e.to_string())?;
    let meta_json = serde_json::to_string_pretty(meta).map_err(|e| e.to_string())?;
    write_atomic(&meta_path_for(dest), meta_json.as_bytes()).map_err(|e| e.to_string())
}

/// Runs `work` on a background thread, counted so that leaving the game can wait for it.
fn in_background(work: impl FnOnce() -> Result<(), String> + Send + 'static, done: Arc<AtomicU64>) {
    PENDING.fetch_add(1, Ordering::SeqCst);
    std::thread::spawn(move || {
        let result = {
            let _one_at_a_time = WRITING.lock().unwrap_or_else(|e| e.into_inner());
            work()
        };
        if let Err(e) = result {
            *LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
        }
        done.fetch_add(1, Ordering::Relaxed);
        PENDING.fetch_sub(1, Ordering::SeqCst);
    });
}

/// The last failure to save, once.
pub fn take_save_error() -> Option<String> {
    LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// Waits for saves still being written, before the game closes.
pub fn wait_for_saves(limit: Duration) {
    let start = Instant::now();
    while PENDING.load(Ordering::SeqCst) > 0 && start.elapsed() < limit {
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Saves a realm under a name the player gave, on a background thread.
pub fn spawn_player_save(sim: &Simulation, dest: PathBuf, display_name: String, done: Arc<AtomicU64>) -> SaveMetadata {
    let meta = build_save_metadata(sim, display_name, false);
    let (copy, m) = (sim.clone(), meta.clone());
    in_background(move || write_save(&copy, &dest, &m), done);
    meta
}

fn autosave_into(dir: &Path, sim: &Simulation, spare: Option<&Path>) -> Result<(), String> {
    let slot = choose_autosave_slot(&list_saves_in(dir, None), realm_key(sim), now_unix_secs(), spare);
    let meta = build_save_metadata(sim, "Autosave".to_string(), true);
    write_save(sim, &dir.join(format!("autosave_{}.json", slot)), &meta)
}

/// Autosaves a realm on a background thread. `spare` is a file that must be left alone.
pub fn spawn_autosave(sim: &Simulation, spare: Option<PathBuf>, done: Arc<AtomicU64>) {
    let copy = sim.clone();
    in_background(move || autosave_into(&saves_dir(), &copy, spare.as_deref()), done);
}

/// Autosaves a realm before the game closes, and only returns once it is on disk.
pub fn autosave_now(sim: &Simulation) -> Result<(), String> {
    let _one_at_a_time = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    autosave_into(&saves_dir(), sim, None)
}

/// Saves from older versions carry no chart, and some no details at all. This opens each of them
/// once, in the background, and writes the missing details beside it. The saves are not changed.
pub fn spawn_backfill(entries: &[SaveEntry], done: Arc<AtomicU64>) {
    let bare: Vec<SaveEntry> =
        entries.iter().filter(|e| e.meta.as_ref().is_none_or(|m| m.chart.is_none())).cloned().collect();
    if bare.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        for e in &bare {
            let _one_at_a_time = WRITING.lock().unwrap_or_else(|e| e.into_inner());
            backfill_one(e);
            done.fetch_add(1, Ordering::Relaxed);
        }
    });
}

fn backfill_one(entry: &SaveEntry) {
    let stamp = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    let before = stamp(&entry.path);
    let Some(sim) = fs::read_to_string(&entry.path).ok().and_then(|raw| Simulation::load_json(&raw).ok()) else {
        return;
    };
    let mut meta = build_save_metadata(&sim, entry.display_name.clone(), entry.is_autosave);
    meta.saved_unix_secs = entry.modified_unix_secs;
    if let Some(old) = &entry.meta {
        meta.date_label = old.date_label.clone().or(meta.date_label);
        meta.tier_name = old.tier_name.clone().or(meta.tier_name);
    }
    if stamp(&entry.path) != before {
        return;
    }
    if let Ok(json) = serde_json::to_string_pretty(&meta) {
        let _ = write_atomic(&meta_path_for(&entry.path), json.as_bytes());
    }
}

/// Scans `dir` for all `.json` saves (excluding `.meta.json` sidecars and hidden temp files) plus optional legacy `savegame.json`.
pub fn list_saves_in(dir: &Path, legacy_path: Option<&Path>) -> Vec<SaveEntry> {
    let mut entries = Vec::new();

    if let Ok(rd) = fs::read_dir(dir) {
        for item in rd.flatten() {
            let path = item.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if file_name.starts_with('.')
                || file_name.ends_with(".meta.json")
                || !file_name.ends_with(".json")
            {
                continue;
            }
            let stem = file_name.trim_end_matches(".json").to_string();
            let fs_meta = fs::metadata(&path).ok();
            let mtime = fs_meta
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);

            let sidecar: Option<SaveMetadata> = fs::read_to_string(meta_path_for(&path))
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok());

            let is_autosave = sidecar
                .as_ref()
                .map(|m| m.is_autosave)
                .unwrap_or_else(|| is_reserved_autosave_stem(&stem));

            let display_name = sidecar
                .as_ref()
                .map(|m| m.display_name.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| fallback_display_name(&stem));

            let modified_unix_secs = sidecar
                .as_ref()
                .map(|m| m.saved_unix_secs.max(mtime))
                .unwrap_or(mtime);

            entries.push(SaveEntry {
                path,
                stem,
                display_name,
                is_autosave,
                is_legacy: false,
                modified_unix_secs,
                meta: sidecar,
            });
        }
    }

    if let Some(legacy) = legacy_path {
        if legacy.is_file() {
            let fs_meta = fs::metadata(legacy).ok();
            let mtime = fs_meta
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            entries.push(SaveEntry {
                path: legacy.to_path_buf(),
                stem: "savegame".to_string(),
                display_name: "First save (savegame.json)".to_string(),
                is_autosave: false,
                is_legacy: true,
                modified_unix_secs: mtime,
                meta: fs::read_to_string(meta_path_for(legacy))
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok()),
            });
        }
    }

    entries.sort_by(|a, b| {
        b.modified_unix_secs
            .cmp(&a.modified_unix_secs)
            .then_with(|| a.display_name.cmp(&b.display_name))
    });
    entries
}

pub fn list_saves() -> Vec<SaveEntry> {
    let legacy = legacy_save_path();
    list_saves_in(&saves_dir(), legacy.exists().then_some(legacy.as_path()))
}

fn fallback_display_name(stem: &str) -> String {
    match stem {
        "manual_save" => "Manual save".to_string(),
        s if is_reserved_autosave_stem(s) => "Autosave".to_string(),
        other => other.replace('_', " "),
    }
}

pub fn rename_save_in(
    saves_root: &Path,
    old_path: &Path,
    new_raw_name: &str,
) -> Result<(PathBuf, String), String> {
    if !old_path.exists() {
        return Err("Save file no longer exists.".to_string());
    }
    let (new_path, display_name, _new_stem) = resolve_named_save_in(saves_root, new_raw_name)?;
    if new_path != old_path && new_path.exists() {
        return Err(format!(
            "A saved game named '{}' already exists.",
            display_name
        ));
    }

    fs::create_dir_all(saves_root).map_err(|e| format!("Could not access saves folder: {}", e))?;
    if new_path != old_path {
        fs::rename(old_path, &new_path).map_err(|e| format!("Rename failed: {}", e))?;
    }

    let old_meta = meta_path_for(old_path);
    let new_meta = meta_path_for(&new_path);
    if old_meta.exists() {
        if let Ok(raw) = fs::read_to_string(&old_meta) {
            if let Ok(mut meta) = serde_json::from_str::<SaveMetadata>(&raw) {
                meta.display_name = display_name.clone();
                meta.is_autosave = false;
                if let Ok(updated) = serde_json::to_string_pretty(&meta) {
                    let _ = write_atomic(&new_meta, updated.as_bytes());
                }
            }
        }
        if new_meta != old_meta {
            let _ = fs::remove_file(&old_meta);
        }
    }

    Ok((new_path, display_name))
}

pub fn rename_save(old_path: &Path, new_raw_name: &str) -> Result<(PathBuf, String), String> {
    rename_save_in(&saves_dir(), old_path, new_raw_name)
}

pub fn delete_save(path: &Path) -> Result<(), String> {
    if path.exists() {
        fs::remove_file(path).map_err(|e| format!("Failed to delete save: {}", e))?;
    }
    let meta = meta_path_for(path);
    if meta.exists() {
        let _ = fs::remove_file(&meta);
    }
    Ok(())
}

/// "just now", "12 min ago", "3 hours ago", "yesterday", "6 days ago"
pub fn format_relative_age(saved_unix_secs: u64) -> String {
    relative_age(now_unix_secs(), saved_unix_secs)
}

fn relative_age(now: u64, saved_unix_secs: u64) -> String {
    if saved_unix_secs == 0 {
        return "some time ago".to_string();
    }
    let secs = now.saturating_sub(saved_unix_secs);
    let (mins, hours, days) = (secs / 60, secs / 3600, secs / 86_400);
    match (mins, hours, days) {
        (0, _, _) => "just now".to_string(),
        (m, 0, _) => format!("{} min ago", m),
        (_, 1, _) => "an hour ago".to_string(),
        (_, h, 0) => format!("{} hours ago", h),
        (_, _, 1) => "yesterday".to_string(),
        (_, _, d) if d < 60 => format!("{} days ago", d),
        (_, _, d) => format!("{} months ago", d / 30),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "archipelago_save_test_{}_{}_{}",
            tag,
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn sanitize_and_reserved_names() {
        assert_eq!(sanitize_save_stem("  My Small Island! "), "My_Small_Island");
        assert_eq!(sanitize_save_stem("mega-map 2026 / test"), "mega-map_2026_test");
        assert_eq!(sanitize_save_stem("../secret"), "secret");
        assert_eq!(sanitize_save_stem("   ...   "), "");

        let dir = unique_temp_dir("reserved");
        assert!(resolve_named_save_in(&dir, "").is_err());
        assert!(resolve_named_save_in(&dir, "autosave_1").is_err());
        assert!(resolve_named_save_in(&dir, "AUTOSAVE_3").is_err());
        let (path, disp, stem) = resolve_named_save_in(&dir, "Small Map 1").unwrap();
        assert_eq!(disp, "Small Map 1");
        assert_eq!(stem, "Small_Map_1");
        assert_eq!(path.file_name().unwrap(), "Small_Map_1.json");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn list_rename_and_delete_preserves_manual_and_named_saves() {
        let dir = unique_temp_dir("crud");
        let legacy = dir.join("legacy_root_savegame.json");

        // Simulate a manually renamed file without sidecar metadata + a named save with sidecar + an autosave
        fs::write(dir.join("small_map.json"), "{}").unwrap();
        fs::write(dir.join("autosave_1.json"), "{}").unwrap();
        fs::write(dir.join(".partial.json.tmp"), "{}").unwrap();

        let meta = SaveMetadata {
            display_name: "Mega Continental".to_string(),
            map_width: 320,
            map_height: 240,
            map_size_name: map_size_short_name(320, 240),
            population: 180,
            gold: 5400,
            seed: 42,
            peaceful_mode: true,
            sim_time: 600.0,
            saved_unix_secs: now_unix_secs() + 10,
            is_autosave: false,
            tier_name: Some("Guildfolk".into()),
            date_label: Some("Summer 1551".into()),
            realm_name: None,
            chart: None,
        };
        let mega_path = dir.join("Mega_Continental.json");
        fs::write(&mega_path, "{}").unwrap();
        fs::write(
            meta_path_for(&mega_path),
            serde_json::to_string_pretty(&meta).unwrap(),
        )
        .unwrap();

        let listed = list_saves_in(&dir, Some(&legacy));
        assert_eq!(listed.len(), 3);
        assert_eq!(listed[0].display_name, "Mega Continental");
        assert!(!listed[0].is_autosave);
        assert!(listed.iter().any(|e| e.stem == "small_map" && !e.is_autosave));
        assert!(listed.iter().any(|e| e.stem == "autosave_1" && e.is_autosave));

        // Rename the manually renamed file inside the game
        let small_path = dir.join("small_map.json");
        let (renamed_path, renamed_display) =
            rename_save_in(&dir, &small_path, "Cozy Pioneer Island").unwrap();
        assert_eq!(renamed_display, "Cozy Pioneer Island");
        assert!(renamed_path.exists());
        assert!(!small_path.exists());

        // Rename an existing named save with metadata
        let (mega_renamed, _) =
            rename_save_in(&dir, &mega_path, "Grand Empire").unwrap();
        assert!(mega_renamed.exists());
        assert!(meta_path_for(&mega_renamed).exists());
        assert!(!meta_path_for(&mega_path).exists());

        // Collision check
        assert!(rename_save_in(&dir, &renamed_path, "Grand Empire").is_err());

        // Delete removes both .json and .meta.json
        delete_save(&mega_renamed).unwrap();
        assert!(!mega_renamed.exists());
        assert!(!meta_path_for(&mega_renamed).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    fn small_sim(seed: u64) -> Simulation {
        let packs_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/packs");
        Simulation::new(packs_dir, None, seed, true).unwrap()
    }

    #[test]
    fn a_background_save_reaches_the_disk_with_its_details() {
        let dir = unique_temp_dir("background");
        let mut sim = small_sim(1503);
        sim.realm_name = "Ashmere".into();
        let done = Arc::new(AtomicU64::new(0));
        let dest = dir.join("Background_Test.json");
        let meta = spawn_player_save(&sim, dest.clone(), "Background Test".into(), done.clone());
        assert_eq!((meta.map_width, meta.realm_name.as_deref()), (72, Some("Ashmere")));
        wait_for_saves(Duration::from_secs(10));
        assert_eq!(done.load(Ordering::Relaxed), 1, "the list is told to refresh");
        let listed = list_saves_in(&dir, None);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].realm_key(), Some(realm_key(&sim)));
        assert!(Simulation::load_json(&fs::read_to_string(&dest).unwrap()).is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    fn entry(stem: &str, seed: u64, age: u64, name: &str) -> SaveEntry {
        let auto = is_reserved_autosave_stem(stem);
        SaveEntry {
            path: PathBuf::from(format!("/saves/{}.json", stem)),
            stem: stem.into(),
            display_name: name.into(),
            is_autosave: auto,
            is_legacy: false,
            modified_unix_secs: 1_000_000 - age,
            meta: Some(SaveMetadata {
                display_name: name.into(),
                map_width: 72,
                map_height: 56,
                map_size_name: "Standard".into(),
                population: 10,
                gold: 10,
                seed,
                peaceful_mode: true,
                sim_time: 1.0,
                saved_unix_secs: 1_000_000 - age,
                is_autosave: auto,
                tier_name: None,
                date_label: None,
                realm_name: None,
                chart: None,
            }),
        }
    }

    #[test]
    fn autosaves_never_push_out_another_realms_while_there_is_room() {
        let now = 1_000_000;
        let key = |seed| (seed, 72, 56);
        // Three autosaves of realm 1, from before realms shared the slots fairly.
        let old = vec![
            entry("autosave_1", 1, 100, ""),
            entry("autosave_2", 1, 200, ""),
            entry("autosave_3", 1, 300, ""),
        ];
        assert_eq!(choose_autosave_slot(&old, key(2), now, None), 4, "a new realm takes a free slot");
        // Realm 1 refreshes its newest until the one before has aged, then drops its oldest.
        assert_eq!(choose_autosave_slot(&old, key(1), now, None), 1);
        assert_eq!(choose_autosave_slot(&old, key(1), now + 600, None), 3);
        // The file being loaded is left alone.
        let spare = old[0].path.clone();
        assert_ne!(choose_autosave_slot(&old, key(1), now, Some(&spare)), 1);
        // With every slot taken, a realm that has others to fall back on gives up its oldest.
        let mut full: Vec<SaveEntry> =
            (1..=11u8).map(|n| entry(&format!("autosave_{}", n), 100 + n as u64, 5000 - n as u64, "")).collect();
        full.push(entry("autosave_12", 111, 50, ""));
        assert_eq!(choose_autosave_slot(&full, key(9), now, None), 11);
        assert!(is_reserved_autosave_stem("Autosave_12") && !is_reserved_autosave_stem("autosave_of_mine"));
    }

    #[test]
    fn saves_are_shelved_by_realm_with_the_realm_in_play_first() {
        let list = vec![
            entry("autosave_1", 1, 10, "Autosave"),
            entry("Harbour", 2, 20, "Harbour Trial"),
            entry("autosave_2", 1, 30, "Autosave"),
            entry("Copperhaven", 1, 40, "Copperhaven"),
        ];
        let shelves = shelve_by_realm(&list, Some((2, 72, 56)));
        assert_eq!(shelves.len(), 2);
        assert_eq!(shelves[0].name, "Harbour Trial");
        assert_eq!(shelves[1].name, "Copperhaven", "autosaves take the name of the player's save");
        assert_eq!((shelves[1].saves.len(), shelves[1].autosaves.len()), (1, 2));
        assert_eq!(shelves[1].newest().unwrap().stem, "autosave_1");
        assert_eq!(shelve_by_realm(&list, None)[0].name, "Copperhaven", "most recent first");
        assert_eq!(name_for_realm(&list, (1, 72, 56)).as_deref(), Some("Copperhaven"));
    }

    #[test]
    fn older_saves_are_given_a_chart_without_being_changed() {
        let dir = unique_temp_dir("backfill");
        let mut sim = small_sim(77);
        for _ in 0..10 {
            sim.step(0.1);
        }
        let path = dir.join("manual_save.json");
        let raw = sim.save_json().unwrap();
        fs::write(&path, &raw).unwrap();
        let before = list_saves_in(&dir, None).remove(0);
        assert!(before.meta.is_none());
        backfill_one(&before);
        let after = list_saves_in(&dir, None).remove(0);
        let meta = after.meta.clone().expect("details are written");
        assert_eq!((meta.seed, after.display_name.as_str()), (77, "Manual save"));
        assert_eq!(after.modified_unix_secs, before.modified_unix_secs);
        assert_eq!(fs::read_to_string(&path).unwrap(), raw);
        let chart = Chart::decode(&meta.chart.unwrap()).unwrap();
        assert_eq!((chart.width, chart.height), (56, 44));
        for c in [Chart::TOWN, Chart::UNKNOWN, Chart::GRASS] {
            assert!(chart.cells.contains(&c), "the chart shows {}", c as char);
        }
        assert!(Chart::decode("56:abc").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ages_read_plainly() {
        let now = 10_000_000;
        for (secs, want) in [
            (5, "just now"),
            (59 * 60, "59 min ago"),
            (3700, "an hour ago"),
            (5 * 3600, "5 hours ago"),
            (90_000, "yesterday"),
            (6 * 86_400, "6 days ago"),
            (90 * 86_400, "3 months ago"),
        ] {
            assert_eq!(relative_age(now, now - secs), want);
        }
    }
}
