//! OneDrive-aware Windows Desktop and Start Menu `.lnk` shortcut management.
//!
//! Resolves real Windows Known Folders (`FOLDERID_Desktop`, Start Menu Programs) via
//! `directories::UserDirs` so shortcuts land on OneDrive-backed Desktops reliably.
//! Writes `.lnk` files natively via Win32 COM (`IShellLinkW` + `IPersistFile`) with zero
//! child processes, invoking `CoGravity.exe --launch <space-id>` with the Space's badged
//! `.ico` so Antigravity 2.0 launches headlessly at `0 MB` idle RAM.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use directories::UserDirs;

use crate::CoGravityError;

fn sanitize_shortcut_label(space_name: &str) -> String {
    let mut cleaned: String = space_name
        .trim()
        .chars()
        .map(|c| {
            if c.is_control()
                || c.is_whitespace()
                || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            {
                ' '
            } else {
                c
            }
        })
        .collect();

    while cleaned.contains("  ") {
        cleaned = cleaned.replace("  ", " ");
    }
    let trimmed = cleaned.trim().trim_end_matches('.').trim();
    if trimmed.is_empty() {
        "Space".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn shortcut_file_name(space_name: &str) -> String {
    format!("Antigravity ({}).lnk", sanitize_shortcut_label(space_name))
}

/// Resolves the user's real Windows Desktop (via `FOLDERID_Desktop`, supporting OneDrive Backup)
/// and Start Menu Programs folder (`Win + S` searchable).
pub fn shortcut_locations(space_name: &str) -> Vec<PathBuf> {
    let file_name = shortcut_file_name(space_name);
    let mut locations = Vec::new();

    if let Some(user_dirs) = UserDirs::new() {
        if let Some(desktop) = user_dirs.desktop_dir() {
            if desktop.is_dir() {
                locations.push(desktop.join(&file_name));
            }
        }
    }

    if let Ok(appdata) = env::var("APPDATA") {
        let trimmed = appdata.trim();
        if !trimmed.is_empty() {
            let start_menu = PathBuf::from(trimmed)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs");
            if start_menu.is_dir() {
                locations.push(start_menu.join(&file_name));
            }
        }
    }

    locations
}

/// Returns `true` only when every resolved shortcut target (Desktop and Start Menu) exists on disk.
pub fn has_space_shortcut(space_name: &str) -> bool {
    let locs = shortcut_locations(space_name);
    !locs.is_empty() && locs.iter().all(|p| p.is_file())
}

/// Returns `true` if at least one `.lnk` shortcut (Desktop or Start Menu) exists on disk.
pub fn has_any_space_shortcut(space_name: &str) -> bool {
    shortcut_locations(space_name).iter().any(|p| p.is_file())
}

#[cfg(windows)]
fn to_wide_null(value: &str) -> Vec<u16> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(windows)]
struct ComGuard {
    should_uninit: bool,
}

#[cfg(windows)]
impl ComGuard {
    fn init_apartment() -> Result<Self, CoGravityError> {
        use windows::Win32::Foundation::{RPC_E_CHANGED_MODE, S_FALSE, S_OK};
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr == S_OK || hr == S_FALSE {
            Ok(Self {
                should_uninit: true,
            })
        } else if hr == RPC_E_CHANGED_MODE {
            // Thread is already initialized as MTA; IShellLinkW works without re-initializing,
            // and we must NOT call CoUninitialize on drop because we did not increment refcount.
            Ok(Self {
                should_uninit: false,
            })
        } else {
            Err(CoGravityError::Shortcut(format!(
                "Could not initialize Windows COM for shortcut creation: {hr:?}"
            )))
        }
    }
}

#[cfg(windows)]
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

#[cfg(windows)]
fn write_windows_lnk_file(
    link_path: &Path,
    target_exe: &str,
    args: &str,
    work_dir: &str,
    icon_path: &str,
    icon_index: i32,
    description: &str,
) -> Result<(), CoGravityError> {
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

    let _com = ComGuard::init_apartment()?;
    let link_str = crate::strip_verbatim_and_normalize_slashes(link_path);
    let target_w = to_wide_null(target_exe);
    let args_w = to_wide_null(args);
    let work_dir_w = to_wide_null(work_dir);
    let icon_w = to_wide_null(icon_path);
    let desc_w = to_wide_null(description);
    let link_w = to_wide_null(&link_str);

    unsafe {
        let shell_link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| {
                CoGravityError::Shortcut(format!("Could not instantiate Windows ShellLink COM object: {e}"))
            })?;
        shell_link
            .SetPath(PCWSTR(target_w.as_ptr()))
            .map_err(|e| CoGravityError::Shortcut(format!("IShellLinkW::SetPath failed: {e}")))?;
        shell_link
            .SetArguments(PCWSTR(args_w.as_ptr()))
            .map_err(|e| CoGravityError::Shortcut(format!("IShellLinkW::SetArguments failed: {e}")))?;
        if !work_dir.is_empty() {
            shell_link
                .SetWorkingDirectory(PCWSTR(work_dir_w.as_ptr()))
                .map_err(|e| {
                    CoGravityError::Shortcut(format!("IShellLinkW::SetWorkingDirectory failed: {e}"))
                })?;
        }
        shell_link
            .SetIconLocation(PCWSTR(icon_w.as_ptr()), icon_index)
            .map_err(|e| {
                CoGravityError::Shortcut(format!("IShellLinkW::SetIconLocation failed: {e}"))
            })?;
        shell_link
            .SetDescription(PCWSTR(desc_w.as_ptr()))
            .map_err(|e| {
                CoGravityError::Shortcut(format!("IShellLinkW::SetDescription failed: {e}"))
            })?;

        let persist: IPersistFile = shell_link.cast().map_err(|e| {
            CoGravityError::Shortcut(format!("Could not query IPersistFile interface: {e}"))
        })?;
        persist
            .Save(PCWSTR(link_w.as_ptr()), true)
            .map_err(|e| {
                CoGravityError::Shortcut(format!(
                    "Could not save shortcut at {}: {e}",
                    link_path.display()
                ))
            })?;
    }

    if !link_path.is_file() {
        return Err(CoGravityError::Shortcut(format!(
            "Shortcut save succeeded but file was missing at {}",
            link_path.display()
        )));
    }
    Ok(())
}

