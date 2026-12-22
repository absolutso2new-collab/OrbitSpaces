//! Locates Google Antigravity 2.0 (`Antigravity.exe`) and fingerprints updates.
//!
//! Strictly targets the standalone Antigravity 2.0 desktop app (`validate_antigravity_exe_path`
//! enforces a regular file named `Antigravity.exe` and rejects normalized-path self-execution;
//! distinct hard-link paths are not compared by file identity, and legacy IDE installations are
//! never used as a fallback) and computes a lightweight binary/version fingerprint so CoGravity
//! can perform best-effort stale-cache cleanup when Google updates Antigravity 2.0.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::CoGravityError;

fn validate_antigravity_exe_path(path: &Path) -> Result<PathBuf, CoGravityError> {
    if !path.is_file() {
        return Err(CoGravityError::AntigravityNotFound(format!(
            "Selected Antigravity 2.0 executable does not exist: {}",
            path.display()
        )));
    }
    let is_expected_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("Antigravity.exe"));
    if !is_expected_name {
        return Err(CoGravityError::InvalidAntigravityExecutable(
            path.display().to_string(),
        ));
    }
    if let Ok(self_exe) = env::current_exe() {
        if crate::normalize_path_key(&self_exe) == crate::normalize_path_key(path) {
            return Err(CoGravityError::InvalidAntigravityExecutable(
                "Antigravity.exe path cannot point to CoGravity.exe.".to_string(),
            ));
        }
    }
    Ok(path.to_path_buf())
}

/// Discovers Google Antigravity 2.0 (`Antigravity.exe`) strictly (never falls back to legacy IDE).
pub fn resolve_antigravity_exe(custom_path: Option<&Path>) -> Result<PathBuf, CoGravityError> {
    if let Some(path) = custom_path {
        return validate_antigravity_exe_path(path);
    }

    if let Ok(env_bin) = env::var("ANTIGRAVITY_BIN") {
        let candidate = PathBuf::from(env_bin.trim());
        if let Ok(valid) = validate_antigravity_exe_path(&candidate) {
            return Ok(valid);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(local_app) = env::var("LOCALAPPDATA") {
        let trimmed = local_app.trim();
        if !trimmed.is_empty() {
            let base = PathBuf::from(trimmed);
            candidates.push(base.join("Programs").join("antigravity").join("Antigravity.exe"));
            candidates.push(base.join("Programs").join("Antigravity").join("Antigravity.exe"));
            candidates.push(base.join("Antigravity").join("Antigravity.exe"));
        }
    }
    for var in ["ProgramFiles", "ProgramW6432"] {
        if let Ok(pf) = env::var(var) {
            let trimmed = pf.trim();
            if !trimmed.is_empty() {
                let candidate = PathBuf::from(trimmed)
                    .join("Antigravity")
                    .join("Antigravity.exe");
                if !candidates.contains(&candidate) {
                    candidates.push(candidate);
                }
            }
        }
    }

    candidates.into_iter().find(|p| p.is_file()).ok_or_else(|| {
        CoGravityError::AntigravityNotFound(
            "Install Google Antigravity 2.0 or click 'Locate Antigravity 2.0' to pick Antigravity.exe."
                .to_string(),
        )
    })
}

/// Fast pure-filesystem fingerprint of the installed Antigravity 2.0 binary so CoGravity can
/// detect host updates in microseconds and auto-heal stale GPU/V8 caches before launching a Space.
pub fn antigravity_fingerprint(exe_path: &Path) -> Option<String> {
    let meta = fs::metadata(exe_path).ok()?;
    let len = meta.len();
    let mtime_secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let version_tag = exe_path
        .parent()
        .and_then(|dir| fs::read_to_string(dir.join("version")).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "0".to_string());

    Some(format!("{version_tag}:{len}:{mtime_secs}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_binary_and_sibling_version_file() {
        let base = env::temp_dir().join(format!("cogravity_disc_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("create temp dir");
        let fake_exe = base.join("Antigravity.exe");
        fs::write(&fake_exe, b"binary-bytes").expect("write fake exe");
        fs::write(base.join("version"), "44.9.1\n").expect("write version");

        let resolved = resolve_antigravity_exe(Some(&fake_exe)).expect("resolve custom");
        assert_eq!(resolved, fake_exe);

        let fp = antigravity_fingerprint(&fake_exe).expect("fingerprint");
        assert!(fp.starts_with("44.9.1:12:"));

        let bogus_exe = base.join("calc.exe");
        fs::write(&bogus_exe, b"not-antigravity").expect("write bogus exe");
        assert!(matches!(
            resolve_antigravity_exe(Some(&bogus_exe)),
            Err(CoGravityError::InvalidAntigravityExecutable(_))
        ));

        let _ = fs::remove_dir_all(&base);
    }
}
