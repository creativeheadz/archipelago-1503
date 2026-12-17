use crate::updater::xdg_app_data_dir;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use sim_core::Simulation;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const AUTOSAVE_INTERVAL_SECS: f32 = 90.0;
pub const AUTOSAVE_SLOTS: u8 = 3;

#[derive(Resource)]
pub struct AutosaveState {
    pub timer: f32,
    pub next_slot: u8,
    pub enabled: bool,
    pub last_saved_label: Option<String>,
    /// Incremented whenever any save (manual or autosave) is scheduled so the UI refreshes its cached list.
    pub saves_revision: u64,
    /// Incremented by background save worker threads once the final `.json` atomic rename completes.
    pub disk_revision: Arc<AtomicU64>,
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
            next_slot: 1,
            enabled: true,
            last_saved_label: None,
            saves_revision: 0,
            disk_revision: Arc::new(AtomicU64::new(0)),
        }
    }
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
}

#[derive(Debug, Clone)]
pub struct SaveEntry {
    pub path: PathBuf,
    pub stem: String,
    pub display_name: String,
    pub is_autosave: bool,
    pub is_legacy: bool,
    pub modified_unix_secs: u64,
    pub file_size_bytes: u64,
    pub meta: Option<SaveMetadata>,
}

pub fn saves_dir() -> PathBuf {
    xdg_app_data_dir().join("saves")
}

pub fn legacy_save_path() -> PathBuf {
    xdg_app_data_dir().join("savegame.json")
}

pub fn autosave_slot_path(slot: u8) -> PathBuf {
    saves_dir().join(format!("autosave_{}.json", slot))
}

pub fn meta_path_for(save_path: &Path) -> PathBuf {
    save_path.with_extension("meta.json")
}

pub fn is_reserved_autosave_stem(stem: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    (1..=AUTOSAVE_SLOTS).any(|s| lower == format!("autosave_{}", s))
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

/// Suggests a clean default save name for the current map that avoids colliding with saves of different maps/seeds.
pub fn suggest_save_name(sim: &Simulation, existing: &[SaveEntry]) -> String {
    let base = map_size_base_title(sim.map.width, sim.map.height);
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
            "Names 'autosave_1' through 'autosave_3' are reserved for autosaves — choose another name."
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

/// Saves the simulation asynchronously on a background thread and writes a small `.meta.json` sidecar immediately.
pub fn spawn_background_save_with_meta(
    sim: &Simulation,
    dest: PathBuf,
    display_name: String,
    is_autosave: bool,
    on_complete: Option<Arc<AtomicU64>>,
) -> Result<SaveMetadata, String> {
    let meta = build_save_metadata(sim, display_name, is_autosave);
    let json = sim
        .save_json()
        .map_err(|e| format!("Failed to serialize save: {}", e))?;
    let meta_json = serde_json::to_string_pretty(&meta)
        .map_err(|e| format!("Failed to serialize metadata: {}", e))?;
    let meta_dest = meta_path_for(&dest);
    let _ = write_atomic(&meta_dest, meta_json.as_bytes());

    std::thread::spawn(move || {
        if write_atomic(&dest, json.as_bytes()).is_ok() {
            if let Some(counter) = on_complete {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }
    });
    Ok(meta)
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
            let file_size_bytes = fs_meta.as_ref().map(|m| m.len()).unwrap_or(0);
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
                file_size_bytes,
                meta: sidecar,
            });
        }
    }

    if let Some(legacy) = legacy_path {
        if legacy.is_file() {
            let fs_meta = fs::metadata(legacy).ok();
            let file_size_bytes = fs_meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let mtime = fs_meta
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            entries.push(SaveEntry {
                path: legacy.to_path_buf(),
                stem: "savegame".to_string(),
                display_name: "Legacy Save (savegame.json)".to_string(),
                is_autosave: false,
                is_legacy: true,
                modified_unix_secs: mtime,
                file_size_bytes,
                meta: None,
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
        "manual_save" => "Manual Save".to_string(),
        "autosave_1" => "Autosave #1".to_string(),
        "autosave_2" => "Autosave #2".to_string(),
        "autosave_3" => "Autosave #3".to_string(),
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

pub fn format_relative_age(saved_unix_secs: u64) -> String {
    if saved_unix_secs == 0 {
        return "Unknown time".to_string();
    }
    let now = now_unix_secs();
    let diff = now.saturating_sub(saved_unix_secs);
    if diff < 60 {
        "just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86_400)
    }
}

pub fn format_file_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{} B", bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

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

        // Background save writes sidecar + final file cleanly
        let packs_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("data")
            .join("packs");
        let sim = Simulation::new(packs_dir, None, 1503, true).unwrap();
        let bg_dest = dir.join("Background_Test.json");
        let saved_meta = spawn_background_save_with_meta(
            &sim,
            bg_dest.clone(),
            "Background Test".to_string(),
            false,
            None,
        )
        .unwrap();
        assert_eq!(saved_meta.map_width, 72);
        assert!(meta_path_for(&bg_dest).exists());
        let start = Instant::now();
        while !bg_dest.exists() && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(bg_dest.exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