/// Creates independent Windows `.lnk` shortcuts on the Desktop and in Start Menu natively via
/// Win32 COM (`IShellLinkW` + `IPersistFile`). Each shortcut runs `CoGravity.exe --launch <space_id>`
/// with the Space's color-badged `.ico` (falling back to Antigravity 2.0's native binary icon),
/// launching detached at `0 MB` idle RAM.
pub fn create_space_shortcuts(
    space_id: &str,
    space_name: &str,
    cogravity_exe: &Path,
    antigravity_exe: &Path,
    custom_icon_ico: Option<&Path>,
) -> Result<Vec<PathBuf>, CoGravityError> {
    #[cfg(not(windows))]
    {
        let _ = (
            space_id,
            space_name,
            cogravity_exe,
            antigravity_exe,
            custom_icon_ico,
        );
        return Err(CoGravityError::Shortcut(
            "Windows .lnk shortcuts are only supported on Windows.".to_string(),
        ));
    }

    #[cfg(windows)]
    {
        let targets = shortcut_locations(space_name);
        if targets.is_empty() {
            return Err(CoGravityError::Shortcut(
                "Could not locate Windows Desktop or Start Menu folder.".to_string(),
            ));
        }

        let target_exe = crate::strip_verbatim_and_normalize_slashes(cogravity_exe);
        let icon_source = custom_icon_ico
            .filter(|p| p.is_file())
            .unwrap_or(antigravity_exe);
        let icon_path = crate::strip_verbatim_and_normalize_slashes(icon_source);
        let work_dir = cogravity_exe
            .parent()
            .map(crate::strip_verbatim_and_normalize_slashes)
            .unwrap_or_default();
        let args = format!("--launch {space_id}");
        let safe_name = sanitize_shortcut_label(space_name);
        let desc = format!("Launch Antigravity 2.0 in CoGravity Space: {safe_name}");

        let mut created = Vec::with_capacity(targets.len());
        for link_path in targets {
            write_windows_lnk_file(
                &link_path,
                &target_exe,
                &args,
                &work_dir,
                &icon_path,
                0,
                &desc,
            )?;
            created.push(link_path);
        }

        if created.is_empty() {
            return Err(CoGravityError::Shortcut(
                "Shortcut save completed but no .lnk file was written.".to_string(),
            ));
        }

        Ok(created)
    }
}

