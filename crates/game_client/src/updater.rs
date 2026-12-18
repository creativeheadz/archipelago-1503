use bevy::prelude::*;
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use tar::Archive;

pub const REPO_OWNER: &str = "creativeheadz";
pub const REPO_NAME: &str = "archipelago-1503";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BUILD_GIT_SHA: &str = env!("ARCHIPELAGO_GIT_SHA");
pub const BUILD_GIT_SHORT: &str = env!("ARCHIPELAGO_GIT_SHORT");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStateFile {
    pub synced_commit_sha: Option<String>,
    pub synced_commit_short: Option<String>,
    /// Git sha of the build that downloaded the synced content. Synced content is only trusted
    /// while that same build is running: a newly installed build always bundles content at least
    /// as new as anything an older build downloaded, so its own packs and assets must win.
    #[serde(default)]
    pub synced_by_build_sha: Option<String>,
    #[serde(default = "default_true")]
    pub check_on_startup: bool,
}

fn default_true() -> bool {
    true
}

impl Default for UpdateStateFile {
    fn default() -> Self {
        Self {
            synced_commit_sha: None,
            synced_commit_short: None,
            synced_by_build_sha: None,
            check_on_startup: true,
        }
    }
}

impl UpdateStateFile {
    /// True when the synced content was downloaded by the build that is running now.
    pub fn sync_is_current(&self) -> bool {
        Self::sync_matches_build(self.synced_by_build_sha.as_deref(), BUILD_GIT_SHA)
    }

    fn sync_matches_build(synced_by: Option<&str>, build_sha: &str) -> bool {
        synced_by == Some(build_sha)
    }
}

#[derive(Debug, Clone, Default)]
pub struct UpdaterSnapshot {
    pub checking: bool,
    pub busy_message: Option<String>,
    pub last_error: Option<String>,
    pub remote_commit_sha: Option<String>,
    pub remote_commit_short: Option<String>,
    pub remote_commit_message: Option<String>,
    pub remote_release_tag: Option<String>,
    pub remote_appimage_url: Option<String>,
    pub remote_platform_asset: Option<(String, String)>,
    pub remote_release_notes_url: Option<String>,
    pub synced_commit_sha: Option<String>,
    pub synced_commit_short: Option<String>,
    pub check_on_startup: bool,
    pub packs_updated_pending_apply: bool,
    pub appimage_restart_ready: bool,
}

impl UpdaterSnapshot {
    pub fn active_content_sha(&self) -> &str {
        self.synced_commit_sha
            .as_deref()
            .unwrap_or(BUILD_GIT_SHA)
    }

    pub fn active_content_short(&self) -> &str {
        self.synced_commit_short
            .as_deref()
            .unwrap_or(BUILD_GIT_SHORT)
    }

    pub fn has_newer_packs(&self) -> bool {
        let Some(remote) = &self.remote_commit_sha else {
            return false;
        };
        let local = self.active_content_sha();
        local != "unknown" && remote != local
    }

    pub fn has_newer_release(&self) -> bool {
        let Some(tag) = &self.remote_release_tag else {
            return false;
        };
        is_semver_newer(APP_VERSION, tag)
    }
}

#[derive(Resource, Clone)]
pub struct UpdaterHandle {
    pub inner: Arc<Mutex<UpdaterSnapshot>>,
}

impl Default for UpdaterHandle {
    fn default() -> Self {
        let state = load_update_state();
        let current = state.sync_is_current();
        Self {
            inner: Arc::new(Mutex::new(UpdaterSnapshot {
                synced_commit_sha: state.synced_commit_sha.filter(|_| current),
                synced_commit_short: state.synced_commit_short.filter(|_| current),
                check_on_startup: state.check_on_startup,
                ..Default::default()
            })),
        }
    }
}

