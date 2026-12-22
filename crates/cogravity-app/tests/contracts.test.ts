import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  APP_VERSION,
  CREATOR_LINKEDIN_URL,
  CURRENT_TERMS_VERSION,
  DEFAULT_THEMES,
  OFFICIAL_GITHUB_REPO_URL,
  previewShortcutFileName,
} from "../src/constants.ts";
import {
  ALL_COMMAND_ERROR_CODES,
  formatCommandError,
  isPartialSaveError,
  parseCommandError,
  type CommandErrorCode,
} from "../src/errors.ts";
import { normalizeUiLanguage, type UiLanguage } from "../src/i18n.ts";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const appRoot = path.resolve(__dirname, "..");
const repoRoot = path.resolve(appRoot, "..", "..");

function readUtf8(relToRepo: string): string {
  return fs.readFileSync(path.join(repoRoot, relToRepo), "utf8");
}

function collectFiles(dir: string, ext: string): string[] {
  const out: string[] = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...collectFiles(full, ext));
    } else if (entry.isFile() && entry.name.endsWith(ext)) {
      out.push(full);
    }
  }
  return out;
}

test("workspace manifest versions stay in strict lockstep", () => {
  const cargoToml = readUtf8("Cargo.toml");
  const cargoMatch = /\[workspace\.package\][\s\S]*?^version\s*=\s*"([^"]+)"/m.exec(cargoToml);
  assert.ok(cargoMatch, "Cargo.toml must declare [workspace.package] version");

  const pkg = JSON.parse(readUtf8("crates/cogravity-app/package.json")) as { version: string };
  const tauri = JSON.parse(readUtf8("crates/cogravity-app/src-tauri/tauri.conf.json")) as {
    version: string;
  };

  assert.equal(pkg.version, cargoMatch[1], "package.json version must match Cargo.toml");
  assert.equal(tauri.version, cargoMatch[1], "tauri.conf.json version must match Cargo.toml");
  assert.equal(
    APP_VERSION,
    "0.0.0-dev",
    "src/constants.ts must not embed a hardcoded release semver fallback",
  );
});

test("frontend preview fallback constants match cogravity-core Rust owners verbatim", () => {
  const coreLib = readUtf8("crates/cogravity-core/src/lib.rs");
  const coreConfig = readUtf8("crates/cogravity-core/src/config.rs");
  const coreTheme = readUtf8("crates/cogravity-core/src/theme.rs");

  const linkedinMatch = /pub const CREATOR_LINKEDIN_URL:\s*&str\s*=\s*"([^"]+)";/.exec(coreLib);
  const githubMatch = /pub const OFFICIAL_GITHUB_REPO_URL:\s*&str\s*=\s*"([^"]+)";/.exec(coreLib);
  const termsMatch = /pub const CURRENT_TERMS_VERSION:\s*u32\s*=\s*(\d+);/.exec(coreConfig);

  assert.equal(CREATOR_LINKEDIN_URL, linkedinMatch?.[1]);
  assert.equal(OFFICIAL_GITHUB_REPO_URL, githubMatch?.[1]);
  assert.equal(CURRENT_TERMS_VERSION, Number(termsMatch?.[1]));

  const rustPresets = [...coreTheme.matchAll(/\("([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)"\)/g)].map(
    (m) => ({
      id: m[1],
      label: m[2],
      badgeColor: m[3],
      hubSurfaceColor: m[4],
    }),
  );
  assert.deepEqual(DEFAULT_THEMES, rustPresets);
});

test("previewShortcutFileName matches Rust shortcut_file_name across illegal chars and Unicode spaces", () => {
  assert.equal(
    previewShortcutFileName("Account 2: Mobile / App?"),
    "Antigravity (Account 2 Mobile App).lnk",
  );
  assert.equal(
    previewShortcutFileName("Account\u30002\tWork"),
    "Antigravity (Account 2 Work).lnk",
  );
  assert.equal(previewShortcutFileName("  ...  "), "Antigravity (Space).lnk");
});

