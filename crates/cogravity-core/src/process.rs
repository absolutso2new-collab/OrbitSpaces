//! Detached Antigravity 2.0 process launching, single-pass live detection, and control.
//!
//! Launches `Antigravity.exe` with `--user-data-dir=<space>\user-data`, isolated
//! `USERPROFILE`/`HOME`, and `SSH_CONNECTION` while preserving host `APPDATA` and
//! `LOCALAPPDATA` so agent terminal tools (`npm`, `git`, `cargo`, browsers) keep working.
//! Matches running Spaces in a single process scan, focuses foreground windows via Win32,
//! and closes Spaces gracefully in stages.

use std::collections::{HashMap, HashSet};
use std::env;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use directories::{BaseDirs, UserDirs};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::config::{save_settings, validate_space_id, AppSettings, SpaceConfig};
use crate::discovery::{antigravity_fingerprint, resolve_antigravity_exe};
use crate::icon::generate_space_icon;
use crate::isolation::{prepare_space_for_launch, space_paths};
use crate::proxy::{
    apply_proxy_env_to_command, ensure_proxy_daemon, HARDENED_CHROMIUM_ARGS, PROXY_BYPASS_LIST,
};
use crate::theme::resolve_theme;
use crate::{normalize_path_key, CoGravityError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveSpaceMetrics {
    pub root_pid: u32,
    pub ram_mb: u64,
    pub process_count: usize,
}

#[derive(Debug, Clone, Default)]
pub struct ProcessScanSnapshot {
    pub spaces: HashMap<String, LiveSpaceMetrics>,
    pub main_running: bool,
}

static PROCESS_SCANNER: OnceLock<Mutex<System>> = OnceLock::new();

fn with_process_scanner<R>(refresh_kind: ProcessRefreshKind, f: impl FnOnce(&System) -> R) -> R {
    let lock = PROCESS_SCANNER.get_or_init(|| Mutex::new(System::new()));
    let mut sys = lock.lock().unwrap_or_else(|e| e.into_inner());
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh_kind);
    f(&sys)
}

fn split_windows_drive(path: &Path) -> Option<(String, String)> {
    let normalized = crate::strip_verbatim_and_normalize_slashes(path);
    let bytes = normalized.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        Some((normalized[..2].to_string(), normalized[2..].to_string()))
    } else {
        None
    }
}

fn extract_user_data_dir_key(cmd: &[std::ffi::OsString]) -> Option<String> {
    let mut iter = cmd.iter();
    while let Some(arg) = iter.next() {
        let s = arg.to_string_lossy();
        if let Some(rest) = s.strip_prefix("--user-data-dir=") {
            let trimmed = rest.trim().trim_matches('"');
            if !trimmed.is_empty() {
                return Some(normalize_path_key(Path::new(trimmed)));
            }
        } else if s == "--user-data-dir" {
            if let Some(next) = iter.next() {
                let next_s = next.to_string_lossy();
                let trimmed = next_s.trim().trim_matches('"');
                if !trimmed.is_empty() {
                    return Some(normalize_path_key(Path::new(trimmed)));
                }
            }
        }
    }
    None
}

