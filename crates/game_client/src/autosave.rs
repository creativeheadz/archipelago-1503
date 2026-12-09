use crate::updater::xdg_app_data_dir;
use bevy::prelude::*;
use sim_core::Simulation;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

pub const AUTOSAVE_INTERVAL_SECS: f32 = 90.0;
pub const AUTOSAVE_SLOTS: u8 = 3;

#[derive(Resource)]
pub struct AutosaveState {
    pub timer: f32,
    pub next_slot: u8,
    pub enabled: bool,
    pub last_saved_label: Option<String>,
}

impl Default for AutosaveState {
    fn default() -> Self {
        Self {
            timer: AUTOSAVE_INTERVAL_SECS,
            next_slot: 1,
            enabled: true,
            last_saved_label: None,
        }
    }
}

pub fn saves_dir() -> PathBuf {
    xdg_app_data_dir().join("saves")
}

pub fn manual_save_path() -> PathBuf {
    saves_dir().join("manual_save.json")
}

pub fn autosave_slot_path(slot: u8) -> PathBuf {
    saves_dir().join(format!("autosave_{}.json", slot))
}

/// Returns the most recently modified autosave (or manual save) file if one exists.
pub fn latest_save_path() -> Option<(PathBuf, String)> {
    let mut candidates = vec![
        (manual_save_path(), "Manual Save".to_string()),
        (autosave_slot_path(1), "Autosave #1".to_string()),
        (autosave_slot_path(2), "Autosave #2".to_string()),
        (autosave_slot_path(3), "Autosave #3".to_string()),
    ];
    // Also support legacy savegame.json if present
    let legacy = xdg_app_data_dir().join("savegame.json");
    if legacy.exists() {
        candidates.push((legacy, "Previous Save".to_string()));
    }

    candidates
        .into_iter()
        .filter_map(|(path, label)| {
            let meta = fs::metadata(&path).ok()?;
            let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            Some((mtime, path, label))
        })
        .max_by_key(|(mtime, _, _)| *mtime)
        .map(|(_, path, label)| (path, label))
}

pub fn spawn_background_save(sim: &Simulation, dest: PathBuf) {
    let Ok(json) = sim.save_json() else {
        return;
    };
    std::thread::spawn(move || {
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp = dest.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, &dest);
        }
    });
}
