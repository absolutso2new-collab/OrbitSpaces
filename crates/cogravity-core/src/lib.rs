//! Core Windows isolation and orchestration engine for **CoGravity**.
//!
//! Enables Vibe Coders to run multiple independent **Google Antigravity 2.0**
//! (`Antigravity.exe`) accounts side-by-side on separate projects without touching
//! their Primary Antigravity 2.0 installation or running a background tray daemon.
//!
//! Shared low-level helpers here provide canonical Windows path normalization
//! (`normalize_path_key`), crash-safe atomic file replacement (`atomic_write_bytes`
//! and `atomic_write_str`), and console-free Windows child process execution
//! (`hidden_command`).

pub mod account;
pub mod config;
pub mod discovery;
pub mod icon;
pub mod isolation;
pub mod mitm;
pub mod process;
pub mod proxy;
pub mod shortcut;
pub mod theme;

use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use thiserror::Error;

pub use account::{detect_main_account, detect_space_account, DetectedAccount};
pub use config::{
    accept_current_terms, app_data_dir, create_space, generate_unique_space_id,
    has_accepted_current_terms, load_settings, normalize_ui_language, portable_dir,
    record_headless_launch_error, remove_space, save_settings, settings_path,
    take_headless_launch_error, update_space, validate_space_id, validate_space_update,
    with_locked_settings_mut, AppSettings, SpaceConfig, CURRENT_TERMS_VERSION,
};
pub use discovery::{antigravity_fingerprint, resolve_antigravity_exe};
pub use icon::generate_space_icon;
pub use isolation::{
    prepare_space_for_launch, remove_space_sandbox, repair_stopped_space, reset_space_account,
    space_paths, sync_stopped_space_shared_skills, SpacePaths,
};
pub use process::{
    focus_process_window, focus_space_window, launch_space_detached, scan_antigravity_processes,
    scan_running_spaces, stop_space_by_id, terminate_orphan_space_helpers, LiveSpaceMetrics,
    ProcessScanSnapshot,
};
pub use proxy::{
    apply_proxy_env_to_command, apply_proxy_env_to_current_process, check_proxy_nodes,
    confirm_proxy_check_for_launch, ensure_proxy_daemon, run_proxy_daemon,
    stop_proxy_daemon_if_running, validate_proxy_config, NodeCheckResult, ProxyCheckReport,
    ProxyConfig, DEFAULT_LOCAL_PROXY_PORT, GOOGLE_AI_NODES, HARDENED_CHROMIUM_ARGS, NO_PROXY_VALUE,
    PROXY_BYPASS_LIST, PROXY_DAEMON_ARG,
};
pub use shortcut::{
    create_space_shortcuts, has_any_space_shortcut, has_space_shortcut, remove_space_shortcuts,
    shortcut_file_name, shortcut_locations,
};
pub use theme::{all_themes, resolve_theme, SpaceThemePreset};

/// Canonical LinkedIn profile URL for CoGravity's original creator (w3ritt).
pub const CREATOR_LINKEDIN_URL: &str = "https://www.linkedin.com/in/keithlihk/";

/// Canonical GitHub repository URL for official CoGravity source code and verified releases.
pub const OFFICIAL_GITHUB_REPO_URL: &str = "https://github.com/absolutso2new-collab/OrbitSpaces";

#[cfg(windows)]
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static NEXT_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum CoGravityError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Space name cannot be empty.")]
    EmptySpaceName,
    #[error("Another Space already uses that name or shortcut '{0}'.")]
    DuplicateSpaceName(String),
    #[error("Invalid space ID: {0}")]
    InvalidSpaceId(String),
    #[error("Space '{0}' was not found.")]
    SpaceNotFound(String),
    #[error("Folder does not exist: {0}")]
    FolderNotFound(String),
    #[error("Invalid space configuration: {0}")]
    InvalidSpace(String),
    #[error("Antigravity 2.0 was not found: {0}")]
    AntigravityNotFound(String),
    #[error("Selected file must be Google Antigravity 2.0 (Antigravity.exe): {0}")]
    InvalidAntigravityExecutable(String),
    #[error("Could not close Antigravity 2.0 (PID {pid}): Access denied. If that window was launched as Administrator, close it directly.")]
    StopAccessDenied { pid: u32 },
    #[error("Could not close Antigravity 2.0 (PID {pid}): Process did not exit in time.")]
    StopTimedOut { pid: u32 },
    #[error("Process error: {0}")]
    Process(String),
    #[error("Shortcut error: {0}")]
    Shortcut(String),
}

