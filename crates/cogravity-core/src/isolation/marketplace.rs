//! Sanitized Antigravity 2.0 `.gemini/config/config.json` preset seeding and Marketplace
//! plugin/skill provenance reconciliation across shared and unshared Spaces.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::fs_win::{is_reparse_point, junction_points_to};
use crate::CoGravityError;

/// Strictly non-identity Antigravity 2.0 `userSettings` keys safe to seed from host `.gemini/config/config.json`.
/// Machine/remote-control/billing keys (`remoteControlEnabled`, `remoteControlHostname`,
/// `globalPermissionGrants`, `useAiCredits`) are intentionally excluded.
const SAFE_USER_SETTINGS_KEYS: &[&str] = &[
    "permissionPreset",
    "autoExecutionPolicy",
    "enableTerminalSandbox",
    "nonWorkspaceFileAccessPolicy",
    "orchestratorModel",
    "orchestratorExecutorModel",
    "permissionGrantsV2Migrated",
    "sandboxEnabledAtV2Migration",
];

/// Strictly non-credential Marketplace provenance keys safe to pool and backfill across shared Spaces.
/// Per-Space `mcp` (`PluginMcpUserConfig.variables`) and local `enabled` overrides are excluded here.
const SAFE_PROVENANCE_KEYS: &[&str] = &[
    "installedFrom",
    "installProvenance",
    "installDir",
    "bundle",
    "disabledForReview",
];

fn read_json_object(path: &Path) -> Option<Map<String, Value>> {
    let raw = fs::read_to_string(path).ok()?;
    match serde_json::from_str::<Value>(&raw).ok()? {
        Value::Object(map) => Some(map),
        _ => None,
    }
}

/// Parses an RFC3339 UTC timestamp into `(whole_seconds_prefix, nanoseconds)` so fractional
/// timestamps such as `...32.315Z` sort strictly newer than `...32Z`.
pub(super) fn parse_rfc3339_sort_key(ts: &str) -> (String, u32) {
    let core = ts.trim().trim_end_matches(['Z', 'z']);
    let Some((whole, frac_raw)) = core.split_once('.') else {
        return (core.to_string(), 0);
    };
    let mut nanos = 0u32;
    let mut digits = 0u32;
    for b in frac_raw.bytes() {
        if !b.is_ascii_digit() {
            break;
        }
        if digits < 9 {
            nanos = nanos * 10 + u32::from(b - b'0');
            digits += 1;
        }
    }
    while digits < 9 {
        nanos *= 10;
        digits += 1;
    }
    (whole.to_string(), nanos)
}

