import { MESSAGES, type UiLanguage } from "./i18n.ts";

export const ALL_COMMAND_ERROR_CODES = [
  "terms_acceptance_required",
  "empty_space_name",
  "duplicate_space_name",
  "invalid_space_id",
  "space_not_found",
  "space_not_running",
  "space_running_before_repair",
  "space_running_before_switch_account",
  "space_running_before_delete",
  "window_focus_failed",
  "stop_access_denied",
  "stop_timed_out",
  "antigravity_not_found",
  "invalid_antigravity_executable",
  "folder_not_found",
  "created_but_shortcut_failed",
  "created_but_launch_failed",
  "updated_but_shortcut_failed",
  "antigravity_path_saved_but_shortcut_failed",
  "shortcut_failed",
  "process_failed",
  "io_failed",
  "json_failed",
  "task_join_failed",
] as const;

export type CommandErrorCode = (typeof ALL_COMMAND_ERROR_CODES)[number];

export interface CommandErrorPayload {
  code: CommandErrorCode;
  partialSave?: boolean;
  spaceName?: string | null;
  path?: string | null;
  pid?: number | null;
  detail: string;
}

const KNOWN_ERROR_CODES = new Set<string>(ALL_COMMAND_ERROR_CODES);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

export function parseCommandError(err: unknown): CommandErrorPayload {
  if (isRecord(err) && typeof err.code === "string" && KNOWN_ERROR_CODES.has(err.code)) {
    return {
      code: err.code as CommandErrorCode,
      partialSave: err.partialSave === true,
      spaceName: typeof err.spaceName === "string" ? err.spaceName : null,
      path: typeof err.path === "string" ? err.path : null,
      pid: typeof err.pid === "number" ? err.pid : null,
      detail: typeof err.detail === "string" ? err.detail : String(err.code),
    };
  }

  if (typeof err === "string") {
    try {
      const parsed: unknown = JSON.parse(err);
      if (isRecord(parsed) && typeof parsed.code === "string" && KNOWN_ERROR_CODES.has(parsed.code)) {
        return parseCommandError(parsed);
      }
    } catch {
      // Plain text fallback error from runtime or preview.
    }
    return { code: "process_failed", detail: err };
  }

  if (err instanceof Error) {
    return { code: "process_failed", detail: err.message };
  }

  return { code: "process_failed", detail: String(err) };
}

export function isPartialSaveError(err: unknown): boolean {
  return parseCommandError(err).partialSave === true;
}

/**
 * Formats structured Rust `CommandError` payloads into the active UI locale using an
 * exhaustive `switch` over `CommandErrorCode` while preserving OS details verbatim.
 */
export function formatCommandError(err: unknown, lang: UiLanguage): string {
  const parsed = parseCommandError(err);
  const e = MESSAGES[lang].errors;

  switch (parsed.code) {
    case "terms_acceptance_required":
      return e.termsAcceptanceRequired;
    case "empty_space_name":
      return e.emptySpaceName;
    case "duplicate_space_name":
      return e.duplicateSpaceName;
    case "invalid_space_id":
      return e.invalidSpaceId(parsed.detail);
    case "space_not_found":
      return e.spaceNotFound(parsed.spaceName ?? parsed.detail);
    case "space_not_running":
      return e.spaceNotRunning;
    case "space_running_before_repair":
      return e.spaceRunningBeforeRepair;
    case "space_running_before_switch_account":
      return e.spaceRunningBeforeSwitchAccount;
    case "space_running_before_delete":
      return e.spaceRunningBeforeDelete;
    case "window_focus_failed":
      return e.windowFocusFailed;
    case "stop_access_denied":
      return e.stopAccessDenied(parsed.pid ?? 0);
    case "stop_timed_out":
      return e.stopTimedOut(parsed.pid ?? 0);
    case "antigravity_not_found":
      return e.antigravityNotFound(parsed.detail);
    case "invalid_antigravity_executable":
      return e.invalidAntigravityExecutable(parsed.path ?? parsed.detail);
    case "folder_not_found":
      return e.folderNotFound(parsed.path ?? parsed.detail);
    case "created_but_shortcut_failed":
      return e.createdButShortcutFailed(parsed.spaceName ?? "", parsed.detail);
    case "created_but_launch_failed":
      return e.createdButLaunchFailed(parsed.spaceName ?? "", parsed.detail);
    case "updated_but_shortcut_failed":
      return e.updatedButShortcutFailed(parsed.spaceName ?? "", parsed.detail);
    case "antigravity_path_saved_but_shortcut_failed":
      return e.antigravityPathSavedButShortcutFailed(parsed.spaceName ?? "", parsed.detail);
    case "shortcut_failed":
      return e.shortcutFailed(parsed.detail);
    case "process_failed":
      return e.processFailed(parsed.detail);
    case "io_failed":
      return e.ioFailed(parsed.detail);
    case "json_failed":
      return e.jsonFailed(parsed.detail);
    case "task_join_failed":
      return e.taskJoinFailed(parsed.detail);
    default: {
      const exhaustive: never = parsed.code;
      return String(exhaustive);
    }
  }
}
