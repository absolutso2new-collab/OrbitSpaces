//! Win32 reparse-point-safe filesystem deletion, NTFS junction plumbing, and folder sizing.
//!
//! Safely removes sandbox trees containing Windows Shell hardened junctions (such as
//! `INetCache\Content.IE5` carrying `Everyone: Deny ReadData`) and `ReadOnly | Hidden | System`
//! folders (`Start Menu`, `desktop.ini`) without ever traversing or mutating external junction
//! targets.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use directories::UserDirs;

use crate::CoGravityError;

/// Short retry backoff (max 810ms total per locked entry) for Windows kernel handle rundown
/// when an Antigravity child process finishes closing handles immediately prior to deletion.
const TRANSIENT_FS_RETRY_MS: &[u64] = &[40, 100, 220, 450];

#[cfg(windows)]
const WIN_ATTR_READONLY: u32 = 0x0001;
#[cfg(windows)]
const WIN_ATTR_HIDDEN: u32 = 0x0002;
#[cfg(windows)]
const WIN_ATTR_SYSTEM: u32 = 0x0004;
#[cfg(windows)]
const WIN_ATTR_DIRECTORY: u32 = 0x0010;
#[cfg(windows)]
const WIN_ATTR_REPARSE_POINT: u32 = 0x0400;
#[cfg(windows)]
const WIN_ATTR_RESTRICTIVE_MASK: u32 = WIN_ATTR_READONLY | WIN_ATTR_HIDDEN | WIN_ATTR_SYSTEM;