fn read_plugin_manifest_version(plugins_dir: &Path, dir_name: &str) -> Option<String> {
    let manifest = read_json_object(&plugins_dir.join(dir_name).join("plugin.json"))?;
    manifest
        .get("version")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

fn entry_has_installed_from(entry: &Value) -> bool {
    entry
        .as_object()
        .and_then(|obj| obj.get("installedFrom"))
        .is_some_and(Value::is_object)
}

fn is_single_path_segment(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains(':')
}

fn entry_dir_name<'a>(key: &'a str, entry: Option<&'a Value>) -> Option<&'a str> {
    if let Some(raw_dir) = entry
        .and_then(Value::as_object)
        .and_then(|obj| obj.get("installDir"))
        .filter(|v| !v.is_null())
    {
        return raw_dir
            .as_str()
            .map(str::trim)
            .filter(|d| is_single_path_segment(d));
    }
    is_single_path_segment(key).then_some(key)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiskEntryState {
    PresentDir,
    ConfirmedAbsent,
    Unreadable,
}

fn inspect_shared_entry(root: &Path, dir_name: &str) -> DiskEntryState {
    match fs::metadata(root.join(dir_name)) {
        Ok(meta) if meta.is_dir() => DiskEntryState::PresentDir,
        Ok(_) => DiskEntryState::ConfirmedAbsent,
        Err(err) if err.kind() == ErrorKind::NotFound => DiskEntryState::ConfirmedAbsent,
        Err(_) => DiskEntryState::Unreadable,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SectionSyncMode<'a> {
    /// Space folder is a verified junction to the existing host shared directory.
    SharedDir(&'a Path),
    /// Space folder is a managed junction pointing to the host shared path, whose target dir was removed.
    SharedTargetMissing,
    /// Space folder is a verified junction to the host shared path, whose target metadata is temporarily unreadable.
    SharedTargetUnreadable,
    /// Space keeps its own local regular folder (not linked to host): skip Marketplace receipt pooling/pruning.
    LocalUnshared,
    /// Pure JSON mode (unit tests without an on-disk directory): pool receipts without disk pruning.
    #[cfg(test)]
    Unchecked,
}

impl SectionSyncMode<'_> {
    fn reads_siblings(self) -> bool {
        match self {
            Self::SharedDir(_) => true,
            #[cfg(test)]
            Self::Unchecked => true,
            Self::SharedTargetMissing
            | Self::SharedTargetUnreadable
            | Self::LocalUnshared => false,
        }
    }
}

fn candidate_disk_state<'a>(
    mode: SectionSyncMode<'_>,
    key: &'a str,
    entry: Option<&'a Value>,
) -> (DiskEntryState, Option<&'a str>) {
    let resolved_dir = entry_dir_name(key, entry);
    let state = match mode {
        SectionSyncMode::SharedDir(root) => match resolved_dir {
            Some(dir_name) => inspect_shared_entry(root, dir_name),
            None => DiskEntryState::Unreadable,
        },
        SectionSyncMode::SharedTargetMissing => DiskEntryState::ConfirmedAbsent,
        #[cfg(test)]
        SectionSyncMode::Unchecked => DiskEntryState::PresentDir,
        SectionSyncMode::LocalUnshared | SectionSyncMode::SharedTargetUnreadable => {
            unreachable!()
        }
    };
    (state, resolved_dir)
}

fn provenance_rank(
    obj: &Map<String, Value>,
    manifest_version: Option<&str>,
    source_rank: u8,
) -> (bool, (String, u32), u8) {
    let version_matches_disk = manifest_version.is_some_and(|disk_ver| {
        obj.get("installedFrom")
            .and_then(Value::as_object)
            .and_then(|ifrom| ifrom.get("version"))
            .and_then(Value::as_str)
            .map(str::trim)
            == Some(disk_ver)
    });
    let installed_at = obj
        .get("installProvenance")
        .and_then(Value::as_object)
        .and_then(|prov| prov.get("installedAt"))
        .and_then(Value::as_str)
        .map_or_else(|| (String::new(), 0), parse_rfc3339_sort_key);
    (version_matches_disk, installed_at, source_rank)
}

fn extract_safe_provenance(obj: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for &key in SAFE_PROVENANCE_KEYS {
        if let Some(val) = obj.get(key) {
            out.insert(key.to_string(), val.clone());
        }
    }
    out
}

fn build_safe_user_settings(host_map: &Map<String, Value>) -> Option<Map<String, Value>> {
    let Value::Object(settings) = host_map.get("userSettings")? else {
        return None;
    };
    let mut safe_settings = Map::new();
    for &key in SAFE_USER_SETTINGS_KEYS {
        if let Some(val) = settings.get(key) {
            safe_settings.insert(key.to_string(), val.clone());
        }
    }
    (!safe_settings.is_empty()).then_some(safe_settings)
}

fn section_object<'a>(map: &'a Map<String, Value>, section: &str) -> Option<&'a Map<String, Value>> {
    map.get(section).and_then(Value::as_object)
}