test("normalizeUiLanguage matches Rust config::normalize_ui_language", () => {
  assert.equal(normalizeUiLanguage(undefined), "en");
  assert.equal(normalizeUiLanguage(""), "en");
  assert.equal(normalizeUiLanguage("fr-FR"), "en");
  assert.equal(normalizeUiLanguage("zh-TW"), "zh-TW");
  assert.equal(normalizeUiLanguage("zh_hant"), "zh-TW");
  assert.equal(normalizeUiLanguage("zh-hk"), "zh-TW");
  assert.equal(normalizeUiLanguage("zh-CN"), "zh-CN");
  assert.equal(normalizeUiLanguage("zh_hans"), "zh-CN");
  assert.equal(normalizeUiLanguage("zh-sg"), "zh-CN");
});

function pascalToSnake(name: string): string {
  return name.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
}

test("typed CommandError codes stay 1:1 with Rust error.rs and preserve details in all 3 locales", () => {
  const errorRs = readUtf8("crates/cogravity-app/src-tauri/src/error.rs");
  const enumMatch = /pub enum CommandErrorCode\s*\{([\s\S]*?)\}/m.exec(errorRs);
  assert.ok(enumMatch, "Rust error.rs must define pub enum CommandErrorCode");

  const rustCodes = [...enumMatch[1].matchAll(/^\s*([A-Z][A-Za-z0-9]+)\s*,/gm)].map((m) =>
    pascalToSnake(m[1]),
  );
  assert.deepEqual(
    [...ALL_COMMAND_ERROR_CODES],
    rustCodes,
    "TypeScript ALL_COMMAND_ERROR_CODES must match Rust CommandErrorCode 1:1 in exact order",
  );

  const partialSaveCodes = new Set<CommandErrorCode>([
    "created_but_shortcut_failed",
    "created_but_launch_failed",
    "updated_but_shortcut_failed",
    "antigravity_path_saved_but_shortcut_failed",
  ]);
  const detailCodes = new Set<CommandErrorCode>([
    "invalid_space_id",
    "antigravity_not_found",
    "created_but_shortcut_failed",
    "created_but_launch_failed",
    "updated_but_shortcut_failed",
    "antigravity_path_saved_but_shortcut_failed",
    "shortcut_failed",
    "process_failed",
    "io_failed",
    "json_failed",
    "task_join_failed",
  ]);
  const spaceNameCodes = new Set<CommandErrorCode>([
    "space_not_found",
    "created_but_shortcut_failed",
    "created_but_launch_failed",
    "updated_but_shortcut_failed",
    "antigravity_path_saved_but_shortcut_failed",
  ]);
  const pathCodes = new Set<CommandErrorCode>([
    "invalid_antigravity_executable",
    "folder_not_found",
  ]);
  const pidCodes = new Set<CommandErrorCode>(["stop_access_denied", "stop_timed_out"]);

  const langs: UiLanguage[] = ["en", "zh-TW", "zh-CN"];

  for (const code of ALL_COMMAND_ERROR_CODES) {
    const payload = {
      code,
      partialSave: partialSaveCodes.has(code),
      spaceName: "Work",
      path: "C:\\Tools\\calc.exe",
      pid: 4242,
      detail: "OS_SENTINEL_DETAIL",
    };

    for (const lang of langs) {
      const formatted = formatCommandError(payload, lang);
      assert.ok(formatted.trim().length > 0, `empty formatted error for ${code} (${lang})`);
      assert.ok(
        !/[\u2014\u2013]/.test(formatted),
        `formatted error for ${code} (${lang}) must not contain em/en-dashes`,
      );
      if (detailCodes.has(code)) {
        assert.ok(
          formatted.includes("OS_SENTINEL_DETAIL"),
          `formatted error for ${code} (${lang}) must preserve detail verbatim`,
        );
      }
      if (spaceNameCodes.has(code)) {
        assert.ok(
          formatted.includes("Work"),
          `formatted error for ${code} (${lang}) must preserve spaceName`,
        );
      }
      if (pathCodes.has(code)) {
        assert.ok(
          formatted.includes("C:\\Tools\\calc.exe"),
          `formatted error for ${code} (${lang}) must preserve path`,
        );
      }
      if (pidCodes.has(code)) {
        assert.ok(
          formatted.includes("4242"),
          `formatted error for ${code} (${lang}) must preserve pid`,
        );
      }
    }
  }

  assert.equal(
    isPartialSaveError({
      code: "antigravity_path_saved_but_shortcut_failed",
      partialSave: true,
      spaceName: "Work",
      detail: "COM failed",
    }),
    true,
  );
  assert.equal(isPartialSaveError({ code: "empty_space_name", detail: "empty" }), false);

  const fromJsonString = parseCommandError(
    JSON.stringify({ code: "stop_timed_out", pid: 777, detail: "timed out" }),
  );
  assert.equal(fromJsonString.code, "stop_timed_out");
  assert.equal(fromJsonString.pid, 777);
});