fn arg_references_dir_key(arg: &str, dir_key: &str) -> bool {
    if dir_key.is_empty() {
        return false;
    }
    let normalized = arg.replace('/', "\\");
    let haystack = if cfg!(windows) {
        normalized.to_ascii_lowercase()
    } else {
        normalized
    };
    let bytes = haystack.as_bytes();
    let mut offset = 0usize;
    while let Some(pos) = haystack[offset..].find(dir_key) {
        let start = offset + pos;
        let end = start + dir_key.len();
        let left_boundary_idx = if start >= 8 && &bytes[start - 8..start] == b"file:\\\\\\" {
            start - 8
        } else if start >= 7 && &bytes[start - 7..start] == b"file:\\\\" {
            start - 7
        } else {
            start
        };
        let left_ok = left_boundary_idx == 0
            || matches!(bytes[left_boundary_idx - 1], b'=' | b'"' | b'\'' | b' ');
        let right_ok = end == bytes.len() || matches!(bytes[end], b'\\' | b'"' | b'\'' | b' ');
        if left_ok && right_ok {
            return true;
        }
        offset = start + haystack[start..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

fn cmd_has_chromium_subprocess_type(cmd: &[std::ffi::OsString]) -> bool {
    cmd.iter().any(|arg| {
        let s = arg.to_string_lossy();
        s == "--type" || s.starts_with("--type=")
    })
}

fn select_primary_root_pid(
    matched_pids: &HashSet<u32>,
    parent_by_pid: &HashMap<u32, u32>,
    subprocess_pids: &HashSet<u32>,
) -> Option<u32> {
    let top_roots: Vec<u32> = matched_pids
        .iter()
        .copied()
        .filter(|pid| {
            parent_by_pid
                .get(pid)
                .is_none_or(|parent| !matched_pids.contains(parent))
        })
        .collect();

    top_roots
        .iter()
        .copied()
        .filter(|pid| !subprocess_pids.contains(pid))
        .min()
        .or_else(|| top_roots.into_iter().min())
        .or_else(|| {
            matched_pids
                .iter()
                .copied()
                .filter(|pid| !subprocess_pids.contains(pid))
                .min()
        })
        .or_else(|| matched_pids.iter().copied().min())
}

fn cmd_references_space_sandbox(
    cmd: &[std::ffi::OsString],
    user_data_key: &str,
    home_key: &str,
) -> bool {
    cmd.iter().any(|arg| {
        let s = arg.to_string_lossy();
        arg_references_dir_key(&s, user_data_key) || arg_references_dir_key(&s, home_key)
    })
}

fn collect_descendants(
    root_pid: u32,
    children_by_parent: &HashMap<u32, Vec<u32>>,
) -> HashSet<u32> {
    let mut visited = HashSet::new();
    let mut stack = vec![root_pid];
    while let Some(pid) = stack.pop() {
        if visited.insert(pid) {
            if let Some(kids) = children_by_parent.get(&pid) {
                stack.extend(kids.iter().copied());
            }
        }
    }
    visited
}

/// Single-pass discovery of both configured CoGravity Spaces (`--user-data-dir=` matching)
/// and the user's primary host Google Antigravity 2.0 installation (no custom `--user-data-dir`,
/// or `--user-data-dir` matching `%APPDATA%\Antigravity`).
pub fn scan_antigravity_processes(
    spaces_root: &Path,
    spaces: &[SpaceConfig],
    antigravity_exe: Option<&Path>,
) -> ProcessScanSnapshot {
    let mut key_to_space_id: HashMap<String, String> = HashMap::with_capacity(spaces.len());
    for space in spaces {
        let paths = space_paths(spaces_root, &space.id);
        key_to_space_id.insert(normalize_path_key(&paths.user_data), space.id.clone());
    }

    let default_user_data_key =
        BaseDirs::new().map(|b| normalize_path_key(&b.config_dir().join("Antigravity")));
    let target_exe_key = antigravity_exe.map(normalize_path_key);

    let refresh_kind = ProcessRefreshKind::nothing()
        .with_memory()
        .with_cmd(UpdateKind::OnlyIfNotSet)
        .with_exe(UpdateKind::OnlyIfNotSet);

    let mut children_by_parent: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut parent_by_pid: HashMap<u32, u32> = HashMap::new();
    let mut mem_by_pid: HashMap<u32, u64> = HashMap::new();
    let mut matched_by_space: HashMap<String, HashSet<u32>> = HashMap::new();
    let mut subprocess_pids: HashSet<u32> = HashSet::new();
    let mut antigravity_candidates: Vec<(u32, Option<String>)> = Vec::new();

    with_process_scanner(refresh_kind, |sys| {
        for (pid, proc_) in sys.processes() {
            let pid_u32 = pid.as_u32();
            mem_by_pid.insert(pid_u32, proc_.memory());
            if let Some(parent) = proc_.parent() {
                let parent_u32 = parent.as_u32();
                parent_by_pid.insert(pid_u32, parent_u32);
                children_by_parent
                    .entry(parent_u32)
                    .or_default()
                    .push(pid_u32);
            }

            let cmd = proc_.cmd();
            let data_key = extract_user_data_dir_key(cmd);
            if let Some(ref key) = data_key {
                if let Some(space_id) = key_to_space_id.get(key) {
                    if is_pid_active(pid_u32) {
                        if cmd_has_chromium_subprocess_type(cmd) {
                            subprocess_pids.insert(pid_u32);
                        }
                        matched_by_space
                            .entry(space_id.clone())
                            .or_default()
                            .insert(pid_u32);
                    }
                }
            }

            let matches_exe = target_exe_key.as_ref().is_some_and(|expected| {
                proc_
                    .exe()
                    .is_some_and(|actual| normalize_path_key(actual) == *expected)
            }) || proc_
                .name()
                .to_string_lossy()
                .eq_ignore_ascii_case("Antigravity.exe");
            if matches_exe && is_pid_active(pid_u32) {
                antigravity_candidates.push((pid_u32, data_key));
            }
        }
    });

    let mut result = HashMap::new();
    let mut all_space_tree_pids: HashSet<u32> = HashSet::new();
    for (space_id, matched_pids) in matched_by_space {
        let Some(root_pid) =
            select_primary_root_pid(&matched_pids, &parent_by_pid, &subprocess_pids)
        else {
            continue;
        };

        let mut tree_pids = HashSet::new();
        for &pid in &matched_pids {
            tree_pids.extend(collect_descendants(pid, &children_by_parent));
        }
        tree_pids.retain(|&p| matched_pids.contains(&p) || is_pid_active(p));
        all_space_tree_pids.extend(tree_pids.iter().copied());

        let total_bytes: u64 = tree_pids
            .iter()
            .filter_map(|p| mem_by_pid.get(p).copied())
            .sum();

        result.insert(
            space_id,
            LiveSpaceMetrics {
                root_pid,
                ram_mb: total_bytes / (1024 * 1024),
                process_count: tree_pids.len(),
            },
        );
    }

    let main_running = antigravity_candidates.into_iter().any(|(pid, data_key)| {
        !all_space_tree_pids.contains(&pid)
            && (data_key.is_none() || data_key == default_user_data_key)
    });

    ProcessScanSnapshot {
        spaces: result,
        main_running,
    }
}

/// Discovers live Antigravity 2.0 instances for all configured Spaces by inspecting process
/// `--user-data-dir=` arguments directly. Works identically whether launched from CoGravity
/// or from a standalone Desktop / Start Menu shortcut, with zero recycled-PID risk.
pub fn scan_running_spaces(
    spaces_root: &Path,
    spaces: &[SpaceConfig],
) -> HashMap<String, LiveSpaceMetrics> {
    if spaces.is_empty() {
        return HashMap::new();
    }
    scan_antigravity_processes(spaces_root, spaces, None).spaces
}

/// Launches Antigravity 2.0 in an isolated Space completely detached from CoGravity.
/// If the Space is already running, focuses its existing window instead of creating a duplicate.
pub fn launch_space_detached(
    settings: &mut AppSettings,
    space_id: &str,
) -> Result<u32, CoGravityError> {
    let live = scan_running_spaces(&settings.spaces_root, &settings.spaces);
    if let Some(metrics) = live.get(space_id) {
        let _ = focus_space_window(&settings.spaces_root, space_id)
            || focus_process_window(metrics.root_pid);
        return Ok(metrics.root_pid);
    }

    let space_idx = settings
        .spaces
        .iter()
        .position(|s| s.id == space_id)
        .ok_or_else(|| CoGravityError::SpaceNotFound(space_id.to_string()))?;

    let antigravity_exe = resolve_antigravity_exe(settings.antigravity_exe.as_deref())?;
    let current_fp = antigravity_fingerprint(&antigravity_exe);

    let (paths, fp_updated) = prepare_space_for_launch(
        &settings.spaces_root,
        &settings.spaces[space_idx],
        current_fp.as_deref(),
        false,
    )?;

    let live_full_shortcut = crate::shortcut::has_space_shortcut(&settings.spaces[space_idx].name);
    let any_shortcut = crate::shortcut::has_any_space_shortcut(&settings.spaces[space_idx].name);

    if fp_updated {
        settings.spaces[space_idx].last_healed_fingerprint = current_fp;
        settings.spaces[space_idx].has_desktop_shortcut = live_full_shortcut;
        save_settings(settings)?;
    }

    if settings.spaces[space_idx].has_desktop_shortcut || any_shortcut {
        let theme = resolve_theme(&settings.spaces[space_idx].theme_id);
        let expected_icon = paths.root.join(format!("space-{}.ico", theme.id));
        if fp_updated || !expected_icon.is_file() {
            generate_space_icon(&paths.root, &theme.id, &theme.badge_color, &antigravity_exe)?;
        }
    }

    let local_proxy_url = ensure_proxy_daemon(settings)?;

    let mut cmd = Command::new(&antigravity_exe);
    cmd.arg(format!("--user-data-dir={}", paths.user_data.display()))
        .env("USERPROFILE", &paths.home)
        .env("HOME", &paths.home);

    if let Some(ref proxy_url) = local_proxy_url {
        cmd.arg(format!("--proxy-server={proxy_url}"))
            .arg(format!("--proxy-bypass-list={PROXY_BYPASS_LIST}"));
        for flag in HARDENED_CHROMIUM_ARGS {
            cmd.arg(flag);
        }
        cmd.arg(format!("--cloud_code_endpoint={proxy_url}"))
            .env("CLOUD_CODE_URL", proxy_url);
        apply_proxy_env_to_command(&mut cmd, proxy_url);
    }

    if let Some((drive, home_path)) = split_windows_drive(&paths.home) {
        cmd.env("HOMEDRIVE", drive).env("HOMEPATH", home_path);
    } else {
        // UNC portable share: unset HOMEDRIVE and set HOMEPATH to the full UNC path so
        // `%HOMEDRIVE%%HOMEPATH%` expands cleanly to `\\server\share\...` instead of `C:\\server\...`.
        cmd.env_remove("HOMEDRIVE")
            .env("HOMEPATH", crate::strip_verbatim_and_normalize_slashes(&paths.home));
    }

    cmd
        // Forces Antigravity's auth helper to store tokens inside this Space's isolated .gemini dir
        // instead of colliding in Windows Credential Manager across parallel Google accounts.
        .env("SSH_CONNECTION", "127.0.0.1 50000 127.0.0.1 22")
        .env("SSH_CLIENT", "127.0.0.1 50000 22")
        .env("COGRAVITY_SPACE", space_id)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    // Preserve real host dev toolchains (Git, Cargo, Rustup) while keeping real APPDATA & LOCALAPPDATA intact.
    if let Some(real_home) = UserDirs::new().map(|u| u.home_dir().to_path_buf()) {
        let git_cfg = real_home.join(".gitconfig");
        if git_cfg.is_file() && env::var_os("GIT_CONFIG_GLOBAL").is_none() {
            cmd.env("GIT_CONFIG_GLOBAL", git_cfg);
        }
        let cargo_home = real_home.join(".cargo");
        if cargo_home.is_dir() && env::var_os("CARGO_HOME").is_none() {
            cmd.env("CARGO_HOME", cargo_home);
        }
        let rustup_home = real_home.join(".rustup");
        if rustup_home.is_dir() && env::var_os("RUSTUP_HOME").is_none() {
            cmd.env("RUSTUP_HOME", rustup_home);
        }
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NEW_PROCESS_GROUP (0x200) | DETACHED_PROCESS (0x8):
        // Closing CoGravity never terminates running Antigravity 2.0 windows.
        const DETACHED_FLAGS: u32 = 0x0000_0200 | 0x0000_0008;
        cmd.creation_flags(DETACHED_FLAGS);
    }

    let child = cmd.spawn().map_err(|e| {
        CoGravityError::Process(format!(
            "Failed to launch Antigravity 2.0 ({}): {e}",
            antigravity_exe.display()
        ))
    })?;

    Ok(child.id())
}

#[cfg(windows)]
unsafe fn process_creation_time_from_handle(
    handle: windows::Win32::Foundation::HANDLE,
) -> Option<u64> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::GetProcessTimes;

    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    GetProcessTimes(handle, &mut creation, &mut exit, &mut kernel, &mut user).ok()?;
    Some(((creation.dwHighDateTime as u64) << 32) | u64::from(creation.dwLowDateTime))
}

/// Returns `Some(creation_filetime)` when `pid` is genuinely still executing (excluding Windows
/// kernel rundown zombies whose handle objects have already signaled exit). Returns `Some(0)`
/// only if the process is alive with elevated privileges that deny `PROCESS_QUERY_LIMITED_INFORMATION`.
#[cfg(windows)]
fn active_process_creation_time(pid: u32) -> Option<u64> {
    use windows::Win32::Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER, STILL_ACTIVE, WAIT_OBJECT_0,
    };
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SYNCHRONIZE,
    };

    if pid == 0 {
        return None;
    }

    unsafe {
        match OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            false,
            pid,
        ) {
            Ok(handle) => {
                let signaled = WaitForSingleObject(handle, 0) == WAIT_OBJECT_0;
                let active = if signaled {
                    false
                } else {
                    let mut exit_code: u32 = 0;
                    if GetExitCodeProcess(handle, &mut exit_code).is_ok() {
                        exit_code == STILL_ACTIVE.0 as u32
                    } else {
                        true
                    }
                };
                let creation = if active {
                    Some(process_creation_time_from_handle(handle).unwrap_or(0))
                } else {
                    None
                };
                let _ = CloseHandle(handle);
                creation
            }
            Err(err) => {
                let code = err.code();
                if code == ERROR_INVALID_PARAMETER.to_hresult() {
                    None
                } else if code == ERROR_ACCESS_DENIED.to_hresult() {
                    if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                        let mut exit_code: u32 = 0;
                        let active = if GetExitCodeProcess(handle, &mut exit_code).is_ok() {
                            exit_code == STILL_ACTIVE.0 as u32
                        } else {
                            true
                        };
                        let creation = if active {
                            Some(process_creation_time_from_handle(handle).unwrap_or(0))
                        } else {
                            None
                        };
                        let _ = CloseHandle(handle);
                        creation
                    } else {
                        Some(0)
                    }
                } else {
                    None
                }
            }
        }
    }
}