pub(super) fn is_reparse_point(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        (meta.file_attributes() & WIN_ATTR_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn is_transient_fs_err(err: &std::io::Error) -> bool {
    err.kind() == ErrorKind::PermissionDenied || matches!(err.raw_os_error(), Some(5 | 32 | 145))
}

#[cfg(windows)]
pub(super) fn wide_null(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Clears `ReadOnly`, `Hidden`, and `System` attributes on a regular **non-reparse** entry.
/// Never call on a reparse point (`SetFileAttributesW` follows junctions to their targets).
#[cfg(windows)]
fn clear_regular_entry_attrs(path: &Path, is_dir: bool) {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        SetFileAttributesW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL,
    };

    let wide = wide_null(path);
    let target_attr = if is_dir {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    unsafe {
        let _ = SetFileAttributesW(PCWSTR(wide.as_ptr()), target_attr);
    }
}

/// Clears `ReadOnly`, `Hidden`, and `System` attributes on a reparse point **itself** using
/// `FILE_FLAG_OPEN_REPARSE_POINT` so the link target is never opened or mutated.
#[cfg(windows)]
fn clear_reparse_entry_attrs_no_follow(path: &Path, is_dir: bool) {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FileBasicInfo, SetFileInformationByHandle, FILE_ATTRIBUTE_DIRECTORY,
        FILE_ATTRIBUTE_NORMAL, FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        FILE_WRITE_ATTRIBUTES, OPEN_EXISTING,
    };

    let wide = wide_null(path);
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
    let flags = FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT;
    unsafe {
        if let Ok(handle) = CreateFileW(
            PCWSTR(wide.as_ptr()),
            FILE_WRITE_ATTRIBUTES.0,
            share,
            None,
            OPEN_EXISTING,
            flags,
            HANDLE::default(),
        ) {
            let basic = FILE_BASIC_INFO {
                FileAttributes: if is_dir {
                    FILE_ATTRIBUTE_DIRECTORY.0
                } else {
                    FILE_ATTRIBUTE_NORMAL.0
                },
                ..Default::default()
            };
            let _ = SetFileInformationByHandle(
                handle,
                FileBasicInfo,
                (&basic as *const FILE_BASIC_INFO).cast::<c_void>(),
                size_of::<FILE_BASIC_INFO>() as u32,
            );
            let _ = CloseHandle(handle);
        }
    }
}

/// Removes an NTFS junction or symlink reparse point without ever traversing or mutating its target.
/// Uses `RemoveDirectoryW` (`fs::remove_dir`) which requests `DELETE` rather than `FILE_LIST_DIRECTORY`
/// (`ReadData`), bypassing Windows Shell `Everyone: Deny ReadData` ACLs (e.g. `INetCache\Content.IE5`).
#[cfg(windows)]
fn remove_reparse_point_no_follow(path: &Path, attrs: u32) -> Result<(), CoGravityError> {
    let is_dir_reparse = (attrs & WIN_ATTR_DIRECTORY) != 0;
    if is_dir_reparse {
        // Best-effort mount-point tag strip; ignored if `Everyone: Deny ReadData` blocks it.
        let _ = junction::delete(path);
        if matches!(fs::symlink_metadata(path), Err(err) if err.kind() == ErrorKind::NotFound) {
            return Ok(());
        }
    }

    let mut attempt = 0usize;
    loop {
        let res = if is_dir_reparse {
            fs::remove_dir(path)
        } else {
            fs::remove_file(path)
        };
        match res {
            Ok(()) => return Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
            Err(err) if is_transient_fs_err(&err) && attempt < TRANSIENT_FS_RETRY_MS.len() => {
                if err.kind() == ErrorKind::PermissionDenied {
                    clear_reparse_entry_attrs_no_follow(path, is_dir_reparse);
                }
                thread::sleep(Duration::from_millis(TRANSIENT_FS_RETRY_MS[attempt]));
                attempt += 1;
            }
            Err(err) => return Err(CoGravityError::Io(err)),
        }
    }
}

/// Recursively deletes a sandbox directory tree on Windows without ever traversing any reparse point
/// (NTFS junctions or symlinks), clearing `ReadOnly`/`Hidden`/`System` attributes on regular entries
/// (`Start Menu`, `desktop.ini`, Git packfiles) and retrying transiently on Windows handle rundown.
pub(super) fn remove_tree_no_follow(path: &Path) -> Result<(), CoGravityError> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(CoGravityError::Io(err)),
    };

    if is_reparse_point(&meta) {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            return remove_reparse_point_no_follow(path, meta.file_attributes());
        }
        #[cfg(not(windows))]
        {
            return match fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
                Err(_) => match fs::remove_dir(path) {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(CoGravityError::Io(e)),
                },
            };
        }
    }

    if meta.is_dir() {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if (meta.file_attributes() & WIN_ATTR_RESTRICTIVE_MASK) != 0 {
                clear_regular_entry_attrs(path, true);
            }
        }

        let mut read_attempt = 0usize;
        let entries: Vec<PathBuf> = loop {
            match fs::read_dir(path) {
                Ok(rd) => {
                    let mut paths = Vec::new();
                    for entry in rd {
                        paths.push(entry?.path());
                    }
                    break paths;
                }
                Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
                Err(err)
                    if is_transient_fs_err(&err)
                        && read_attempt < TRANSIENT_FS_RETRY_MS.len() =>
                {
                    #[cfg(windows)]
                    clear_regular_entry_attrs(path, true);
                    thread::sleep(Duration::from_millis(TRANSIENT_FS_RETRY_MS[read_attempt]));
                    read_attempt += 1;
                }
                Err(err) => return Err(CoGravityError::Io(err)),
            }
        };

        for child in entries {
            remove_tree_no_follow(&child)?;
        }

        let mut rm_attempt = 0usize;
        loop {
            match fs::remove_dir(path) {
                Ok(()) => return Ok(()),
                Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
                Err(err)
                    if is_transient_fs_err(&err) && rm_attempt < TRANSIENT_FS_RETRY_MS.len() =>
                {
                    #[cfg(windows)]
                    clear_regular_entry_attrs(path, true);
                    thread::sleep(Duration::from_millis(TRANSIENT_FS_RETRY_MS[rm_attempt]));
                    rm_attempt += 1;
                }
                Err(err) => return Err(CoGravityError::Io(err)),
            }
        }
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if (meta.file_attributes() & WIN_ATTR_RESTRICTIVE_MASK) != 0 {
            clear_regular_entry_attrs(path, false);
        }
    }

    let mut rm_attempt = 0usize;
    loop {
        match fs::remove_file(path) {
            Ok(()) => return Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
            Err(err) if is_transient_fs_err(&err) && rm_attempt < TRANSIENT_FS_RETRY_MS.len() => {
                #[cfg(windows)]
                clear_regular_entry_attrs(path, false);
                thread::sleep(Duration::from_millis(TRANSIENT_FS_RETRY_MS[rm_attempt]));
                rm_attempt += 1;
            }
            Err(err) => return Err(CoGravityError::Io(err)),
        }
    }
}

/// Removes a single file (or reparse point without following its target), stripping restrictive
/// Windows attributes on regular files and retrying transiently during Chromium SQLite/handle rundown.
pub(super) fn remove_file_if_present(path: &Path) -> Result<(), CoGravityError> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(CoGravityError::Io(err)),
    };

    if is_reparse_point(&meta) {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            return remove_reparse_point_no_follow(path, meta.file_attributes());
        }
        #[cfg(not(windows))]
        {
            return match fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
                Err(err) => Err(CoGravityError::Io(err)),
            };
        }
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if (meta.file_attributes() & WIN_ATTR_RESTRICTIVE_MASK) != 0 {
            clear_regular_entry_attrs(path, false);
        }
    }

    let mut attempt = 0usize;
    loop {
        match fs::remove_file(path) {
            Ok(()) => return Ok(()),
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
            Err(err) if is_transient_fs_err(&err) && attempt < TRANSIENT_FS_RETRY_MS.len() => {
                #[cfg(windows)]
                clear_regular_entry_attrs(path, false);
                thread::sleep(Duration::from_millis(TRANSIENT_FS_RETRY_MS[attempt]));
                attempt += 1;
            }
            Err(err) => return Err(CoGravityError::Io(err)),
        }
    }
}