pub fn xdg_app_data_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("archipelago-1503");
        }
    }
    #[cfg(target_os = "windows")]
    {
        for var in ["LOCALAPPDATA", "APPDATA"] {
            if let Ok(base) = std::env::var(var) {
                if !base.is_empty() {
                    let candidate = PathBuf::from(base).join("archipelago-1503");
                    let legacy = PathBuf::from(".archipelago-1503");
                    if !candidate.exists() && legacy.exists() {
                        return legacy;
                    }
                    return candidate;
                }
            }
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            if !profile.is_empty() {
                return PathBuf::from(profile)
                    .join("AppData")
                    .join("Local")
                    .join("archipelago-1503");
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            if !home.is_empty() {
                let home_path = PathBuf::from(home);
                let legacy_xdg = home_path
                    .join(".local")
                    .join("share")
                    .join("archipelago-1503");
                if legacy_xdg.exists() {
                    return legacy_xdg;
                }
                return home_path
                    .join("Library")
                    .join("Application Support")
                    .join("archipelago-1503");
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("archipelago-1503");
        }
    }
    PathBuf::from(".archipelago-1503")
}

pub fn synced_packs_override_dir() -> Option<PathBuf> {
    let state = load_update_state();
    if !state.sync_is_current() {
        return None;
    }
    let synced_sha = state.synced_commit_sha?;
    if synced_sha == BUILD_GIT_SHA {
        return None;
    }
    let dir = xdg_app_data_dir()
        .join("content")
        .join("data")
        .join("packs");
    if dir.exists() { Some(dir) } else { None }
}

pub fn synced_assets_override_dir() -> Option<PathBuf> {
    let state = load_update_state();
    if !state.sync_is_current() {
        return None;
    }
    let synced_sha = state.synced_commit_sha?;
    if synced_sha == BUILD_GIT_SHA {
        return None;
    }
    let dir = xdg_app_data_dir().join("content").join("assets");
    if dir.exists() { Some(dir) } else { None }
}

pub fn update_state_path() -> PathBuf {
    xdg_app_data_dir().join("update_state.json")
}

pub fn load_update_state() -> UpdateStateFile {
    let path = update_state_path();
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_update_state(state: &UpdateStateFile) {
    let path = update_state_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}

pub fn current_appimage_path() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .filter(|p| p.exists())
}

#[derive(Deserialize)]
struct GitCommitInfo {
    message: String,
}

#[derive(Deserialize)]
struct GitCommitResp {
    sha: String,
    commit: GitCommitInfo,
}

#[derive(Deserialize)]
struct GitReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GitReleaseResp {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<GitReleaseAsset>,
}

impl UpdaterHandle {
    pub fn snapshot(&self) -> UpdaterSnapshot {
        self.inner.lock().unwrap().clone()
    }

    pub fn set_check_on_startup(&self, enabled: bool) {
        {
            let mut g = self.inner.lock().unwrap();
            g.check_on_startup = enabled;
        }
        let mut st = load_update_state();
        st.check_on_startup = enabled;
        save_update_state(&st);
    }

    pub fn clear_packs_pending_apply(&self) {
        self.inner.lock().unwrap().packs_updated_pending_apply = false;
    }

    pub fn check_updates_async(&self) {
        {
            let mut g = self.inner.lock().unwrap();
            if g.checking || g.busy_message.is_some() {
                return;
            }
            g.checking = true;
            g.last_error = None;
        }
        let inner = self.inner.clone();
        std::thread::spawn(move || {
            let agent = ureq::AgentBuilder::new()
                .timeout(std::time::Duration::from_secs(8))
                .build();

            let commit_url = format!(
                "https://api.github.com/repos/{}/{}/commits/main",
                REPO_OWNER, REPO_NAME
            );
            let commit_res = agent
                .get(&commit_url)
                .set("User-Agent", "archipelago-1503-updater")
                .set("Accept", "application/vnd.github+json")
                .call();

            let release_url = format!(
                "https://api.github.com/repos/{}/{}/releases/latest",
                REPO_OWNER, REPO_NAME
            );
            let release_res = agent
                .get(&release_url)
                .set("User-Agent", "archipelago-1503-updater")
                .set("Accept", "application/vnd.github+json")
                .call();

            let mut g = inner.lock().unwrap();
            g.checking = false;

            match commit_res {
                Ok(resp) => match resp.into_json::<GitCommitResp>() {
                    Ok(c) => {
                        let short = c.sha.chars().take(7).collect::<String>();
                        let first_line = c.commit.message.lines().next().unwrap_or("").to_string();
                        g.remote_commit_sha = Some(c.sha);
                        g.remote_commit_short = Some(short);
                        g.remote_commit_message = Some(first_line);
                    }
                    Err(e) => {
                        g.last_error = Some(format!("Commit JSON parse error: {}", e));
                    }
                },
                Err(e) => {
                    g.last_error = Some(format!("GitHub check failed: {}", e));
                }
            }

            if let Ok(resp) = release_res {
                if let Ok(rel) = resp.into_json::<GitReleaseResp>() {
                    g.remote_release_tag = Some(rel.tag_name);
                    g.remote_release_notes_url = Some(rel.html_url);
                    let pairs: Vec<(String, String)> = rel
                        .assets
                        .into_iter()
                        .map(|a| (a.name, a.browser_download_url))
                        .collect();
                    g.remote_appimage_url = pairs
                        .iter()
                        .find(|(name, _)| name.ends_with(".AppImage"))
                        .map(|(_, url)| url.clone());
                    g.remote_platform_asset = select_platform_release_asset(
                        std::env::consts::OS,
                        std::env::consts::ARCH,
                        &pairs,
                    )
                    .map(|(label, url)| (label, url.to_string()));
                }
            }
        });
    }

    pub fn sync_packs_async(&self) {
        let target_sha = {
            let mut g = self.inner.lock().unwrap();
            if g.busy_message.is_some() {
                return;
            }
            g.busy_message = Some("Downloading latest packs & assets from main...".into());
            g.last_error = None;
            g.remote_commit_sha.clone()
        };

        let inner = self.inner.clone();
        std::thread::spawn(move || {
            let res = download_and_extract_packs(target_sha.as_deref());
            let mut g = inner.lock().unwrap();
            g.busy_message = None;
            match res {
                Ok((sha, short)) => {
                    g.synced_commit_sha = Some(sha.clone());
                    g.synced_commit_short = Some(short.clone());
                    g.packs_updated_pending_apply = true;
                    let mut st = load_update_state();
                    st.synced_commit_sha = Some(sha);
                    st.synced_commit_short = Some(short);
                    st.synced_by_build_sha = Some(BUILD_GIT_SHA.to_string());
                    save_update_state(&st);
                }
                Err(err) => {
                    g.last_error = Some(err);
                }
            }
        });
    }

    pub fn update_appimage_async(&self) {
        let url = {
            let mut g = self.inner.lock().unwrap();
            if g.busy_message.is_some() {
                return;
            }
            let Some(u) = g.remote_appimage_url.clone() else {
                g.last_error = Some("No AppImage asset found on latest release yet.".into());
                return;
            };
            g.busy_message = Some("Downloading new AppImage release...".into());
            g.last_error = None;
            u
        };

        let inner = self.inner.clone();
        std::thread::spawn(move || {
            let res = download_and_replace_appimage(&url);
            let mut g = inner.lock().unwrap();
            g.busy_message = None;
            match res {
                Ok(()) => {
                    g.appimage_restart_ready = true;
                }
                Err(err) => {
                    g.last_error = Some(err);
                }
            }
        });
    }
}

fn download_and_extract_packs(expected_sha: Option<&str>) -> Result<(String, String), String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(30))
        .build();

    let sha = match expected_sha {
        Some(s) => s.to_string(),
        None => {
            let commit_url = format!(
                "https://api.github.com/repos/{}/{}/commits/main",
                REPO_OWNER, REPO_NAME
            );
            let c: GitCommitResp = agent
                .get(&commit_url)
                .set("User-Agent", "archipelago-1503-updater")
                .call()
                .map_err(|e| format!("Failed querying commit: {}", e))?
                .into_json()
                .map_err(|e| format!("Invalid commit response: {}", e))?;
            c.sha
        }
    };
    let short: String = sha.chars().take(7).collect();

    let tarball_url = format!(
        "https://api.github.com/repos/{}/{}/tarball/{}",
        REPO_OWNER, REPO_NAME, sha
    );
    let resp = agent
        .get(&tarball_url)
        .set("User-Agent", "archipelago-1503-updater")
        .call()
        .map_err(|e| format!("Failed downloading content tarball: {}", e))?;

    let base_dir = xdg_app_data_dir();
    let staging = base_dir.join("content_staging");
    let final_dir = base_dir.join("content");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| format!("Create staging failed: {}", e))?;

    let gz = GzDecoder::new(resp.into_reader());
    let mut archive = Archive::new(gz);
    let mut extracted_count = 0_usize;

    for entry_res in archive
        .entries()
        .map_err(|e| format!("Tar read error: {}", e))?
    {
        let mut entry = entry_res.map_err(|e| format!("Tar entry error: {}", e))?;
        let raw_path = entry
            .path()
            .map_err(|e| format!("Path error: {}", e))?
            .into_owned();
        if let Some(rel) = extract_content_rel_path(&raw_path) {
            if entry.header().entry_type().is_file() {
                let dest = staging.join(&rel);
                if let Some(parent) = dest.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("Mkdir {}: {}", parent.display(), e))?;
                }
                let mut out = fs::File::create(&dest)
                    .map_err(|e| format!("Create {}: {}", dest.display(), e))?;
                io::copy(&mut entry, &mut out)
                    .map_err(|e| format!("Write {}: {}", dest.display(), e))?;
                extracted_count += 1;
            }
        }
    }

    if extracted_count == 0 {
        return Err("Archive contained no data/packs files.".into());
    }

    let _ = fs::remove_dir_all(&final_dir);
    fs::rename(&staging, &final_dir)
        .map_err(|e| format!("Failed activating updated packs: {}", e))?;

    Ok((sha, short))
}

