//! Tauri v2 desktop backend and zero-RAM headless shortcut entrypoint for **CoGravity**.
//!
//! - When invoked as `CoGravity.exe --launch <space-id>` from a Desktop or Start Menu
//!   shortcut, spawns the isolated Antigravity 2.0 Space detached and returns immediately
//!   before initializing Tauri or WebView2 (`0 MB` idle RAM).
//! - When opened interactively, creates the `"main"` window inside `.setup(...)` from
//!   `tauri.conf.json` (`"create": false`) and attaches `.data_directory(<portable_dir>\WebView2)`
//!   in Portable Mode so `%LOCALAPPDATA%\dev.cogravity.app` stays untouched and child
//!   processes never inherit `WEBVIEW2_USER_DATA_FOLDER`.

mod error;

use std::path::PathBuf;

use cogravity_core::{
    accept_current_terms, all_themes, create_space_shortcuts, detect_main_account,
    detect_space_account, focus_process_window, focus_space_window, generate_space_icon,
    has_accepted_current_terms, has_any_space_shortcut, has_space_shortcut, launch_space_detached,
    load_settings, normalize_ui_language, open_creator_linkedin_url, open_directory_in_explorer,
    open_official_github_url, portable_dir, record_headless_launch_error, remove_space,
    remove_space_sandbox, remove_space_shortcuts, repair_stopped_space,
    reset_space_account as core_reset_space_account, resolve_antigravity_exe, resolve_theme,
    apply_proxy_env_to_current_process, check_proxy_nodes, confirm_proxy_check_for_launch,
    ensure_proxy_daemon, run_proxy_daemon, stop_proxy_daemon_if_running, validate_proxy_config,
    ProxyCheckReport, ProxyConfig, PROXY_BYPASS_LIST, PROXY_DAEMON_ARG,
    save_settings, scan_antigravity_processes, scan_running_spaces, space_paths, stop_space_by_id,
    sync_stopped_space_shared_skills, take_headless_launch_error, terminate_orphan_space_helpers,
    update_space, validate_space_id, validate_space_update, with_locked_settings_mut, AppSettings,
    DetectedAccount, LiveSpaceMetrics, SpaceConfig, SpaceThemePreset, CREATOR_LINKEDIN_URL,
    CURRENT_TERMS_VERSION, OFFICIAL_GITHUB_REPO_URL,
};
use serde::{Deserialize, Serialize};