/// Builds a `Command` that never flashes a Windows console window in GUI builds.
pub(crate) fn hidden_command(program: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

#[cfg(windows)]
fn resolve_windows_rundll32_path() -> Result<std::path::PathBuf, CoGravityError> {
    if let Some(sys_root) = std::env::var_os("SystemRoot").filter(|v| !v.is_empty()) {
        let candidate = std::path::PathBuf::from(sys_root)
            .join("System32")
            .join("rundll32.exe");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    let fallback = std::path::PathBuf::from(r"C:\Windows\System32\rundll32.exe");
    if fallback.is_file() {
        return Ok(fallback);
    }
    Err(CoGravityError::Io(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "Could not locate Windows System32 rundll32.exe.",
    )))
}

#[cfg(windows)]
fn resolve_windows_explorer_path() -> Result<std::path::PathBuf, CoGravityError> {
    if let Some(sys_root) = std::env::var_os("SystemRoot").filter(|v| !v.is_empty()) {
        let candidate = std::path::PathBuf::from(sys_root).join("explorer.exe");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    let fallback = std::path::PathBuf::from(r"C:\Windows\explorer.exe");
    if fallback.is_file() {
        return Ok(fallback);
    }
    Err(CoGravityError::Io(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "Could not locate Windows explorer.exe.",
    )))
}

/// Opens an existing local directory in the host OS file manager (Windows Explorer on Windows).
///
/// Rejects missing paths or non-directory files before spawning and resolves an absolute
/// `explorer.exe` path on Windows to prevent working-directory search-path hijacking.
pub fn open_directory_in_explorer(dir: &Path) -> Result<(), CoGravityError> {
    if !dir.is_dir() {
        return Err(CoGravityError::FolderNotFound(dir.display().to_string()));
    }
    #[cfg(windows)]
    {
        let explorer = resolve_windows_explorer_path()?;
        let normalized_dir = strip_verbatim_and_normalize_slashes(dir);
        let _child = hidden_command(explorer).arg(normalized_dir).spawn()?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let _child = Command::new("open").arg(dir).spawn()?;
        Ok(())
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _child = Command::new("xdg-open").arg(dir).spawn()?;
        Ok(())
    }
}

fn open_allowlisted_https_url(url: &'static str) -> Result<(), CoGravityError> {
    debug_assert!(url.starts_with("https://"));
    #[cfg(windows)]
    {
        let rundll32 = resolve_windows_rundll32_path()?;
        let _child = hidden_command(rundll32)
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let _child = Command::new("open").arg(url).spawn()?;
        Ok(())
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _child = Command::new("xdg-open").arg(url).spawn()?;
        Ok(())
    }
}

/// Opens the canonical creator LinkedIn profile (`CREATOR_LINKEDIN_URL`) in the user's
/// default system browser without accepting arbitrary external URLs.
pub fn open_creator_linkedin_url() -> Result<(), CoGravityError> {
    open_allowlisted_https_url(CREATOR_LINKEDIN_URL)
}

/// Opens the canonical official GitHub repository (`OFFICIAL_GITHUB_REPO_URL`) in the user's
/// default system browser so users can verify official downloads and SHA-256 checksums.
pub fn open_official_github_url() -> Result<(), CoGravityError> {
    open_allowlisted_https_url(OFFICIAL_GITHUB_REPO_URL)
}

/// Strips Windows `\\?\` / `\\?\UNC\` verbatim prefixes, normalizes `/` -> `\`,
/// and trims trailing backslashes (except drive roots like `C:\`).
pub(crate) fn strip_verbatim_and_normalize_slashes(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let stripped = if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        raw.into_owned()
    };
    let normalized = stripped.replace('/', "\\");
    if normalized.len() > 3 {
        normalized.trim_end_matches('\\').to_string()
    } else {
        normalized
    }
}

/// Atomically writes raw bytes to `path` via a unique sibling temporary file in the same
/// directory, flushing data and closing the handle before renaming so existing files remain
/// intact if writing fails on Windows.
pub(crate) fn atomic_write_bytes(path: &Path, bytes: &[u8]) -> Result<(), CoGravityError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;

    let file_name = path
        .file_name()
        .and_then(OsStr::to_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("config");
    let seq = NEXT_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = parent.join(format!(".{file_name}.{}.{seq}.tmp", std::process::id()));

    let write_res = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_data()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(CoGravityError::Io(err));
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(CoGravityError::Io(err));
    }

    Ok(())
}