fn download_and_replace_appimage(url: &str) -> Result<(), String> {
    let appimage_path = current_appimage_path()
        .ok_or_else(|| "Not running inside a writable AppImage ($APPIMAGE not set).".to_string())?;
    let parent = appimage_path
        .parent()
        .ok_or_else(|| "Invalid AppImage parent directory".to_string())?;
    let tmp_path = parent.join(".archipelago-1503.AppImage.download");

    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(120))
        .build();
    let resp = agent
        .get(url)
        .set("User-Agent", "archipelago-1503-updater")
        .call()
        .map_err(|e| format!("Download failed: {}", e))?;

    {
        let mut out = fs::File::create(&tmp_path)
            .map_err(|e| format!("Cannot write {}: {}", tmp_path.display(), e))?;
        let mut reader = resp.into_reader();
        io::copy(&mut reader, &mut out)
            .map_err(|e| format!("Stream write error: {}", e))?;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("chmod failed: {}", e))?;
    }

    fs::rename(&tmp_path, &appimage_path)
        .map_err(|e| format!("Failed replacing AppImage: {}", e))?;
    Ok(())
}

/// Picks the best prebuilt GitHub Release asset for the player's operating system and CPU architecture.
pub fn select_platform_release_asset<'a>(
    os: &str,
    arch: &str,
    assets: &'a [(String, String)],
) -> Option<(String, &'a str)> {
    let find_suffix = |suffix: &str| -> Option<&'a str> {
        let low_suf = suffix.to_ascii_lowercase();
        assets
            .iter()
            .find(|(name, _)| name.to_ascii_lowercase().ends_with(&low_suf))
            .map(|(_, url)| url.as_str())
    };

    match os {
        "windows" => {
            if let Some(url) = find_suffix("-windows-x86_64-setup.exe")
                .or_else(|| find_suffix("-setup.exe"))
            {
                return Some(("Download Windows Installer".into(), url));
            }
            if let Some(url) = find_suffix("-windows-x86_64.zip") {
                return Some(("Download Windows Portable Zip".into(), url));
            }
            None
        }
        "macos" => {
            if arch == "aarch64" {
                if let Some(url) = find_suffix("-macos-arm64.dmg")
                    .or_else(|| find_suffix("-macos-universal.dmg"))
                {
                    return Some(("Download macOS DMG (Apple Silicon)".into(), url));
                }
            } else if arch == "x86_64" {
                if let Some(url) = find_suffix("-macos-x86_64.dmg")
                    .or_else(|| find_suffix("-macos-universal.dmg"))
                {
                    return Some(("Download macOS DMG (Intel)".into(), url));
                }
            }
            find_suffix(".dmg").map(|url| ("Download macOS DMG".into(), url))
        }
        "linux" => {
            if let Some(url) = find_suffix(".AppImage") {
                return Some(("Download Linux AppImage".into(), url));
            }
            find_suffix("-linux-x86_64.tar.gz").map(|url| ("Download Linux Tarball".into(), url))
        }
        _ => None,
    }
}

