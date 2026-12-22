//! Per-Space sandbox provisioning, Windows keyring isolation, and safe deletion.
//!
//! Builds each Space's isolated `user-data\` and `home\` directories, refreshes
//! `-keyring-unavailable` cache markers so Antigravity 2.0's `compositeTokenStorage`
//! never collides in Windows Credential Manager, links optional shared Skills/Plugins
//! via deletion-safe NTFS junctions, reconciles sanitized non-identity `config.json`
//! presets and Marketplace provenance, and supports 1-click account reset without
//! touching user projects or chats.

mod fs_win;
mod marketplace;
#[cfg(test)]
mod tests;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use directories::UserDirs;
use serde_json::{Map, Value};

use self::fs_win::{
    dir_size_bytes, ensure_junction, ensure_user_known_folders, remove_file_if_present,
    remove_junction_only, remove_tree_no_follow,
};
use self::marketplace::{
    collect_sibling_shared_configs, prune_unshared_orphaned_marketplace_entries,
    reconcile_sanitized_gemini_config_with_sources, resolve_section_sync_mode, SectionSyncMode,
};
use crate::account::{
    auth_metadata_dirs, oauth_token_dirs, AUTH_METADATA_FILES, OAUTH_TOKEN_FILES,
};
use crate::config::{validate_space_id, SpaceConfig};
use crate::theme::resolve_theme;
use crate::CoGravityError;

#[derive(Debug, Clone)]
pub struct SpacePaths {
    pub root: PathBuf,
    pub user_data: PathBuf,
    pub home: PathBuf,
}

const STALE_LOCK_FILES: &[&str] = &[
    "SingletonLock",
    "SingletonSocket",
    "SingletonCookie",
    "DevToolsActivePort",
    "lockfile",
];

const EPHEMERAL_CACHE_DIRS: &[&str] = &[
    "Code Cache",
    "GPUCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "Cache",
    "CachedData",
];

const REPAIR_EXTRA_DIRS: &[&str] = &["Crashpad", "logs"];

const KEYRING_BYPASS_MARKERS: &[&str] = &[
    "jetski-standalone-keyring-unavailable",
    "antigravity-keyring-unavailable",
    "jetski-cli-keyring-unavailable",
];

/// 2099-01-01T00:00:00Z in Unix epoch seconds so `time.Since(modTime) < 1h` always stays true.
const KEYRING_MARKER_FUTURE_EPOCH_SECS: u64 = 4_070_908_800;

pub fn space_paths(spaces_root: &Path, space_id: &str) -> SpacePaths {
    let root = spaces_root.join(space_id);
    SpacePaths {
        user_data: root.join("user-data"),
        home: root.join("home"),
        root,
    }
}

/// Writes and timestamp-refreshes Antigravity 2.0's `compositeTokenStorage` keyring-bypass markers
/// inside `<space>/home/.gemini/cache` and `<space>/home/.gemini/antigravity/cache` so Windows
/// Credential Manager (`gemini:antigravity`) never leaks the primary account into parallel Spaces.
fn ensure_keyring_bypass_markers(home_dir: &Path) -> Result<(), CoGravityError> {
    let cache_dirs = [
        home_dir.join(".gemini").join("cache"),
        home_dir.join(".gemini").join("antigravity").join("cache"),
    ];
    let future_mtime = UNIX_EPOCH + Duration::from_secs(KEYRING_MARKER_FUTURE_EPOCH_SECS);

    for cache_dir in cache_dirs {
        fs::create_dir_all(&cache_dir)?;
        for marker in KEYRING_BYPASS_MARKERS {
            let marker_path = cache_dir.join(marker);
            let mut file = fs::File::create(&marker_path)?;
            file.write_all(b"2099-01-01T00:00:00Z\n")?;
            let _ = file.set_modified(future_mtime);
        }
    }
    Ok(())
}

fn managed_skill_relative_paths() -> [PathBuf; 7] {
    [
        PathBuf::from(".gemini").join("config").join("plugins"),
        PathBuf::from(".gemini").join("config").join("skills"),
        PathBuf::from(".gemini").join("config").join("sidecars"),
        PathBuf::from(".gemini").join("config").join("node_modules"),
        PathBuf::from(".gemini").join("antigravity").join("skills"),
        PathBuf::from(".gemini").join("skills"),
        PathBuf::from(".agents").join("skills"),
    ]
}

