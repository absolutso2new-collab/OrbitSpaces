import type { SpaceThemePreset } from "./types.ts";

/** Build-time version injected by Vite from `package.json`, with neutral non-Vite test fallback. */
export const APP_VERSION: string =
  typeof __COGRAVITY_APP_VERSION__ !== "undefined" ? __COGRAVITY_APP_VERSION__ : "0.0.0-dev";

/**
 * Browser-preview fallback mirrors of canonical Rust constants in `crates/cogravity-core`.
 * Enforced for exact byte parity by `tests/contracts.test.ts`.
 */
export const CURRENT_TERMS_VERSION = 1;
export const CREATOR_LINKEDIN_URL = "https://github.com/absolutso2new-collab/OrbitSpaces";
export const OFFICIAL_GITHUB_REPO_URL = "https://github.com/absolutso2new-collab/OrbitSpaces";
export const OFFICIAL_GITHUB_DISPLAY = OFFICIAL_GITHUB_REPO_URL.replace(/^https?:\/\//, "");

export const DEFAULT_THEMES: SpaceThemePreset[] = [
  { id: "indigo", label: "Nebula Indigo", badgeColor: "#6366f1", hubSurfaceColor: "#0b0d1a" },
  { id: "emerald", label: "Aurora Emerald", badgeColor: "#10b981", hubSurfaceColor: "#071410" },
  { id: "amber", label: "Solar Amber", badgeColor: "#f59e0b", hubSurfaceColor: "#161007" },
  { id: "rose", label: "Nova Rose", badgeColor: "#ec4899", hubSurfaceColor: "#160911" },
  { id: "cyan", label: "Glacier Cyan", badgeColor: "#06b6d4", hubSurfaceColor: "#071318" },
  { id: "obsidian", label: "Pure Obsidian", badgeColor: "#94a3b8", hubSurfaceColor: "#070708" },
];

/**
 * Client-side mirror of `cogravity_core::shortcut::shortcut_file_name` for instant collision checks.
 * Maps control chars, all Unicode whitespace (including `\u3000`), and illegal Windows filename
 * characters to ASCII space so preview collision rules match Rust 1:1.
 */
export function previewShortcutFileName(spaceName: string): string {
  const cleaned = spaceName
    .trim()
    .replace(/[\u0000-\u001f\u007f-\u009f\s<>:"/\\|?*]/gu, " ")
    .replace(/ {2,}/g, " ")
    .trim()
    .replace(/\.+$/g, "")
    .trim();
  return `Antigravity (${cleaned || "Space"}).lnk`;
}

export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    Boolean((window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__)
  );
}