/// Checks whether `pid` is genuinely still executing (excluding Windows kernel rundown zombies
/// whose handle objects have already signaled exit).
#[cfg(windows)]
fn is_pid_active(pid: u32) -> bool {
    active_process_creation_time(pid).is_some()
}

#[cfg(windows)]
fn is_same_active_process(pid: u32, expected_creation: u64) -> bool {
    match active_process_creation_time(pid) {
        Some(actual) if expected_creation != 0 && actual != 0 => actual == expected_creation,
        Some(_) => true,
        None => false,
    }
}

#[cfg(not(windows))]
fn is_pid_active(pid: u32) -> bool {
    use sysinfo::Pid;
    let mut sys = System::new();
    let target = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[target]),
        true,
        ProcessRefreshKind::nothing(),
    );
    sys.process(target).is_some()
}

#[cfg(windows)]
fn post_wm_close_to_pids(pids: &HashMap<u32, u64>) -> usize {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW,
        WM_CLOSE,
    };

    if pids.is_empty() {
        return 0;
    }

    struct CloseState<'a> {
        pids: &'a HashMap<u32, u64>,
        posted: usize,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut CloseState<'_>);
        let mut win_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
        if !state.pids.contains_key(&win_pid) {
            return BOOL(1);
        }
        if IsWindowVisible(hwnd).as_bool()
            && GetWindowTextLengthW(hwnd) > 0
            && PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok()
        {
            state.posted += 1;
        }
        BOOL(1)
    }

    let mut state = CloseState { pids, posted: 0 };
    unsafe {
        let _ = EnumWindows(
            Some(enum_cb),
            LPARAM((&mut state as *mut CloseState<'_>) as isize),
        );
    }
    state.posted
}

/// Terminates active processes in `targets` (`pid -> expected_creation_filetime`) via Win32
/// `OpenProcess` + `TerminateProcess` and waits on their kernel handles up to `timeout`.
/// Verifies process creation `FILETIME` on every handle before calling `TerminateProcess` so
/// Windows PID recycling can never cause collateral termination, and returns `true` if any
/// matching target failed with `ERROR_ACCESS_DENIED`.
#[cfg(windows)]
fn terminate_pids_and_wait(targets: &HashMap<u32, u64>, timeout: Duration) -> bool {
    use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, HANDLE, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{
        OpenProcess, TerminateProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
        PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    };

    let self_pid = std::process::id();
    let mut handles: Vec<HANDLE> = Vec::with_capacity(targets.len());
    let mut saw_access_denied = false;

    for (&pid, &expected_creation) in targets {
        if pid == 0 || pid == self_pid {
            continue;
        }
        unsafe {
            match OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE,
                false,
                pid,
            ) {
                Ok(handle) => {
                    if WaitForSingleObject(handle, 0) == WAIT_OBJECT_0 {
                        let _ = CloseHandle(handle);
                        continue;
                    }
                    if expected_creation != 0 {
                        match process_creation_time_from_handle(handle) {
                            Some(actual) if actual == expected_creation => {}
                            _ => {
                                let _ = CloseHandle(handle);
                                continue;
                            }
                        }
                    }
                    if let Err(err) = TerminateProcess(handle, 1) {
                        if err.code() == ERROR_ACCESS_DENIED.to_hresult()
                            && WaitForSingleObject(handle, 0) != WAIT_OBJECT_0
                        {
                            saw_access_denied = true;
                        }
                    }
                    handles.push(handle);
                }
                Err(err) => {
                    if err.code() == ERROR_ACCESS_DENIED.to_hresult()
                        && is_same_active_process(pid, expected_creation)
                    {
                        saw_access_denied = true;
                    }
                }
            }
        }
    }

    let deadline = Instant::now() + timeout;
    for handle in handles {
        let rem_ms = deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(u32::MAX as u128) as u32;
        unsafe {
            let _ = WaitForSingleObject(handle, rem_ms);
            let _ = CloseHandle(handle);
        }
    }
    saw_access_denied
}