#[cfg(windows)]
pub(super) fn ensure_junction(link: &Path, target: &Path) -> Result<(), CoGravityError> {
    if !target.is_dir() {
        return Ok(());
    }
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }

    if fs::symlink_metadata(link).is_ok() {
        if junction::exists(link).unwrap_or(false) {
            let resolved_target = target.canonicalize().unwrap_or_else(|_| target.to_path_buf());
            let same_target = junction::get_target(link).ok().is_some_and(|current| {
                crate::normalize_path_key(&current) == crate::normalize_path_key(&resolved_target)
                    || crate::normalize_path_key(&current) == crate::normalize_path_key(target)
            });
            if same_target && link.exists() {
                return Ok(());
            }
            remove_junction_only(link)?;
        } else {
            // Preserve regular user folders without overwriting them.
            return Ok(());
        }
    }

    if crate::normalize_path_key(target) == crate::normalize_path_key(link) {
        return Ok(());
    }

    junction::create(target, link).map_err(|e| {
        CoGravityError::Io(std::io::Error::other(format!(
            "Failed to link folder {} -> {}: {e}",
            link.display(),
            target.display()
        )))
    })?;
    Ok(())
}

#[cfg(not(windows))]
pub(super) fn ensure_junction(_link: &Path, _target: &Path) -> Result<(), CoGravityError> {
    Ok(())
}

/// Safely removes ONLY a directory reparse point (NTFS junction or symlink) without ever
/// deleting files in its target.
#[cfg(windows)]
pub(super) fn remove_junction_only(link: &Path) -> Result<(), CoGravityError> {
    use std::os::windows::fs::MetadataExt;
    let Ok(meta) = fs::symlink_metadata(link) else {
        return Ok(());
    };
    if is_reparse_point(&meta) {
        remove_reparse_point_no_follow(link, meta.file_attributes())?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub(super) fn remove_junction_only(_link: &Path) -> Result<(), CoGravityError> {
    Ok(())
}

#[cfg(windows)]
pub(super) fn junction_points_to(link: &Path, expected_target: &Path) -> bool {
    if !junction::exists(link).unwrap_or(false) {
        return false;
    }
    let Ok(current) = junction::get_target(link) else {
        return false;
    };
    let current_key = crate::normalize_path_key(&current);
    if current_key == crate::normalize_path_key(expected_target) {
        return true;
    }
    expected_target
        .canonicalize()
        .ok()
        .is_some_and(|resolved| current_key == crate::normalize_path_key(&resolved))
}

#[cfg(not(windows))]
pub(super) fn junction_points_to(link: &Path, expected_target: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(link) else {
        return false;
    };
    if !is_reparse_point(&meta) {
        return false;
    }
    fs::read_link(link).ok().is_some_and(|current| {
        crate::normalize_path_key(&current) == crate::normalize_path_key(expected_target)
    })
}

pub(super) fn ensure_user_known_folders(home_dir: &Path) -> Result<(), CoGravityError> {
    fs::create_dir_all(home_dir)?;

    let user_dirs = UserDirs::new();
    let folders: [(&str, Option<PathBuf>); 3] = [
        (
            "Desktop",
            user_dirs
                .as_ref()
                .and_then(|u| u.desktop_dir().map(Path::to_path_buf)),
        ),
        (
            "Documents",
            user_dirs
                .as_ref()
                .and_then(|u| u.document_dir().map(Path::to_path_buf)),
        ),
        (
            "Downloads",
            user_dirs
                .as_ref()
                .and_then(|u| u.download_dir().map(Path::to_path_buf)),
        ),
    ];

    for (name, real_target) in folders {
        let link = home_dir.join(name);
        if let Some(target) = real_target {
            if target.is_dir() {
                ensure_junction(&link, &target)?;
                continue;
            }
        }
        if fs::symlink_metadata(&link).is_err() {
            fs::create_dir_all(&link)?;
        }
    }

    Ok(())
}

pub(super) fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if fs::symlink_metadata(&p).is_ok_and(|m| is_reparse_point(&m)) {
            continue;
        }
        if p.is_dir() {
            total = total.saturating_add(dir_size_bytes(&p));
        } else if let Ok(meta) = entry.metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}