/// Strips the top-level GitHub tarball folder and keeps only safe `data/packs/...` or `assets/...` paths.
pub fn extract_content_rel_path(tar_path: &Path) -> Option<PathBuf> {
    let mut comps = tar_path.components();
    // Skip root archive directory (e.g. `creativeheadz-archipelago-1503-abc123/`)
    comps.next()?;
    let mut rel = PathBuf::new();
    for c in comps {
        match c {
            Component::Normal(part) => rel.push(part),
            _ => return None,
        }
    }
    let count = rel.components().count();
    if (rel.starts_with("data/packs") && count > 2) || (rel.starts_with("assets") && count > 1) {
        Some(rel)
    } else {
        None
    }
}

/// Compares `"0.1.0"` against `"v0.1.1"` -> `true`.
pub fn is_semver_newer(current: &str, remote_tag: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let trimmed = s.trim().trim_start_matches('v');
        let core = trimmed.split('-').next().unwrap_or(trimmed);
        let mut parts = core.split('.');
        let maj = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let min = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let pat = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        (maj, min, pat)
    };
    parse(remote_tag) > parse(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_synced_content_only_trusted_for_the_build_that_downloaded_it() {
        // State written by an older build has no marker, or another build's sha.
        assert!(!UpdateStateFile::sync_matches_build(None, "abc123"));
        assert!(!UpdateStateFile::sync_matches_build(Some("old999"), "abc123"));
        assert!(UpdateStateFile::sync_matches_build(Some("abc123"), "abc123"));

        let legacy: UpdateStateFile =
            serde_json::from_str(r#"{"synced_commit_sha":"83c0db8","synced_commit_short":"83c0db8"}"#)
                .unwrap();
        assert!(legacy.synced_by_build_sha.is_none());
        assert!(legacy.check_on_startup);
    }

    #[test]
    fn test_semver_comparison() {
        assert!(is_semver_newer("0.1.0", "v0.1.1"));
        assert!(is_semver_newer("0.1.0", "v0.2.0"));
        assert!(is_semver_newer("0.1.0", "1.0.0"));
        assert!(!is_semver_newer("0.1.0", "v0.1.0"));
        assert!(!is_semver_newer("0.2.0", "v0.1.9"));
    }

    #[test]
    fn test_tar_path_filtering() {
        assert_eq!(
            extract_content_rel_path(Path::new(
                "creativeheadz-archipelago-1503-1234/data/packs/01_dawn/buildings.toml"
            )),
            Some(PathBuf::from("data/packs/01_dawn/buildings.toml"))
        );
        assert_eq!(
            extract_content_rel_path(Path::new(
                "creativeheadz-archipelago-1503-1234/assets/textures/wood.png"
            )),
            Some(PathBuf::from("assets/textures/wood.png"))
        );
        assert_eq!(
            extract_content_rel_path(Path::new(
                "creativeheadz-archipelago-1503-1234/crates/sim_core/src/lib.rs"
            )),
            None
        );
        assert_eq!(
            extract_content_rel_path(Path::new("root/data/packs/../../etc/passwd")),
            None
        );
        assert_eq!(
            extract_content_rel_path(Path::new("root/data/packs")),
            None
        );
        assert_eq!(extract_content_rel_path(Path::new("root/assets")), None);
    }

    #[test]
    fn test_select_platform_release_asset_matches_windows_macos_and_linux() {
        let assets = vec![
            (
                "Archipelago-1503-x86_64.AppImage".to_string(),
                "https://example.com/linux.AppImage".to_string(),
            ),
            (
                "archipelago-1503-linux-x86_64.tar.gz".to_string(),
                "https://example.com/linux.tar.gz".to_string(),
            ),
            (
                "Archipelago-1503-windows-x86_64-setup.exe".to_string(),
                "https://example.com/win-setup.exe".to_string(),
            ),
            (
                "archipelago-1503-windows-x86_64.zip".to_string(),
                "https://example.com/win.zip".to_string(),
            ),
            (
                "Archipelago-1503-macos-arm64.dmg".to_string(),
                "https://example.com/mac-arm64.dmg".to_string(),
            ),
            (
                "Archipelago-1503-macos-x86_64.dmg".to_string(),
                "https://example.com/mac-x86_64.dmg".to_string(),
            ),
        ];

        assert_eq!(
            select_platform_release_asset("windows", "x86_64", &assets),
            Some((
                "Download Windows Installer".to_string(),
                "https://example.com/win-setup.exe"
            ))
        );
        assert_eq!(
            select_platform_release_asset("macos", "aarch64", &assets),
            Some((
                "Download macOS DMG (Apple Silicon)".to_string(),
                "https://example.com/mac-arm64.dmg"
            ))
        );
        assert_eq!(
            select_platform_release_asset("macos", "x86_64", &assets),
            Some((
                "Download macOS DMG (Intel)".to_string(),
                "https://example.com/mac-x86_64.dmg"
            ))
        );
        assert_eq!(
            select_platform_release_asset("linux", "x86_64", &assets),
            Some((
                "Download Linux AppImage".to_string(),
                "https://example.com/linux.AppImage"
            ))
        );
    }
}