/// Returns `(primary_user_data_pids, full_tree_and_helper_pids)` for a Space in one process scan,
/// mapping each active PID to its Win32 creation `FILETIME` for recycle-safe identity verification.
#[cfg(windows)]
fn collect_space_pids(spaces_root: &Path, space_id: &str) -> (HashMap<u32, u64>, HashMap<u32, u64>) {
    let paths = space_paths(spaces_root, space_id);
    let user_data_key = normalize_path_key(&paths.user_data);
    let home_key = normalize_path_key(&paths.home);
    let self_pid = std::process::id();

    let refresh_kind = ProcessRefreshKind::nothing().with_cmd(UpdateKind::OnlyIfNotSet);

    let mut children_by_parent: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut primary_pids: HashMap<u32, u64> = HashMap::new();
    let mut helper_pids: HashMap<u32, u64> = HashMap::new();

    with_process_scanner(refresh_kind, |sys| {
        for (pid, proc_) in sys.processes() {
            let pid_u32 = pid.as_u32();
            if let Some(parent) = proc_.parent() {
                children_by_parent
                    .entry(parent.as_u32())
                    .or_default()
                    .push(pid_u32);
            }
            if pid_u32 == self_pid {
                continue;
            }
            let cmd = proc_.cmd();
            if extract_user_data_dir_key(cmd).as_deref() == Some(user_data_key.as_str()) {
                if let Some(creation) = active_process_creation_time(pid_u32) {
                    primary_pids.insert(pid_u32, creation);
                }
            } else if cmd_references_space_sandbox(cmd, &user_data_key, &home_key) {
                if let Some(creation) = active_process_creation_time(pid_u32) {
                    helper_pids.insert(pid_u32, creation);
                }
            }
        }
    });

    let mut full_tree: HashMap<u32, u64> = HashMap::new();
    for &pid in primary_pids.keys() {
        for desc in collect_descendants(pid, &children_by_parent) {
            if desc != self_pid && !full_tree.contains_key(&desc) {
                if let Some(creation) = active_process_creation_time(desc) {
                    full_tree.insert(desc, creation);
                }
            }
        }
    }
    for &pid in helper_pids.keys() {
        for desc in collect_descendants(pid, &children_by_parent) {
            if desc != self_pid && !full_tree.contains_key(&desc) {
                if let Some(creation) = active_process_creation_time(desc) {
                    full_tree.insert(desc, creation);
                }
            }
        }
    }

    (primary_pids, full_tree)
}