/// Atomically writes UTF-8 text to `path` via [`atomic_write_bytes`].
pub(crate) fn atomic_write_str(path: &Path, contents: &str) -> Result<(), CoGravityError> {
    atomic_write_bytes(path, contents.as_bytes())
}

/// Canonical path comparison key (case-insensitive on Windows).
pub(crate) fn normalize_path_key(path: &Path) -> String {
    let normalized = strip_verbatim_and_normalize_slashes(path);
    if cfg!(windows) {
        normalized.to_ascii_lowercase()
    } else {
        normalized
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_verbatim_and_mixed_slash_paths() {
        let a = Path::new(r"\\?\D:\Projects\CoGravity\user-data\");
        let b = Path::new("d:/projects/cogravity/user-data");
        assert_eq!(normalize_path_key(a), normalize_path_key(b));

        let unc = Path::new(r"\\?\UNC\server\share\folder\");
        assert_eq!(
            strip_verbatim_and_normalize_slashes(unc),
            r"\\server\share\folder"
        );
    }

    #[test]
    fn atomic_write_str_replaces_existing_file_and_leaves_no_temp_files() {
        let base = std::env::temp_dir().join(format!("cogravity_atomic_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let target = base.join("nested").join("config.json");

        atomic_write_str(&target, r#"{"v":1}"#).expect("initial atomic write");
        assert_eq!(fs::read_to_string(&target).expect("read v1"), r#"{"v":1}"#);

        atomic_write_str(&target, r#"{"v":2}"#).expect("replace atomic write");
        assert_eq!(fs::read_to_string(&target).expect("read v2"), r#"{"v":2}"#);

        let leftovers: Vec<_> = fs::read_dir(target.parent().expect("parent"))
            .expect("read_dir")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "expected zero leftover .tmp siblings");

        // Failure path: renaming over an existing directory must fail and clean up its .tmp file.
        let dir_target = base.join("nested").join("existing-dir");
        fs::create_dir_all(&dir_target).expect("create existing dir target");
        assert!(atomic_write_str(&dir_target, r#"{"fail":true}"#).is_err());
        let failure_leftovers: Vec<_> = fs::read_dir(target.parent().expect("parent"))
            .expect("read_dir after failure")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(
            failure_leftovers.is_empty(),
            "failed atomic write must clean up its .tmp sibling"
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn creator_linkedin_url_and_system_handler_are_valid() {
        assert_eq!(
            CREATOR_LINKEDIN_URL,
            "https://www.linkedin.com/in/keithlihk/"
        );
        assert!(CREATOR_LINKEDIN_URL.starts_with("https://"));
        assert_eq!(
            OFFICIAL_GITHUB_REPO_URL,
            "https://github.com/absolutso2new-collab/OrbitSpaces"
        );
        assert!(OFFICIAL_GITHUB_REPO_URL.starts_with("https://"));

        #[cfg(windows)]
        {
            let rundll32 = resolve_windows_rundll32_path()
                .expect("expected Windows System32 rundll32.exe to exist");
            assert!(
                rundll32.is_absolute() && rundll32.is_file(),
                "expected absolute Windows System32 rundll32.exe path, got {}",
                rundll32.display()
            );
        }
    }

    #[test]
    fn explorer_launcher_validates_directory_and_system_binary() {
        let missing = std::env::temp_dir().join(format!(
            "cogravity_missing_dir_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&missing);
        let err = open_directory_in_explorer(&missing).expect_err("missing dir must fail");
        assert!(
            err.to_string().contains("Folder does not exist"),
            "unexpected error: {err}"
        );

        let regular_file = std::env::temp_dir().join(format!(
            "cogravity_not_a_dir_{}.txt",
            std::process::id()
        ));
        fs::write(&regular_file, "file").expect("create temp file");
        let file_err = open_directory_in_explorer(&regular_file).expect_err("file must fail");
        assert!(
            file_err.to_string().contains("Folder does not exist"),
            "unexpected file error: {file_err}"
        );
        let _ = fs::remove_file(&regular_file);

        #[cfg(windows)]
        {
            let explorer = resolve_windows_explorer_path()
                .expect("expected Windows explorer.exe to exist");
            assert!(
                explorer.is_absolute() && explorer.is_file(),
                "expected absolute Windows explorer.exe path, got {}",
                explorer.display()
            );
        }
    }
}