/// Reconciles either `"plugins"` or `"skills"` inside a Space's `config.json`:
/// - Pools `installedFrom` and `installProvenance` across Primary and sibling shared Spaces.
/// - Replaces the allowlisted provenance fields as a unit on existing Space entries while preserving
///   per-Space `enabled` toggles and `mcp` variables (and stripping donor `mcp` variables).
/// - Drops orphaned Marketplace entries (`installedFrom` present) only on confirmed disk absence
///   (preserving entries on unreadable metadata, built-in non-`installedFrom` toggles such as `swarm`,
///   and local non-junction Space folders).
fn reconcile_provenance_section(
    section: &str,
    primary_map: &Map<String, Value>,
    sibling_maps: &[Map<String, Value>],
    mode: SectionSyncMode<'_>,
    dst_map: &mut Map<String, Value>,
) -> bool {
    if matches!(mode, SectionSyncMode::SharedTargetUnreadable) {
        return false;
    }

    let mut all_keys = BTreeSet::new();
    if let Some(p_entries) = section_object(primary_map, section) {
        all_keys.extend(p_entries.keys().cloned());
    }
    if !matches!(mode, SectionSyncMode::LocalUnshared) {
        for sib in sibling_maps {
            if let Some(s_entries) = section_object(sib, section) {
                all_keys.extend(s_entries.keys().cloned());
            }
        }
    }
    if let Some(d_entries) = section_object(dst_map, section) {
        all_keys.extend(d_entries.keys().cloned());
    }
    if all_keys.is_empty() {
        return false;
    }

    let section_existed = dst_map.get(section).is_some_and(Value::is_object);
    let mut dst_entries = dst_map
        .get(section)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut changed = false;

    for key in all_keys {
        let primary_val = section_object(primary_map, section).and_then(|m| m.get(&key));

        if matches!(mode, SectionSyncMode::LocalUnshared) {
            if section == "plugins" && !dst_entries.contains_key(&key) {
                if let Some(p_val) = primary_val {
                    if !entry_has_installed_from(p_val) {
                        if let Some(p_obj) = p_val.as_object() {
                            let mut seeded = extract_safe_provenance(p_obj);
                            if let Some(Value::Bool(enabled)) = p_obj.get("enabled") {
                                seeded.insert("enabled".to_string(), Value::Bool(*enabled));
                            }
                            if !seeded.is_empty() {
                                dst_entries.insert(key, Value::Object(seeded));
                                changed = true;
                            }
                        }
                    }
                }
            }
            continue;
        }

        let mut best_rank: Option<(bool, (String, u32), u8)> = None;
        let mut best_prov: Option<Map<String, Value>> = None;
        let mut any_marketplace_unreadable = false;

        let mut consider = |candidate: Option<&Value>, source_rank: u8| {
            let Some(val) = candidate else {
                return;
            };
            if !entry_has_installed_from(val) {
                return;
            }
            let (disk_state, resolved_dir) = candidate_disk_state(mode, &key, Some(val));
            match disk_state {
                DiskEntryState::PresentDir => {}
                DiskEntryState::Unreadable => {
                    any_marketplace_unreadable = true;
                    return;
                }
                DiskEntryState::ConfirmedAbsent => return,
            }
            let manifest_version = if section == "plugins" {
                match (mode, resolved_dir) {
                    (SectionSyncMode::SharedDir(root), Some(dir_name)) => {
                        read_plugin_manifest_version(root, dir_name)
                    }
                    _ => None,
                }
            } else {
                None
            };
            if let Some(obj) = val.as_object() {
                let rank = provenance_rank(obj, manifest_version.as_deref(), source_rank);
                if best_rank.as_ref().is_none_or(|curr| rank > *curr) {
                    best_rank = Some(rank);
                    best_prov = Some(extract_safe_provenance(obj));
                }
            }
        };

        consider(primary_val, 2);
        for sib in sibling_maps {
            consider(section_object(sib, section).and_then(|m| m.get(&key)), 1);
        }
        consider(dst_entries.get(&key), 0);

        if let Some(win) = best_prov {
            if let Some(Value::Object(dst_obj)) = dst_entries.get_mut(&key) {
                for &pkey in SAFE_PROVENANCE_KEYS {
                    match win.get(pkey) {
                        Some(pval) => {
                            if dst_obj.get(pkey) != Some(pval) {
                                dst_obj.insert(pkey.to_string(), pval.clone());
                                changed = true;
                            }
                        }
                        None => {
                            if dst_obj.remove(pkey).is_some() {
                                changed = true;
                            }
                        }
                    }
                }
            } else {
                let mut new_obj = Map::new();
                if section == "plugins" {
                    if let Some(Value::Bool(enabled)) =
                        primary_val.and_then(Value::as_object).and_then(|o| o.get("enabled"))
                    {
                        new_obj.insert("enabled".to_string(), Value::Bool(*enabled));
                    }
                }
                for (k, v) in win {
                    new_obj.insert(k, v);
                }
                dst_entries.insert(key, Value::Object(new_obj));
                changed = true;
            }
        } else if any_marketplace_unreadable {
            continue;
        } else if let Some(existing) = dst_entries.get(&key) {
            if entry_has_installed_from(existing) {
                dst_entries.remove(&key);
                changed = true;
            }
        } else if let Some(p_val) = primary_val {
            if entry_has_installed_from(p_val) {
                continue;
            }
            let Some(p_obj) = p_val.as_object() else {
                continue;
            };
            let (p_disk_state, _) = candidate_disk_state(mode, &key, Some(p_val));
            if p_disk_state == DiskEntryState::Unreadable {
                continue;
            }
            let mut seeded = extract_safe_provenance(p_obj);
            if section == "plugins" {
                if let Some(Value::Bool(enabled)) = p_obj.get("enabled") {
                    seeded.insert("enabled".to_string(), Value::Bool(*enabled));
                }
            }
            if p_disk_state == DiskEntryState::PresentDir
                || (section == "plugins" && !seeded.is_empty())
            {
                dst_entries.insert(key, Value::Object(seeded));
                changed = true;
            }
        }
    }

    if changed && (!dst_entries.is_empty() || section_existed) {
        dst_map.insert(section.to_string(), Value::Object(dst_entries));
    }
    changed
}