/// Links or unlinks strictly non-credential host skills, plugins, sidecars, and sanitized presets
/// so Vibe Coders keep their Antigravity 2.0 tools across accounts without leaking Google sessions.
fn reconcile_shared_skills(
    spaces_root: &Path,
    space_id: &str,
    home_dir: &Path,
    enabled: bool,
) -> Result<(), CoGravityError> {
    let gemini_dir = home_dir.join(".gemini");
    fs::create_dir_all(&gemini_dir)?;

    let real_home = UserDirs::new().map(|u| u.home_dir().to_path_buf());
    for rel in managed_skill_relative_paths() {
        let link = home_dir.join(&rel);
        if enabled {
            if let Some(target) = real_home.as_ref().map(|h| h.join(&rel)) {
                if target.is_dir() {
                    ensure_junction(&link, &target)?;
                }
            }
        } else {
            remove_junction_only(&link)?;
        }
    }

    if enabled {
        if let Some(real_h) = real_home {
            let src_gemini_md = real_h.join(".gemini").join("GEMINI.md");
            let dst_gemini_md = gemini_dir.join("GEMINI.md");
            if src_gemini_md.is_file() && !dst_gemini_md.exists() {
                let md_bytes = fs::read(&src_gemini_md)?;
                crate::atomic_write_bytes(&dst_gemini_md, &md_bytes)?;
            }

            let plugins_rel = PathBuf::from(".gemini").join("config").join("plugins");
            let skills_rel = PathBuf::from(".gemini").join("config").join("skills");
            let real_plugins_dir = real_h.join(&plugins_rel);
            let real_skills_dir = real_h.join(&skills_rel);
            let space_plugins_link = home_dir.join(&plugins_rel);
            let space_skills_link = home_dir.join(&skills_rel);

            let plugins_mode = resolve_section_sync_mode(&space_plugins_link, &real_plugins_dir);
            let skills_mode = resolve_section_sync_mode(&space_skills_link, &real_skills_dir);

            let sibling_plugin_cfgs = match plugins_mode {
                SectionSyncMode::SharedDir(target) => {
                    collect_sibling_shared_configs(spaces_root, space_id, &plugins_rel, target)
                }
                _ => Vec::new(),
            };
            let sibling_skill_cfgs = match skills_mode {
                SectionSyncMode::SharedDir(target) => {
                    collect_sibling_shared_configs(spaces_root, space_id, &skills_rel, target)
                }
                _ => Vec::new(),
            };

            let src_cfg = real_h.join(".gemini").join("config").join("config.json");
            let dst_cfg = gemini_dir.join("config").join("config.json");
            reconcile_sanitized_gemini_config_with_sources(
                &src_cfg,
                &sibling_plugin_cfgs,
                &sibling_skill_cfgs,
                plugins_mode,
                skills_mode,
                &dst_cfg,
            )?;
        }
    } else {
        prune_unshared_orphaned_marketplace_entries(home_dir)?;
    }

    Ok(())
}

/// Merges Antigravity 2.0 `app_storage.json` string-typed settings while preserving all user data:
/// - `autoCheckForUpdates`: `"false"` (prevents colliding background updater restarts)
/// - `hubSurfaceBackgroundColor`: dark surface tint matching the Space's theme preset
/// - `runInBackground`: `"false"` on initial creation so closing a Space window cleanly quits its LS
fn configure_app_storage(user_data: &Path, hub_surface_color: &str) -> Result<(), CoGravityError> {
    fs::create_dir_all(user_data)?;
    let path = user_data.join("app_storage.json");

    let mut map = if let Ok(raw) = fs::read_to_string(&path) {
        match serde_json::from_str::<Value>(&raw) {
            Ok(Value::Object(obj)) => obj,
            _ => Map::new(),
        }
    } else {
        Map::new()
    };

    map.insert(
        "autoCheckForUpdates".to_string(),
        Value::String("false".to_string()),
    );
    map.insert(
        "hubSurfaceBackgroundColor".to_string(),
        Value::String(hub_surface_color.to_string()),
    );
    map.entry("runInBackground".to_string())
        .or_insert_with(|| Value::String("false".to_string()));

    let serialized = serde_json::to_string_pretty(&Value::Object(map))?;
    crate::atomic_write_str(&path, &serialized)?;
    Ok(())
}

fn clean_stale_locks(user_data: &Path) {
    for lock_name in STALE_LOCK_FILES {
        let target = user_data.join(lock_name);
        let _ = remove_file_if_present(&target);
    }
}

fn purge_cache_dirs(user_data: &Path, names: &[&str]) -> u64 {
    let mut freed = 0u64;
    for name in names {
        let dir = user_data.join(name);
        if dir.is_dir() {
            let dir_bytes = dir_size_bytes(&dir);
            if remove_tree_no_follow(&dir).is_ok() {
                freed = freed.saturating_add(dir_bytes);
            }
        }
    }
    freed
}

/// Prepares a Space sandbox before launching Antigravity 2.0 and performs silent auto-healing
/// if the Space is not running. Returns `(SpacePaths, fingerprint_changed)`.
pub fn prepare_space_for_launch(
    spaces_root: &Path,
    space: &SpaceConfig,
    current_fingerprint: Option<&str>,
    is_currently_running: bool,
) -> Result<(SpacePaths, bool), CoGravityError> {
    validate_space_id(&space.id)?;
    let paths = space_paths(spaces_root, &space.id);
    fs::create_dir_all(&paths.user_data)?;
    fs::create_dir_all(&paths.home)?;

    ensure_user_known_folders(&paths.home)?;
    ensure_keyring_bypass_markers(&paths.home)?;
    if !is_currently_running {
        reconcile_shared_skills(
            spaces_root,
            &space.id,
            &paths.home,
            space.share_skills_and_plugins,
        )?;
    }

    let theme = resolve_theme(&space.theme_id);
    configure_app_storage(&paths.user_data, &theme.hub_surface_color)?;

    let mut fingerprint_updated = false;
    if !is_currently_running {
        clean_stale_locks(&paths.user_data);
        if let Some(fp) = current_fingerprint {
            if space.last_healed_fingerprint.as_deref() != Some(fp) {
                let _ = purge_cache_dirs(&paths.user_data, EPHEMERAL_CACHE_DIRS);
                fingerprint_updated = true;
            }
        }
    }

    Ok((paths, fingerprint_updated))
}