/// Terminates any lingering orphan helper processes referencing a stopped Space's sandbox
/// (`crashpad_handler --database=<space>\user-data\Crashpad`, detached sidecars) so subsequent
/// deletion, account reset, or cache repair never hits transient file locks.
/// Does nothing if `space_id` is invalid or the Space still has an active `--user-data-dir=` process.
pub fn terminate_orphan_space_helpers(spaces_root: &Path, space_id: &str) {
    if validate_space_id(space_id).is_err() {
        return;
    }
    #[cfg(windows)]
    {
        let (primary, full_tree) = collect_space_pids(spaces_root, space_id);
        if primary.is_empty() && !full_tree.is_empty() {
            let _ = terminate_pids_and_wait(&full_tree, Duration::from_millis(800));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (spaces_root, space_id);
    }
}

/// Cleanly closes all Antigravity 2.0 windows and helper processes belonging to `space_id`:
/// 1. Posts Win32 `WM_CLOSE` to visible top-level windows in the Space's process tree and waits
///    up to `3.5s` for Electron & `language_server.exe` to flush state cleanly.
/// 2. Terminates any surviving Space/descendant/helper PIDs directly via Win32 `TerminateProcess`
///    (verifying Win32 creation `FILETIME` before terminating to eliminate PID-reuse risk) and
///    waits up to `2.0s` for kernel exit signaling.
/// 3. Reports an error only if an active Space process genuinely survives termination.
pub fn stop_space_by_id(spaces_root: &Path, space_id: &str) -> Result<(), CoGravityError> {
    validate_space_id(space_id)?;

    #[cfg(windows)]
    {
        let (initial_primary, initial_tree) = collect_space_pids(spaces_root, space_id);
        if initial_tree.is_empty() {
            return Ok(());
        }

        let posted = post_wm_close_to_pids(&initial_tree);
        if posted > 0 {
            let wait_targets = if initial_primary.is_empty() {
                &initial_tree
            } else {
                &initial_primary
            };
            let deadline = Instant::now() + Duration::from_millis(3500);
            while Instant::now() < deadline {
                if wait_targets
                    .iter()
                    .all(|(&pid, &creation)| !is_same_active_process(pid, creation))
                {
                    // Brief pause so cleanly exiting children finish tearing down before sweep.
                    thread::sleep(Duration::from_millis(150));
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        }

        let (_, mut survivors) = collect_space_pids(spaces_root, space_id);
        for (&pid, &creation) in &initial_tree {
            if !survivors.contains_key(&pid) && is_same_active_process(pid, creation) {
                survivors.insert(pid, creation);
            }
        }
        let saw_access_denied = if !survivors.is_empty() {
            terminate_pids_and_wait(&survivors, Duration::from_millis(2000))
        } else {
            false
        };

        let (still_running, _) = collect_space_pids(spaces_root, space_id);
        if !still_running.is_empty() {
            let mut pids: Vec<u32> = still_running.into_keys().collect();
            pids.sort_unstable();
            let survivor_pid = pids[0];
            return Err(if saw_access_denied {
                CoGravityError::StopAccessDenied { pid: survivor_pid }
            } else {
                CoGravityError::StopTimedOut { pid: survivor_pid }
            });
        }

        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = spaces_root;
        Err(CoGravityError::Process(
            "Stopping spaces is only supported on Windows.".to_string(),
        ))
    }
}

#[cfg(windows)]
fn focus_window_for_pids(pids: &HashSet<u32>) -> bool {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    if pids.is_empty() {
        return false;
    }

    struct FocusSearch<'a> {
        pids: &'a HashSet<u32>,
        focused: bool,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut FocusSearch<'_>);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut win_pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
        if !state.pids.contains(&win_pid) {
            return BOOL(1);
        }
        if GetWindowTextLengthW(hwnd) <= 0 {
            return BOOL(1);
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        state.focused = true;
        BOOL(0)
    }

    let mut search = FocusSearch {
        pids,
        focused: false,
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_cb),
            LPARAM((&mut search as *mut FocusSearch<'_>) as isize),
        );
    }
    search.focused
}

#[cfg(windows)]
pub fn focus_process_window(root_pid: u32) -> bool {
    let mut children_by_parent: HashMap<u32, Vec<u32>> = HashMap::new();
    with_process_scanner(ProcessRefreshKind::nothing(), |sys| {
        for (pid, proc_) in sys.processes() {
            if let Some(parent) = proc_.parent() {
                children_by_parent
                    .entry(parent.as_u32())
                    .or_default()
                    .push(pid.as_u32());
            }
        }
    });
    let pids = collect_descendants(root_pid, &children_by_parent);
    focus_window_for_pids(&pids)
}

/// Brings the visible Antigravity 2.0 window of `space_id` to the foreground by checking
/// all active PIDs belonging to the Space (immune to multi-root or PID-wraparound selection).
#[cfg(windows)]
pub fn focus_space_window(spaces_root: &Path, space_id: &str) -> bool {
    if validate_space_id(space_id).is_err() {
        return false;
    }
    let (_, full_tree) = collect_space_pids(spaces_root, space_id);
    let pids: HashSet<u32> = full_tree.into_keys().collect();
    focus_window_for_pids(&pids)
}

#[cfg(not(windows))]
pub fn focus_process_window(_root_pid: u32) -> bool {
    false
}

#[cfg(not(windows))]
pub fn focus_space_window(_spaces_root: &Path, _space_id: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn extracts_normalized_user_data_dir_from_cmd_variants() {
        let cmd_eq = vec![
            OsString::from(r"C:\Users\demo\AppData\Local\Programs\antigravity\Antigravity.exe"),
            OsString::from(r"--user-data-dir=C:\Users\demo\.cogravity\spaces\acct-2\user-data"),
        ];
        let cmd_split = vec![
            OsString::from("Antigravity.exe"),
            OsString::from("--user-data-dir"),
            OsString::from("c:/users/demo/.cogravity/spaces/acct-2/user-data/"),
        ];
        assert_eq!(
            extract_user_data_dir_key(&cmd_eq),
            extract_user_data_dir_key(&cmd_split)
        );
    }

    #[test]
    fn matches_sandbox_helper_cmd_args_with_strict_path_boundaries() {
        let user_data_key =
            normalize_path_key(Path::new(r"C:\Users\demo\.cogravity\spaces\demo-space\user-data"));
        let home_key =
            normalize_path_key(Path::new(r"C:\Users\demo\.cogravity\spaces\demo-space\home"));

        let crashpad_cmd = vec![
            OsString::from("crashpad_handler.exe"),
            OsString::from(r"--database=C:\Users\demo\.cogravity\spaces\demo-space\user-data\Crashpad"),
        ];
        assert!(cmd_references_space_sandbox(
            &crashpad_cmd,
            &user_data_key,
            &home_key
        ));

        let sibling_cmd = vec![
            OsString::from("crashpad_handler.exe"),
            OsString::from(
                r"--database=C:\Users\demo\.cogravity\spaces\demo-space-2\user-data\Crashpad",
            ),
        ];
        assert!(!cmd_references_space_sandbox(
            &sibling_cmd,
            &user_data_key,
            &home_key
        ));

        // Verify Antigravity 2.0 v2.39.0 `--import=file:///...` Node/MCP sidecar arguments match strictly.
        let sidecar_cmd = vec![
            OsString::from(r"C:\Users\demo\AppData\Local\Programs\antigravity\Antigravity.exe"),
            OsString::from(
                "--import=file:///C:/Users/demo/.cogravity/spaces/demo-space/home/.gemini/antigravity/lib/node_modules/sidecar_sdk/register_loader.js",
            ),
            OsString::from("dist/server.cjs"),
        ];
        assert!(cmd_references_space_sandbox(
            &sidecar_cmd,
            &user_data_key,
            &home_key
        ));

        let sibling_sidecar_cmd = vec![
            OsString::from("Antigravity.exe"),
            OsString::from(
                "--import=file:///C:/Users/demo/.cogravity/spaces/demo-space-2/home/.gemini/antigravity/lib/node_modules/sidecar_sdk/register_loader.js",
            ),
        ];
        assert!(!cmd_references_space_sandbox(
            &sibling_sidecar_cmd,
            &user_data_key,
            &home_key
        ));
        assert!(!arg_references_dir_key(
            "notfile:///C:/Users/demo/.cogravity/spaces/demo-space/home/test.js",
            &home_key
        ));

        // Verify multi-byte UTF-8 dir_key never panics on non-boundary false prefix matches.
        let utf8_key = normalize_path_key(Path::new("空間\\demo-space\\home"));
        assert!(!arg_references_dir_key("前綴空間\\demo-space\\home-other", &utf8_key));
        assert!(arg_references_dir_key("--home=空間\\demo-space\\home\\sub", &utf8_key));

        // Verify stop_space_by_id rejects traversal/invalid space IDs at entry.
        assert!(matches!(
            stop_space_by_id(Path::new(r"C:\Users\demo\.cogravity\spaces"), "../outside"),
            Err(CoGravityError::InvalidSpaceId(_))
        ));
    }

    #[test]
    fn splits_drive_paths_and_returns_none_for_unc_shares() {
        assert_eq!(
            split_windows_drive(Path::new(r"D:\Portable\Spaces\acct-2\home")),
            Some(("D:".to_string(), r"\Portable\Spaces\acct-2\home".to_string()))
        );
        assert_eq!(
            split_windows_drive(Path::new(r"\\nas\share\CoGravity\Spaces\acct-2\home")),
            None
        );
    }

    #[test]
    fn prefers_main_browser_pid_over_lower_pid_chromium_subprocess() {
        let matched: HashSet<u32> = [4120, 48900, 51000].into_iter().collect();
        let mut parent_by_pid = HashMap::new();
        parent_by_pid.insert(4120, 999); // detached crashpad-handler wrapped to a lower PID
        parent_by_pid.insert(48900, 1200); // main Electron browser root
        parent_by_pid.insert(51000, 48900); // renderer child of main browser

        let subprocess_pids: HashSet<u32> = [4120, 51000].into_iter().collect();
        assert_eq!(
            select_primary_root_pid(&matched, &parent_by_pid, &subprocess_pids),
            Some(48900)
        );
    }

    #[cfg(windows)]
    #[test]
    fn stop_space_by_id_terminates_parent_and_child_tree_without_race_errors() {
        use std::io::Read;

        let spaces_root =
            env::temp_dir().join(format!("cogravity_stop_space_{}", std::process::id()));
        let space_id = "test-stop-space";
        let paths = space_paths(&spaces_root, space_id);
        let user_data_arg = format!(
            "--user-data-dir={}",
            crate::strip_verbatim_and_normalize_slashes(&paths.user_data)
        );

        let sys_root = env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        let powershell = Path::new(&sys_root)
            .join("System32")
            .join("WindowsPowerShell")
            .join("v1.0")
            .join("powershell.exe");

        let mut parent = crate::hidden_command(&powershell)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "$c = Start-Process -FilePath 'cmd.exe' -ArgumentList '/C','ping -n 60 127.0.0.1 >nul' -WindowStyle Hidden -PassThru; Write-Output $c.Id; Start-Sleep -Seconds 60; #",
                &user_data_arg,
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn parent powershell");

        let parent_pid = parent.id();
        let mut stdout = parent.stdout.take().expect("capture stdout");
        let mut buf = [0u8; 64];
        let mut line = String::new();
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if let Ok(n) = stdout.read(&mut buf) {
                if n == 0 {
                    break;
                }
                line.push_str(&String::from_utf8_lossy(&buf[..n]));
                if line.contains('\n') {
                    break;
                }
            }
        }
        let child_pid: u32 = line
            .trim()
            .parse()
            .unwrap_or_else(|e| panic!("failed to read child pid from '{line}': {e}"));

        assert!(is_pid_active(parent_pid), "parent must be active before stop");
        assert!(is_pid_active(child_pid), "child must be active before stop");

        stop_space_by_id(&spaces_root, space_id).expect("stop_space_by_id must stop parent+child tree");
        let _ = parent.wait();

        assert!(
            !is_pid_active(parent_pid),
            "parent PID {parent_pid} must be inactive after stop"
        );
        assert!(
            !is_pid_active(child_pid),
            "child PID {child_pid} must be inactive after stop"
        );
    }
}