pub fn remove_space_shortcuts(space_name: &str) {
    for path in shortcut_locations(space_name) {
        if path.is_file() {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_shortcut_names_including_unicode_whitespace() {
        assert_eq!(
            shortcut_file_name("Account 2: Mobile / App?"),
            "Antigravity (Account 2 Mobile App).lnk"
        );
        assert_eq!(
            shortcut_file_name("Account\u{3000}2\tWork"),
            "Antigravity (Account 2 Work).lnk"
        );
        assert_eq!(shortcut_file_name("  ...  "), "Antigravity (Space).lnk");
    }

    #[cfg(windows)]
    #[test]
    fn writes_and_reads_back_valid_com_shell_link_lnk() {
        use windows::core::{Interface, PCWSTR};
        use windows::Win32::System::Com::{
            CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM,
        };
        use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

        let base = env::temp_dir().join(format!("cogravity_lnk_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("create temp lnk dir");

        let target_exe = env::current_exe().expect("current exe");
        let icon_file = base.join("space-indigo.ico");
        fs::write(&icon_file, b"ico-stub").expect("write icon stub");
        let lnk_path = base.join("Antigravity (Work Space).lnk");

        let target_str = crate::strip_verbatim_and_normalize_slashes(&target_exe);
        let work_dir = target_exe
            .parent()
            .map(crate::strip_verbatim_and_normalize_slashes)
            .unwrap_or_default();
        let icon_str = crate::strip_verbatim_and_normalize_slashes(&icon_file);

        write_windows_lnk_file(
            &lnk_path,
            &target_str,
            "--launch work-space",
            &work_dir,
            &icon_str,
            0,
            "Launch Antigravity 2.0 in CoGravity Space: Work Space",
        )
        .expect("write native COM .lnk");

        assert!(lnk_path.is_file(), ".lnk file must exist on disk");

        let _com = ComGuard::init_apartment().expect("init COM for verify");
        let lnk_w = to_wide_null(&crate::strip_verbatim_and_normalize_slashes(&lnk_path));
        let (read_args, read_desc, read_icon, read_icon_idx) = unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                .expect("CoCreateInstance IShellLinkW");
            let persist: IPersistFile = link.cast().expect("cast IPersistFile");
            persist
                .Load(PCWSTR(lnk_w.as_ptr()), STGM(0))
                .expect("IPersistFile::Load");

            let mut args_buf = [0u16; 260];
            link.GetArguments(&mut args_buf).expect("GetArguments");
            let mut desc_buf = [0u16; 260];
            link.GetDescription(&mut desc_buf).expect("GetDescription");
            let mut icon_buf = [0u16; 260];
            let mut icon_idx: i32 = -1;
            link.GetIconLocation(&mut icon_buf, &mut icon_idx)
                .expect("GetIconLocation");

            let from_z = |buf: &[u16]| {
                let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                String::from_utf16_lossy(&buf[..len])
            };
            (from_z(&args_buf), from_z(&desc_buf), from_z(&icon_buf), icon_idx)
        };

        assert_eq!(read_args, "--launch work-space");
        assert_eq!(
            read_desc,
            "Launch Antigravity 2.0 in CoGravity Space: Work Space"
        );
        assert!(
            read_icon.eq_ignore_ascii_case(&icon_str),
            "expected icon {icon_str}, got {read_icon}"
        );
        assert_eq!(read_icon_idx, 0);

        let _ = fs::remove_dir_all(&base);
    }
}