test("UI files, docs, security policy, changelog, and release workflow contain zero em-dashes or en-dashes", () => {
  const checkedPaths = [
    "crates/cogravity-app/index.html",
    "crates/cogravity-app/src/i18n.ts",
    "CONTRIBUTING.md",
    "README.md",
    "README.zh-TW.md",
    "README.zh-CN.md",
    "SECURITY.md",
    "CHANGELOG.md",
    ".github/workflows/release.yml",
  ];
  for (const rel of checkedPaths) {
    const content = readUtf8(rel);
    assert.ok(!/[\u2014\u2013]/.test(content), `${rel} must not contain em-dashes or en-dashes`);
  }
});

test("all CSS class selectors in styles.css are referenced by TSX/HTML sources", () => {
  const css = readUtf8("crates/cogravity-app/src/styles.css");
  const tsxSources = collectFiles(path.join(appRoot, "src"), ".tsx").map((p) =>
    fs.readFileSync(p, "utf8"),
  );
  const allMarkup = [readUtf8("crates/cogravity-app/index.html"), ...tsxSources].join("\n");

  // Strip comments and extract class selectors while ignoring numeric decimals inside declarations.
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const selectorBlocks = withoutComments.replace(/\{[^{}]*\}/g, "\n");
  const classMatches = [...selectorBlocks.matchAll(/\.([a-zA-Z_-][a-zA-Z0-9_-]*)/g)].map(
    (m) => m[1],
  );
  const uniqueClasses = [...new Set(classMatches)];

  const missing = uniqueClasses.filter((cls) => !allMarkup.includes(cls));
  assert.deepEqual(missing, [], `Found orphaned CSS classes not referenced in TSX/HTML: ${missing.join(", ")}`);
});

test("CHANGELOG.md release notes, Node.js 26 LTS CI pin, and unflagged node --test contracts hold", () => {
  const pkg = JSON.parse(readUtf8("crates/cogravity-app/package.json")) as {
    version: string;
    scripts: { test: string };
  };
  assert.equal(
    pkg.scripts.test,
    "node --test tests/contracts.test.ts",
    "package.json test script must use unflagged native TypeScript execution",
  );
  const changelog = readUtf8("CHANGELOG.md");
  const escapedVersion = pkg.version.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const sectionRegex = new RegExp(
    `^##\\s+v${escapedVersion}(?::\\s*([^\\r\\n]+))?\\r?\\n([\\s\\S]*?)(?=^##\\s+v\\d+\\.\\d+\\.\\d+|(?![\\s\\S]))`,
    "m",
  );
  const match = sectionRegex.exec(changelog);
  assert.ok(match, `CHANGELOG.md must contain a '## v${pkg.version}' section`);
  assert.ok(
    /^-\s+/m.test(match[2].trim()),
    `CHANGELOG.md section for v${pkg.version} must include non-empty bullet release notes`,
  );

  const releaseYml = readUtf8(".github/workflows/release.yml");
  assert.match(
    releaseYml,
    /^\s*node-version:\s*"26\.\d+\.\d+"/m,
    "release.yml must pin Active LTS Node.js 26.x",
  );
  assert.ok(
    releaseYml.includes("CHANGELOG.md") &&
      releaseYml.includes("CoGravity-Release-Notes") &&
      releaseYml.includes("body_path: release-notes/release-notes.md"),
    "release.yml must extract CHANGELOG.md notes into CoGravity-Release-Notes and wire body_path",
  );
  assert.ok(
    !/^\s*body:\s*\|/m.test(releaseYml),
    "release.yml must not hardcode a static body: block that omits CHANGELOG.md release notes",
  );

  const usesMatches = [...releaseYml.matchAll(/^\s*uses:\s*([^\s#]+)/gm)].map((m) => m[1]);
  assert.ok(usesMatches.length >= 7, "release.yml must declare pinned GitHub Actions");
  for (const actionRef of usesMatches) {
    assert.match(
      actionRef,
      /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+@[0-9a-f]{40}$/,
      `GitHub Action '${actionRef}' must be pinned to an immutable 40-char commit SHA`,
    );
  }
});