use crate::error::{CommandError, CommandErrorCode};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum DuplicateAccountOwner {
    Primary,
    Space { id: String, name: String },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MainAccountView {
    email: Option<String>,
    signed_in: bool,
    running: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SpaceView {
    id: String,
    name: String,
    theme_id: String,
    badge_color: String,
    hub_surface_color: String,
    share_skills_and_plugins: bool,
    has_desktop_shortcut: bool,
    shortcut_name: String,
    running: bool,
    pid: Option<u32>,
    ram_mb: Option<u64>,
    process_count: Option<usize>,
    account: DetectedAccount,
    duplicate_account: Option<DuplicateAccountOwner>,
    sandbox_path: String,
}

fn ensure_terms_accepted(settings: &AppSettings) -> Result<(), CommandError> {
    if has_accepted_current_terms(settings) {
        Ok(())
    } else {
        Err(CommandError::terms_required())
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DashboardState {
    app_version: String,
    portable_mode: bool,
    ui_language: String,
    terms_accepted: bool,
    terms_version: u32,
    creator_linkedin_url: String,
    official_github_url: String,
    antigravity_found: bool,
    antigravity_path: Option<String>,
    spaces_root: String,
    global_proxy: ProxyConfig,
    main_account: MainAccountView,
    themes: Vec<SpaceThemePreset>,
    spaces: Vec<SpaceView>,
    last_launch_error: Option<CommandError>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateSpaceInput {
    name: String,
    theme_id: String,
    share_skills_and_plugins: bool,
    create_shortcut: bool,
    launch_now: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateSpaceInput {
    id: String,
    name: String,
    theme_id: String,
    share_skills_and_plugins: bool,
    create_shortcut: bool,
}

/// Symmetrically resolves whether `space_id`'s signed-in email collides with Primary Antigravity 2.0
/// or any other configured Space, returning a typed `DuplicateAccountOwner` immune to name collisions.
fn resolve_duplicate_owner(
    space_id: &str,
    email: Option<&str>,
    main_email: Option<&str>,
    all_space_accounts: &[(String, String, Option<String>)],
) -> Option<DuplicateAccountOwner> {
    let needle = email?.trim();
    if needle.is_empty() {
        return None;
    }
    if main_email
        .map(str::trim)
        .is_some_and(|primary| !primary.is_empty() && primary.eq_ignore_ascii_case(needle))
    {
        return Some(DuplicateAccountOwner::Primary);
    }
    all_space_accounts
        .iter()
        .find_map(|(other_id, other_name, other_email)| {
            if other_id == space_id {
                return None;
            }
            other_email
                .as_deref()
                .map(str::trim)
                .filter(|e| !e.is_empty() && e.eq_ignore_ascii_case(needle))
                .map(|_| DuplicateAccountOwner::Space {
                    id: other_id.clone(),
                    name: other_name.clone(),
                })
        })
}

fn build_space_view_with_account(
    settings: &AppSettings,
    space: &SpaceConfig,
    live: Option<LiveSpaceMetrics>,
    account: DetectedAccount,
    duplicate_account: Option<DuplicateAccountOwner>,
) -> SpaceView {
    let theme = resolve_theme(&space.theme_id);
    let paths = space_paths(&settings.spaces_root, &space.id);
    let label = shortcut_label_for_space(settings, space);
    let shortcut_present = has_space_shortcut(&label) || has_space_shortcut(&space.name);
    let actual_shortcut_name = if has_space_shortcut(&label) {
        cogravity_core::shortcut_file_name(&label)
    } else {
        cogravity_core::shortcut_file_name(&space.name)
    };

    SpaceView {
        id: space.id.clone(),
        name: space.name.clone(),
        theme_id: theme.id,
        badge_color: theme.badge_color,
        hub_surface_color: theme.hub_surface_color,
        share_skills_and_plugins: space.share_skills_and_plugins,
        has_desktop_shortcut: shortcut_present,
        shortcut_name: actual_shortcut_name,
        running: live.is_some(),
        pid: live.map(|m| m.root_pid),
        ram_mb: live.map(|m| m.ram_mb),
        process_count: live.map(|m| m.process_count),
        account,
        duplicate_account,
        sandbox_path: paths.root.to_string_lossy().to_string(),
    }
}

fn collect_space_accounts(settings: &AppSettings) -> Vec<(String, String, DetectedAccount)> {
    settings
        .spaces
        .iter()
        .map(|space| {
            let paths = space_paths(&settings.spaces_root, &space.id);
            let account = detect_space_account(&paths.root);
            (space.id.clone(), space.name.clone(), account)
        })
        .collect()
}

fn build_single_space_view(
    settings: &AppSettings,
    space: &SpaceConfig,
    live: Option<LiveSpaceMetrics>,
) -> SpaceView {
    let main_email = detect_main_account().email;
    let detected = collect_space_accounts(settings);
    let email_index: Vec<(String, String, Option<String>)> = detected
        .iter()
        .map(|(id, name, acct)| (id.clone(), name.clone(), acct.email.clone()))
        .collect();
    let account = detected
        .into_iter()
        .find(|(id, _, _)| id == &space.id)
        .map(|(_, _, acct)| acct)
        .unwrap_or_else(|| {
            let paths = space_paths(&settings.spaces_root, &space.id);
            detect_space_account(&paths.root)
        });
    let dup = resolve_duplicate_owner(
        &space.id,
        account.email.as_deref(),
        main_email.as_deref(),
        &email_index,
    );
    build_space_view_with_account(settings, space, live, account, dup)
}

fn build_dashboard_state(settings: &AppSettings) -> DashboardState {
    let resolved_exe = resolve_antigravity_exe(settings.antigravity_exe.as_deref()).ok();
    let scan =
        scan_antigravity_processes(&settings.spaces_root, &settings.spaces, resolved_exe.as_deref());
    let main_detected = detect_main_account();
    let main_email = main_detected.email.clone();

    let detected = collect_space_accounts(settings);
    let email_index: Vec<(String, String, Option<String>)> = detected
        .iter()
        .map(|(id, name, acct)| (id.clone(), name.clone(), acct.email.clone()))
        .collect();

    let mut spaces = Vec::with_capacity(settings.spaces.len());
    for (space, (_, _, account)) in settings.spaces.iter().zip(detected) {
        let dup = resolve_duplicate_owner(
            &space.id,
            account.email.as_deref(),
            main_email.as_deref(),
            &email_index,
        );
        let live = scan.spaces.get(&space.id).copied();
        spaces.push(build_space_view_with_account(settings, space, live, account, dup));
    }

    DashboardState {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        portable_mode: portable_dir().is_some(),
        ui_language: normalize_ui_language(&settings.ui_language).to_string(),
        terms_accepted: has_accepted_current_terms(settings),
        terms_version: CURRENT_TERMS_VERSION,
        creator_linkedin_url: CREATOR_LINKEDIN_URL.to_string(),
        official_github_url: OFFICIAL_GITHUB_REPO_URL.to_string(),
        antigravity_found: resolved_exe.is_some(),
        antigravity_path: resolved_exe.map(|p| p.to_string_lossy().to_string()),
        spaces_root: settings.spaces_root.to_string_lossy().to_string(),
        global_proxy: settings.global_proxy.clone(),
        main_account: MainAccountView {
            email: main_detected.email,
            signed_in: main_detected.signed_in,
            running: scan.main_running,
        },
        themes: all_themes(),
        spaces,
        last_launch_error: take_headless_launch_error().map(CommandError::decode_from_headless_file),
    }
}

fn shortcut_label_for_space(settings: &AppSettings, space: &SpaceConfig) -> String {
    let paths = space_paths(&settings.spaces_root, &space.id);
    if let Some(email) = detect_space_account(&paths.root).email {
        let trimmed = email.trim().to_string();
        if !trimmed.is_empty() {
            let collides = settings.spaces.iter().any(|other| {
                if other.id == space.id {
                    return false;
                }
                let other_paths = space_paths(&settings.spaces_root, &other.id);
                detect_space_account(&other_paths.root)
                    .email
                    .as_deref()
                    .is_some_and(|e| e.trim().eq_ignore_ascii_case(&trimmed))
            });
            if !collides {
                return trimmed;
            }
        }
    }
    space.name.clone()
}

fn sync_shortcut_for_space(
    settings: &AppSettings,
    space: &SpaceConfig,
    enabled: bool,
) -> Result<bool, CommandError> {
    let label = shortcut_label_for_space(settings, space);
    if !enabled {
        remove_space_shortcuts(&space.name);
        if !label.eq_ignore_ascii_case(&space.name) {
            remove_space_shortcuts(&label);
        }
        return Ok(false);
    }

    let cogravity_exe = std::env::current_exe().map_err(|e| {
        CommandError::simple(
            CommandErrorCode::ShortcutFailed,
            format!("Could not resolve CoGravity executable path: {e}"),
        )
    })?;
    let antigravity_exe = resolve_antigravity_exe(settings.antigravity_exe.as_deref())?;
    let paths = space_paths(&settings.spaces_root, &space.id);
    let theme = resolve_theme(&space.theme_id);
    let custom_ico = generate_space_icon(
        &paths.root,
        &theme.id,
        &theme.badge_color,
        &antigravity_exe,
    )?;

    create_space_shortcuts(
        &space.id,
        &label,
        &cogravity_exe,
        &antigravity_exe,
        Some(custom_ico.as_path()),
    )?;
    if !cogravity_core::shortcut_file_name(&label)
        .eq_ignore_ascii_case(&cogravity_core::shortcut_file_name(&space.name))
    {
        remove_space_shortcuts(&space.name);
    }
    Ok(true)
}

async fn run_blocking<T, F>(task: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CommandError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|e| {
            CommandError::simple(
                CommandErrorCode::TaskJoinFailed,
                format!("Background task error: {e}"),
            )
        })?
}

#[tauri::command]
async fn get_dashboard_state() -> Result<DashboardState, CommandError> {
    run_blocking(|| {
        let settings = load_settings()?;
        Ok(build_dashboard_state(&settings))
    })
    .await
}

#[tauri::command]
async fn create_space(input: CreateSpaceInput) -> Result<SpaceView, CommandError> {
    run_blocking(move || {
        with_locked_settings_mut::<SpaceView, CommandError, _>(|settings| {
            ensure_terms_accepted(settings)?;
            if input.create_shortcut || input.launch_now {
                resolve_antigravity_exe(settings.antigravity_exe.as_deref())?;
            }

            let space = cogravity_core::create_space(
                settings,
                input.name,
                input.theme_id,
                input.share_skills_and_plugins,
                input.create_shortcut,
            )?;

            if input.create_shortcut {
                if let Err(err) = sync_shortcut_for_space(settings, &space, true) {
                    let actual_shortcut = has_space_shortcut(&space.name);
                    if let Some(saved) = settings.spaces.iter_mut().find(|s| s.id == space.id) {
                        saved.has_desktop_shortcut = actual_shortcut;
                    }
                    let detail = match save_settings(settings) {
                        Ok(_) => err.detail,
                        Err(save_err) => {
                            format!("{} (rollback save also failed: {save_err})", err.detail)
                        }
                    };
                    return Err(CommandError::partial_save(
                        CommandErrorCode::CreatedButShortcutFailed,
                        space.name,
                        detail,
                    ));
                }
            }

            if input.launch_now {
                if let Err(err) = launch_space_detached(settings, &space.id) {
                    return Err(CommandError::partial_save(
                        CommandErrorCode::CreatedButLaunchFailed,
                        space.name,
                        err.to_string(),
                    ));
                }
            }

            let live = scan_running_spaces(&settings.spaces_root, &settings.spaces);
            let view = build_single_space_view(settings, &space, live.get(&space.id).copied());
            Ok((view, false))
        })
    })
    .await
}

#[tauri::command]
async fn update_space_config(input: UpdateSpaceInput) -> Result<SpaceView, CommandError> {
    run_blocking(move || {
        with_locked_settings_mut::<SpaceView, CommandError, _>(|settings| {
            ensure_terms_accepted(settings)?;
            if input.create_shortcut {
                resolve_antigravity_exe(settings.antigravity_exe.as_deref())?;
            }
            let trimmed_name = validate_space_update(settings, &input.id, &input.name)?;

            let live = scan_running_spaces(&settings.spaces_root, &settings.spaces);
            if !live.contains_key(&input.id) {
                sync_stopped_space_shared_skills(
                    &settings.spaces_root,
                    &input.id,
                    input.share_skills_and_plugins,
                )?;
            }

            let (previous_name, updated) = update_space(
                settings,
                &input.id,
                trimmed_name,
                input.theme_id,
                input.share_skills_and_plugins,
                input.create_shortcut,
            )?;

            let old_shortcut_file = cogravity_core::shortcut_file_name(&previous_name);
            let new_shortcut_file = cogravity_core::shortcut_file_name(&updated.name);
            let shortcut_renamed = !old_shortcut_file.eq_ignore_ascii_case(&new_shortcut_file);

            let shortcut_res = sync_shortcut_for_space(settings, &updated, input.create_shortcut);
            if shortcut_renamed && shortcut_res.is_ok() {
                remove_space_shortcuts(&previous_name);
            }
            if let Err(err) = shortcut_res {
                let actual_shortcut = has_space_shortcut(&updated.name);
                if let Some(saved) = settings.spaces.iter_mut().find(|s| s.id == updated.id) {
                    saved.has_desktop_shortcut = actual_shortcut;
                }
                let detail = match save_settings(settings) {
                    Ok(_) => err.detail,
                    Err(save_err) => {
                        format!("{} (rollback save also failed: {save_err})", err.detail)
                    }
                };
                return Err(CommandError::partial_save(
                    CommandErrorCode::UpdatedButShortcutFailed,
                    updated.name,
                    detail,
                ));
            }

            let view = build_single_space_view(settings, &updated, live.get(&updated.id).copied());
            Ok((view, false))
        })
    })
    .await
}

#[tauri::command]
async fn launch_space(id: String) -> Result<u32, CommandError> {
    run_blocking(move || {
        with_locked_settings_mut::<u32, CommandError, _>(|settings| {
            ensure_terms_accepted(settings)?;
            if let Some(local_proxy_url) = ensure_proxy_daemon(settings)? {
                let report = check_proxy_nodes(&local_proxy_url);
                if report.spam_blocked || report.passed == 0 {
                    return Err(CommandError::simple(
                        CommandErrorCode::ProcessFailed,
                        format!("Proxy check failed; launch blocked:\n{}", report.format_summary()),
                    ));
                }
            }
            let pid = launch_space_detached(settings, &id)?;
            Ok((pid, false))
        })
    })
    .await
}

#[tauri::command]
async fn focus_space(id: String) -> Result<(), CommandError> {
    run_blocking(move || {
        let settings = load_settings()?;
        ensure_terms_accepted(&settings)?;
        let space = settings
            .spaces
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| CommandError::space_not_found(id.clone()))?;
        let live = scan_running_spaces(&settings.spaces_root, &settings.spaces);
        let metrics = live.get(&space.id).ok_or_else(|| {
            CommandError::simple(
                CommandErrorCode::SpaceNotRunning,
                "This Space is not currently running.",
            )
        })?;
        if focus_space_window(&settings.spaces_root, &space.id)
            || focus_process_window(metrics.root_pid)
        {
            Ok(())
        } else {
            Err(CommandError::simple(
                CommandErrorCode::WindowFocusFailed,
                "Could not bring the Antigravity 2.0 window to the front.",
            ))
        }
    })
    .await
}

#[tauri::command]
async fn stop_space(id: String) -> Result<(), CommandError> {
    run_blocking(move || {
        let settings = load_settings()?;
        ensure_terms_accepted(&settings)?;
        let space = settings
            .spaces
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| CommandError::space_not_found(id.clone()))?;
        stop_space_by_id(&settings.spaces_root, &space.id)?;
        Ok(())
    })
    .await
}

#[tauri::command]
async fn toggle_space_shortcut(id: String, enabled: bool) -> Result<bool, CommandError> {
    run_blocking(move || {
        with_locked_settings_mut::<bool, CommandError, _>(|settings| {
            ensure_terms_accepted(settings)?;
            let space = settings
                .spaces
                .iter()
                .find(|s| s.id == id)
                .cloned()
                .ok_or_else(|| CommandError::space_not_found(id.clone()))?;

            let state = sync_shortcut_for_space(settings, &space, enabled)?;
            if let Some(target) = settings.spaces.iter_mut().find(|s| s.id == id) {
                target.has_desktop_shortcut = state;
            }
            Ok((state, true))
        })
    })
    .await
}

#[tauri::command]
async fn repair_space(id: String) -> Result<u64, CommandError> {
    run_blocking(move || {
        let settings = load_settings()?;
        ensure_terms_accepted(&settings)?;
        let space = settings
            .spaces
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| CommandError::space_not_found(id.clone()))?;
        let live = scan_running_spaces(&settings.spaces_root, &settings.spaces);
        if live.contains_key(&space.id) {
            return Err(CommandError::simple(
                CommandErrorCode::SpaceRunningBeforeRepair,
                "Close this Space's Antigravity 2.0 window first before repairing.",
            ));
        }
        terminate_orphan_space_helpers(&settings.spaces_root, &space.id);
        let freed = repair_stopped_space(&settings.spaces_root, &space.id)?;
        Ok(freed)
    })
    .await
}

#[tauri::command]
async fn reset_space_account(id: String) -> Result<SpaceView, CommandError> {
    run_blocking(move || {
        let settings = load_settings()?;
        ensure_terms_accepted(&settings)?;
        let live = scan_running_spaces(&settings.spaces_root, &settings.spaces);
        if live.contains_key(&id) {
            return Err(CommandError::simple(
                CommandErrorCode::SpaceRunningBeforeSwitchAccount,
                "Close this Space's Antigravity 2.0 window first before switching its Google account.",
            ));
        }
        let space = settings
            .spaces
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .ok_or_else(|| CommandError::space_not_found(id.clone()))?;

        terminate_orphan_space_helpers(&settings.spaces_root, &space.id);
        core_reset_space_account(&settings.spaces_root, &space.id)?;
        Ok(build_single_space_view(&settings, &space, None))
    })
    .await
}

#[tauri::command]
async fn delete_space(id: String) -> Result<(), CommandError> {
    run_blocking(move || {
        with_locked_settings_mut::<(), CommandError, _>(|settings| {
            ensure_terms_accepted(settings)?;
            let live = scan_running_spaces(&settings.spaces_root, &settings.spaces);
            if live.contains_key(&id) {
                return Err(CommandError::simple(
                    CommandErrorCode::SpaceRunningBeforeDelete,
                    "Close this Space's Antigravity 2.0 window before deleting it.",
                ));
            }
            let space = settings
                .spaces
                .iter()
                .find(|s| s.id == id)
                .cloned()
                .ok_or_else(|| CommandError::space_not_found(id.clone()))?;

            remove_space_shortcuts(&space.name);
            let email_label = shortcut_label_for_space(settings, &space);
            if !email_label.eq_ignore_ascii_case(&space.name) {
                remove_space_shortcuts(&email_label);
            }
            terminate_orphan_space_helpers(&settings.spaces_root, &space.id);
            remove_space_sandbox(&settings.spaces_root, &space.id)?;
            remove_space(settings, &space.id)?;
            Ok(((), false))
        })
    })
    .await
}

#[tauri::command]
async fn set_antigravity_path(path: Option<String>) -> Result<DashboardState, CommandError> {
    run_blocking(move || {
        with_locked_settings_mut::<DashboardState, CommandError, _>(|settings| {
            ensure_terms_accepted(settings)?;
            let cleaned = path
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .map(PathBuf::from);
            if let Some(ref custom) = cleaned {
                resolve_antigravity_exe(Some(custom.as_path()))?;
            }
            settings.antigravity_exe = cleaned;

            // Refresh only Spaces that currently have live shortcuts on disk so user-deleted
            // shortcuts are never resurrected by a drifted `has_desktop_shortcut` flag.
            let mut first_shortcut_err: Option<(String, String)> = None;
            if resolve_antigravity_exe(settings.antigravity_exe.as_deref()).is_ok() {
                let spaces_snapshot = settings.spaces.clone();
                for space in &spaces_snapshot {
                    if has_any_space_shortcut(&space.name) {
                        if let Err(err) = sync_shortcut_for_space(settings, space, true) {
                            if first_shortcut_err.is_none() {
                                first_shortcut_err = Some((space.name.clone(), err.detail));
                            }
                        }
                    }
                }
            }

            for space in &mut settings.spaces {
                space.has_desktop_shortcut = has_space_shortcut(&space.name);
            }
            save_settings(settings)?;

            if let Some((space_name, detail)) = first_shortcut_err {
                return Err(CommandError::partial_save(
                    CommandErrorCode::AntigravityPathSavedButShortcutFailed,
                    space_name,
                    detail,
                ));
            }

            Ok((build_dashboard_state(settings), false))
        })
    })
    .await
}

#[tauri::command]
async fn set_ui_language(language: String) -> Result<String, CommandError> {
    run_blocking(move || {
        with_locked_settings_mut::<String, CommandError, _>(|settings| {
            let normalized = normalize_ui_language(&language).to_string();
            settings.ui_language = normalized.clone();
            Ok((normalized, true))
        })
    })
    .await
}

#[tauri::command]
async fn set_global_proxy(enabled: bool, url: String) -> Result<DashboardState, CommandError> {
    run_blocking(move || {
        with_locked_settings_mut::<DashboardState, CommandError, _>(|settings| {
            let cfg = ProxyConfig {
                enabled,
                url: url.trim().to_string(),
            };
            validate_proxy_config(&cfg)?;
            settings.global_proxy = cfg;
            save_settings(settings)?;
            if settings.global_proxy.enabled {
                if let Some(local_proxy_url) = ensure_proxy_daemon(settings)? {
                    apply_proxy_env_to_current_process(&local_proxy_url);
                }
            } else {
                stop_proxy_daemon_if_running();
            }
            Ok((build_dashboard_state(settings), false))
        })
    })
    .await
}

#[tauri::command]
async fn check_proxy() -> Result<ProxyCheckReport, CommandError> {
    run_blocking(|| {
        let settings = load_settings()?;
        let local_proxy_url = ensure_proxy_daemon(&settings)?.ok_or_else(|| {
            CommandError::simple(
                CommandErrorCode::ProcessFailed,
                "Global proxy is disabled. Enable and save a proxy URL first.",
            )
        })?;
        Ok(check_proxy_nodes(&local_proxy_url))
    })
    .await
}

#[tauri::command]
async fn accept_terms() -> Result<DashboardState, CommandError> {
    run_blocking(|| {
        with_locked_settings_mut::<DashboardState, CommandError, _>(|settings| {
            accept_current_terms(settings)?;
            Ok((build_dashboard_state(settings), false))
        })
    })
    .await
}

#[tauri::command]
async fn open_creator_linkedin() -> Result<(), CommandError> {
    run_blocking(|| {
        open_creator_linkedin_url()?;
        Ok(())
    })
    .await
}

#[tauri::command]
async fn open_official_github() -> Result<(), CommandError> {
    run_blocking(|| {
        open_official_github_url()?;
        Ok(())
    })
    .await
}

#[tauri::command]
async fn open_managed_folder(space_id: Option<String>) -> Result<(), CommandError> {
    run_blocking(move || {
        let settings = load_settings()?;
        ensure_terms_accepted(&settings)?;
        let target_dir = match space_id {
            None => settings.spaces_root.clone(),
            Some(id) => {
                validate_space_id(&id)?;
                let space = settings
                    .spaces
                    .iter()
                    .find(|s| s.id == id)
                    .ok_or_else(|| CommandError::space_not_found(id.clone()))?;
                space_paths(&settings.spaces_root, &space.id).root
            }
        };
        std::fs::create_dir_all(&target_dir).map_err(cogravity_core::CoGravityError::Io)?;
        open_directory_in_explorer(&target_dir)?;
        Ok(())
    })
    .await
}

#[tauri::command]
fn exit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn parse_headless_launch_arg() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--launch" {
            if let Some(space_id) = args.next() {
                let trimmed = space_id.trim().to_string();
                if !trimmed.is_empty() {
                    return Some(trimmed);
                }
            }
        } else if let Some(rest) = arg.strip_prefix("--launch=") {
            let trimmed = rest.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

pub fn run() {
    // Dedicated detached loopback HTTP/SOCKS5 proxy forwarder daemon (no Tauri/WebView2).
    if std::env::args().skip(1).any(|a| a == PROXY_DAEMON_ARG) {
        let _ = run_proxy_daemon();
        return;
    }

    // Headless Desktop/Start Menu shortcut fast-path:
    // On success, launches the isolated Antigravity 2.0 Space detached and exits immediately (0 MB idle RAM).
    // On failure, records the structured error and falls through to open the GUI so the user sees it immediately.
    if let Some(space_id) = parse_headless_launch_arg() {
        let res = with_locked_settings_mut::<Option<u32>, CommandError, _>(|settings| {
            ensure_terms_accepted(settings)?;
            let space_label = settings
                .spaces
                .iter()
                .find(|s| s.id == space_id)
                .map(|s| shortcut_label_for_space(settings, s))
                .unwrap_or_else(|| space_id.clone());

            if let Some(local_proxy_url) = ensure_proxy_daemon(settings)? {
                let report = check_proxy_nodes(&local_proxy_url);
                if !confirm_proxy_check_for_launch(&space_label, &report) {
                    return Ok((None, false));
                }
            }
            let pid = launch_space_detached(settings, &space_id)?;
            Ok((Some(pid), false))
        });
        match res {
            Ok(_) => return,
            Err(err) => {
                record_headless_launch_error(&err.encode_for_headless_file());
            }
        }
    }

    let startup_proxy_url = load_settings()
        .ok()
        .and_then(|s| ensure_proxy_daemon(&s).ok().flatten());
    if let Some(ref proxy_url) = startup_proxy_url {
        apply_proxy_env_to_current_process(proxy_url);
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            // Create the main window from tauri.conf.json (where `"create": false` defers auto-creation)
            // so Portable Mode attaches `.data_directory(<portable_dir>\WebView2)` directly to Tauri's
            // WebView2 context, preventing `%LOCALAPPDATA%\dev.cogravity.app` creation and avoiding
            // process-wide `WEBVIEW2_USER_DATA_FOLDER` leakage into detached `Antigravity.exe` children.
            let window_config = app
                .config()
                .app
                .windows
                .iter()
                .find(|w| w.label == "main")
                .ok_or("Missing 'main' window configuration in tauri.conf.json")?;
            let mut builder =
                tauri::WebviewWindowBuilder::from_config(app.handle(), window_config)?;
            if let Some(p_dir) = portable_dir() {
                builder = builder.data_directory(p_dir.join("WebView2"));
            }
            if let Some(ref proxy_url) = startup_proxy_url {
                let args = format!("--proxy-server={proxy_url} --proxy-bypass-list={PROXY_BYPASS_LIST}");
                builder = builder.additional_browser_args(&args);
            }
            builder.build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_dashboard_state,
            create_space,
            update_space_config,
            launch_space,
            focus_space,
            stop_space,
            toggle_space_shortcut,
            repair_space,
            reset_space_account,
            delete_space,
            set_antigravity_path,
            set_ui_language,
            set_global_proxy,
            check_proxy,
            accept_terms,
            open_creator_linkedin,
            open_official_github,
            open_managed_folder,
            exit_app,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to start CoGravity");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_duplicate_owners_symmetrically_without_sentinel_name_collision() {
        let all_spaces = vec![
            (
                "space-1".to_string(),
                "Primary Antigravity 2.0".to_string(),
                Some("shared@example.com".to_string()),
            ),
            (
                "space-2".to_string(),
                "Client App".to_string(),
                Some("SHARED@example.com".to_string()),
            ),
            (
                "space-3".to_string(),
                "Personal".to_string(),
                Some("main@example.com".to_string()),
            ),
        ];

        // Space 1 (index 0) must symmetrically detect Space 2 even though Space 2 appears later.
        assert_eq!(
            resolve_duplicate_owner(
                "space-1",
                Some("shared@example.com"),
                Some("main@example.com"),
                &all_spaces
            ),
            Some(DuplicateAccountOwner::Space {
                id: "space-2".to_string(),
                name: "Client App".to_string(),
            })
        );

        // Space 2 colliding with a Space literally named "Primary Antigravity 2.0" must return
        // `DuplicateAccountOwner::Space` (NOT `DuplicateAccountOwner::Primary`).
        assert_eq!(
            resolve_duplicate_owner(
                "space-2",
                Some("SHARED@example.com"),
                Some("main@example.com"),
                &all_spaces
            ),
            Some(DuplicateAccountOwner::Space {
                id: "space-1".to_string(),
                name: "Primary Antigravity 2.0".to_string(),
            })
        );

        // Space 3 matching Primary email returns `DuplicateAccountOwner::Primary`.
        assert_eq!(
            resolve_duplicate_owner(
                "space-3",
                Some("main@example.com"),
                Some("main@example.com"),
                &all_spaces
            ),
            Some(DuplicateAccountOwner::Primary)
        );
    }
}
