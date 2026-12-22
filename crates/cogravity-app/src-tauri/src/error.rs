//! Structured JSON error contract returned by all Tauri IPC commands and headless launches.
//!
//! Replaces flattened English error strings and client-side regex screen-scraping with typed
//! `CommandErrorCode` variants while always preserving underlying OS details verbatim.

use cogravity_core::CoGravityError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandErrorCode {
    TermsAcceptanceRequired,
    EmptySpaceName,
    DuplicateSpaceName,
    InvalidSpaceId,
    SpaceNotFound,
    SpaceNotRunning,
    SpaceRunningBeforeRepair,
    SpaceRunningBeforeSwitchAccount,
    SpaceRunningBeforeDelete,
    WindowFocusFailed,
    StopAccessDenied,
    StopTimedOut,
    AntigravityNotFound,
    InvalidAntigravityExecutable,
    FolderNotFound,
    CreatedButShortcutFailed,
    CreatedButLaunchFailed,
    UpdatedButShortcutFailed,
    AntigravityPathSavedButShortcutFailed,
    ShortcutFailed,
    ProcessFailed,
    IoFailed,
    JsonFailed,
    TaskJoinFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: CommandErrorCode,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub partial_save: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    pub detail: String,
}

impl CommandError {
    pub fn simple(code: CommandErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            partial_save: false,
            space_name: None,
            path: None,
            pid: None,
            detail: detail.into(),
        }
    }

    pub fn terms_required() -> Self {
        Self::simple(
            CommandErrorCode::TermsAcceptanceRequired,
            "Please review and accept the CoGravity Terms of Use & Legal Disclaimer before creating or launching Spaces.",
        )
    }

    pub fn space_not_found(space_id: impl Into<String>) -> Self {
        let id = space_id.into();
        Self {
            code: CommandErrorCode::SpaceNotFound,
            partial_save: false,
            space_name: Some(id.clone()),
            path: None,
            pid: None,
            detail: format!("Space '{id}' was not found."),
        }
    }

    pub fn partial_save(
        code: CommandErrorCode,
        space_name: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code,
            partial_save: true,
            space_name: Some(space_name.into()),
            path: None,
            pid: None,
            detail: detail.into(),
        }
    }

    pub fn encode_for_headless_file(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| self.detail.clone())
    }

    pub fn decode_from_headless_file(raw: String) -> Self {
        serde_json::from_str(&raw)
            .unwrap_or_else(|_| Self::simple(CommandErrorCode::ProcessFailed, raw))
    }
}

impl From<CoGravityError> for CommandError {
    fn from(err: CoGravityError) -> Self {
        match err {
            CoGravityError::Io(io_err) => {
                Self::simple(CommandErrorCode::IoFailed, io_err.to_string())
            }
            CoGravityError::Json(json_err) => {
                Self::simple(CommandErrorCode::JsonFailed, json_err.to_string())
            }
            CoGravityError::EmptySpaceName => {
                Self::simple(CommandErrorCode::EmptySpaceName, "Space name cannot be empty.")
            }
            CoGravityError::DuplicateSpaceName(shortcut) => Self::simple(
                CommandErrorCode::DuplicateSpaceName,
                format!("Another Space already uses that name or shortcut '{shortcut}'."),
            ),
            CoGravityError::InvalidSpaceId(msg) => {
                Self::simple(CommandErrorCode::InvalidSpaceId, msg)
            }
            CoGravityError::SpaceNotFound(id) => Self::space_not_found(id),
            CoGravityError::FolderNotFound(path) => Self {
                code: CommandErrorCode::FolderNotFound,
                partial_save: false,
                space_name: None,
                path: Some(path.clone()),
                pid: None,
                detail: format!("Folder does not exist: {path}"),
            },
            CoGravityError::InvalidSpace(msg) => {
                Self::simple(CommandErrorCode::InvalidSpaceId, msg)
            }
            CoGravityError::AntigravityNotFound(msg) => {
                Self::simple(CommandErrorCode::AntigravityNotFound, msg)
            }
            CoGravityError::InvalidAntigravityExecutable(path) => Self {
                code: CommandErrorCode::InvalidAntigravityExecutable,
                partial_save: false,
                space_name: None,
                path: Some(path.clone()),
                pid: None,
                detail: format!(
                    "Selected file must be Google Antigravity 2.0 (Antigravity.exe): {path}"
                ),
            },
            CoGravityError::StopAccessDenied { pid } => Self {
                code: CommandErrorCode::StopAccessDenied,
                partial_save: false,
                space_name: None,
                path: None,
                pid: Some(pid),
                detail: format!(
                    "Could not close Antigravity 2.0 (PID {pid}): Access denied. If that window was launched as Administrator, close it directly."
                ),
            },
            CoGravityError::StopTimedOut { pid } => Self {
                code: CommandErrorCode::StopTimedOut,
                partial_save: false,
                space_name: None,
                path: None,
                pid: Some(pid),
                detail: format!(
                    "Could not close Antigravity 2.0 (PID {pid}): Process did not exit in time."
                ),
            },
            CoGravityError::Process(msg) => Self::simple(CommandErrorCode::ProcessFailed, msg),
            CoGravityError::Shortcut(msg) => Self::simple(CommandErrorCode::ShortcutFailed, msg),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_core_errors_and_serializes_structured_camel_case_json() {
        let err = CommandError::from(CoGravityError::StopAccessDenied { pid: 4242 });
        let json = serde_json::to_value(&err).expect("serialize CommandError");
        assert_eq!(json["code"], "stop_access_denied");
        assert_eq!(json["pid"], 4242);
        assert!(json.get("partialSave").is_none());

        let partial = CommandError::partial_save(
            CommandErrorCode::CreatedButShortcutFailed,
            "Work",
            "Access denied",
        );
        let p_json = serde_json::to_value(&partial).expect("serialize partial save");
        assert_eq!(p_json["code"], "created_but_shortcut_failed");
        assert_eq!(p_json["partialSave"], true);
        assert_eq!(p_json["spaceName"], "Work");
        assert_eq!(p_json["detail"], "Access denied");
    }

    #[test]
    fn decodes_structured_and_legacy_headless_error_files() {
        let structured = CommandError::terms_required();
        let encoded = structured.encode_for_headless_file();
        assert_eq!(CommandError::decode_from_headless_file(encoded), structured);

        let legacy = CommandError::decode_from_headless_file("Legacy launch failure".to_string());
        assert_eq!(legacy.code, CommandErrorCode::ProcessFailed);
        assert_eq!(legacy.detail, "Legacy launch failure");
    }
}