/// Immediately reconciles shared-skill NTFS junctions (and sanitized `config.json` provenance)
/// for an existing stopped Space so toggling **Share my installed skills, plugins & presets**
/// in **Edit Space** takes effect on disk right away without waiting for the next launch.
/// No-ops cleanly if the Space's `home` directory has not been created yet.
pub fn sync_stopped_space_shared_skills(
    spaces_root: &Path,
    space_id: &str,
    enabled: bool,
) -> Result<(), CoGravityError> {
    validate_space_id(space_id)?;
    let paths = space_paths(spaces_root, space_id);
    if !paths.home.is_dir() {
        return Ok(());
    }
    reconcile_shared_skills(spaces_root, space_id, &paths.home, enabled)
}

/// Manually heals stale crash locks and clears ephemeral GPU/V8 caches of a stopped Space
/// without touching Google sign-in sessions, projects, or conversations.
pub fn repair_stopped_space(spaces_root: &Path, space_id: &str) -> Result<u64, CoGravityError> {
    validate_space_id(space_id)?;
    let paths = space_paths(spaces_root, space_id);
    if !paths.user_data.is_dir() {
        return Ok(0);
    }
    clean_stale_locks(&paths.user_data);
    let mut freed = purge_cache_dirs(&paths.user_data, EPHEMERAL_CACHE_DIRS);
    freed = freed.saturating_add(purge_cache_dirs(&paths.user_data, REPAIR_EXTRA_DIRS));
    Ok(freed)
}

/// Signs out only a stopped Space's saved Google OAuth session & Electron login cookies
/// so the user can sign into a different Google account without losing conversations,
/// settings, theme tint, or Desktop/Start Menu shortcuts.
pub fn reset_space_account(spaces_root: &Path, space_id: &str) -> Result<(), CoGravityError> {
    validate_space_id(space_id)?;
    let paths = space_paths(spaces_root, space_id);

    let gemini_dir = paths.home.join(".gemini");
    for dir in oauth_token_dirs(&gemini_dir) {
        for name in OAUTH_TOKEN_FILES {
            remove_file_if_present(&dir.join(name))?;
        }
    }
    for dir in auth_metadata_dirs(&gemini_dir) {
        for name in AUTH_METADATA_FILES {
            remove_file_if_present(&dir.join(name))?;
        }
    }

    let app_storage_path = paths.user_data.join("app_storage.json");
    if let Ok(raw) = fs::read_to_string(&app_storage_path) {
        if let Ok(Value::Object(mut map)) = serde_json::from_str::<Value>(&raw) {
            let removed_user = map.remove("agy.onboarding.lastLoginUsername").is_some();
            let removed_tos = map.remove("agy.onboarding.lastLoginIsGcpTos").is_some();
            if removed_user || removed_tos {
                let serialized = serde_json::to_string_pretty(&Value::Object(map))?;
                crate::atomic_write_str(&app_storage_path, &serialized)?;
            }
        }
    }

    let primary_cookies = [
        paths.user_data.join("Network").join("Cookies"),
        paths.user_data.join("Cookies"),
    ];
    for cookie in primary_cookies {
        remove_file_if_present(&cookie)?;
    }

    let cookie_journals = [
        paths.user_data.join("Network").join("Cookies-journal"),
        paths.user_data.join("Cookies-journal"),
    ];
    for journal in cookie_journals {
        remove_file_if_present(&journal)?;
    }

    Ok(())
}

/// Safely deletes a Space's isolated sandbox directory, explicitly unlinking every managed NTFS
/// junction FIRST so host Desktop, Documents, Downloads, and skills/plugins are never touched.
pub fn remove_space_sandbox(spaces_root: &Path, space_id: &str) -> Result<(), CoGravityError> {
    validate_space_id(space_id)?;
    let paths = space_paths(spaces_root, space_id);
    if !paths.root.exists() {
        return Ok(());
    }

    let mut managed_junctions = vec![
        paths.home.join("Desktop"),
        paths.home.join("Documents"),
        paths.home.join("Downloads"),
    ];
    for rel in managed_skill_relative_paths() {
        managed_junctions.push(paths.home.join(rel));
    }
    for link in managed_junctions {
        remove_junction_only(&link)?;
    }

    remove_tree_no_follow(&paths.root)?;
    Ok(())
}