/// Seeds a sanitized `.gemini/config/config.json` on first Space setup (preserving safe
/// non-identity permission/model presets while stripping remote-control, billing, and per-Space
/// `mcp` variables), pools Marketplace `installedFrom` provenance across Primary and sibling
/// shared Spaces, backfills or upgrades existing Space entries as a unit without clobbering
/// Space-local `enabled` toggles, and cleans up uninstalled Marketplace receipts absent from disk.
pub(super) fn reconcile_sanitized_gemini_config_with_sources(
    primary_cfg: &Path,
    sibling_plugin_cfgs: &[PathBuf],
    sibling_skill_cfgs: &[PathBuf],
    plugins_mode: SectionSyncMode<'_>,
    skills_mode: SectionSyncMode<'_>,
    dst_cfg: &Path,
) -> Result<(), CoGravityError> {
    let primary_map = read_json_object(primary_cfg).unwrap_or_default();
    let sibling_plugin_maps: Vec<Map<String, Value>> = if plugins_mode.reads_siblings() {
        sibling_plugin_cfgs
            .iter()
            .filter_map(|p| read_json_object(p))
            .collect()
    } else {
        Vec::new()
    };
    let sibling_skill_maps: Vec<Map<String, Value>> = if skills_mode.reads_siblings() {
        sibling_skill_cfgs
            .iter()
            .filter_map(|p| read_json_object(p))
            .collect()
    } else {
        Vec::new()
    };

    let dst_existed = dst_cfg.exists();
    let mut dst_map = if dst_existed {
        let Some(parsed) = read_json_object(dst_cfg) else {
            return Ok(());
        };
        parsed
    } else {
        Map::new()
    };

    if !dst_existed
        && primary_map.is_empty()
        && sibling_plugin_maps.is_empty()
        && sibling_skill_maps.is_empty()
    {
        return Ok(());
    }

    let mut changed = false;

    if !dst_existed {
        if let Some(safe_settings) = build_safe_user_settings(&primary_map) {
            dst_map.insert("userSettings".to_string(), Value::Object(safe_settings));
            changed = true;
        }
    }

    if let Some(src_sidecars) = section_object(&primary_map, "sidecars") {
        let mut sidecars_changed = false;
        let mut dst_sidecars = dst_map
            .get("sidecars")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for (k, v) in src_sidecars {
            if !dst_sidecars.contains_key(k) {
                dst_sidecars.insert(k.clone(), v.clone());
                sidecars_changed = true;
            }
        }
        if sidecars_changed {
            dst_map.insert("sidecars".to_string(), Value::Object(dst_sidecars));
            changed = true;
        }
    }

    if reconcile_provenance_section(
        "plugins",
        &primary_map,
        &sibling_plugin_maps,
        plugins_mode,
        &mut dst_map,
    ) {
        changed = true;
    }

    if reconcile_provenance_section(
        "skills",
        &primary_map,
        &sibling_skill_maps,
        skills_mode,
        &mut dst_map,
    ) {
        changed = true;
    }

    if (!dst_existed && !dst_map.is_empty()) || (dst_existed && changed) {
        if let Some(parent) = dst_cfg.parent() {
            fs::create_dir_all(parent)?;
        }
        let serialized = serde_json::to_string_pretty(&Value::Object(dst_map))?;
        crate::atomic_write_str(dst_cfg, &serialized)?;
    }

    Ok(())
}

/// Removes orphaned Marketplace `installedFrom` receipts from `<home>/.gemini/config/config.json`
/// after `share_skills_and_plugins` is toggled off and shared junctions have been unlinked.
///
/// Preserves:
/// - Built-in non-`installedFrom` toggles (such as `swarm`) and `userSettings`
/// - Any plugin or skill whose bundle folder genuinely exists locally inside the Space
/// - Entries whose disk metadata cannot be read cleanly (`Unreadable`)
pub(super) fn prune_unshared_orphaned_marketplace_entries(
    home_dir: &Path,
) -> Result<(), CoGravityError> {
    let dst_cfg = home_dir.join(".gemini").join("config").join("config.json");
    if !dst_cfg.is_file() {
        return Ok(());
    }
    let Some(mut dst_map) = read_json_object(&dst_cfg) else {
        return Ok(());
    };

    let sections = [
        ("plugins", PathBuf::from(".gemini").join("config").join("plugins")),
        ("skills", PathBuf::from(".gemini").join("config").join("skills")),
    ];

    let mut changed = false;
    for (section, rel_dir) in sections {
        let Some(Value::Object(entries)) = dst_map.get_mut(section) else {
            continue;
        };
        let local_root = home_dir.join(rel_dir);
        let root_meta = fs::symlink_metadata(&local_root);

        let keys_to_remove: Vec<String> = match root_meta {
            Err(err) if err.kind() == ErrorKind::NotFound => entries
                .iter()
                .filter(|(_, val)| entry_has_installed_from(val))
                .map(|(k, _)| k.clone())
                .collect(),
            Err(_) => Vec::new(),
            Ok(meta) if meta.is_dir() && !is_reparse_point(&meta) => entries
                .iter()
                .filter(|(key, val)| {
                    if !entry_has_installed_from(val) {
                        return false;
                    }
                    let Some(dir_name) = entry_dir_name(key, Some(val)) else {
                        return false;
                    };
                    inspect_shared_entry(&local_root, dir_name) == DiskEntryState::ConfirmedAbsent
                })
                .map(|(k, _)| k.clone())
                .collect(),
            Ok(_) => Vec::new(),
        };

        for key in keys_to_remove {
            if entries.remove(&key).is_some() {
                changed = true;
            }
        }
    }

    if changed {
        let serialized = serde_json::to_string_pretty(&Value::Object(dst_map))?;
        crate::atomic_write_str(&dst_cfg, &serialized)?;
    }

    Ok(())
}

#[cfg(test)]
pub(super) fn reconcile_sanitized_gemini_config(
    src_cfg: &Path,
    dst_cfg: &Path,
) -> Result<(), CoGravityError> {
    reconcile_sanitized_gemini_config_with_sources(
        src_cfg,
        &[],
        &[],
        SectionSyncMode::Unchecked,
        SectionSyncMode::Unchecked,
        dst_cfg,
    )
}

pub(super) fn classify_junction_target_metadata<'a>(
    host_target: &'a Path,
    meta_result: std::io::Result<fs::Metadata>,
) -> SectionSyncMode<'a> {
    match meta_result {
        Ok(meta) if meta.is_dir() => SectionSyncMode::SharedDir(host_target),
        Ok(_) => SectionSyncMode::SharedTargetMissing,
        Err(err) if err.kind() == ErrorKind::NotFound => SectionSyncMode::SharedTargetMissing,
        Err(_) => SectionSyncMode::SharedTargetUnreadable,
    }
}

pub(super) fn resolve_section_sync_mode<'a>(
    link: &Path,
    host_target: &'a Path,
) -> SectionSyncMode<'a> {
    if junction_points_to(link, host_target) {
        classify_junction_target_metadata(host_target, fs::metadata(host_target))
    } else if fs::symlink_metadata(link).is_ok() {
        SectionSyncMode::LocalUnshared
    } else {
        match fs::metadata(host_target) {
            Err(err) if err.kind() == ErrorKind::NotFound => SectionSyncMode::SharedTargetMissing,
            _ => SectionSyncMode::LocalUnshared,
        }
    }
}

pub(super) fn collect_sibling_shared_configs(
    spaces_root: &Path,
    current_space_id: &str,
    rel_folder: &Path,
    expected_target: &Path,
) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(spaces_root) else {
        return Vec::new();
    };
    let mut cfgs = Vec::new();
    for entry in entries.flatten() {
        let sib_name = entry.file_name();
        let sib_str = sib_name.to_string_lossy();
        let is_self = if cfg!(windows) {
            sib_str.eq_ignore_ascii_case(current_space_id)
        } else {
            sib_str == current_space_id
        };
        if is_self {
            continue;
        }
        let sib_home = entry.path().join("home");
        let sib_link = sib_home.join(rel_folder);
        let sib_cfg = sib_home.join(".gemini").join("config").join("config.json");
        if junction_points_to(&sib_link, expected_target) && sib_cfg.is_file() {
            cfgs.push(sib_cfg);
        }
    }
    cfgs.sort();
    cfgs
}
