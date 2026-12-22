# Contributing to CoGravity

Thank you for your interest in improving **CoGravity**!

## Product Philosophy (Read First)

CoGravity is intentionally focused and simple:

- **Audience:** Vibe Coders who work on multiple separate projects in parallel across multiple Google accounts inside the **Google Antigravity 2.0 Windows App** (`Antigravity.exe`).
- **In Scope:** Frictionless Space creation, rock-solid Windows account/keyring isolation, clean Desktop & Start Menu shortcuts (`0 MB` idle RAM), safe Skills/Plugins/Presets sharing, clear UI feedback, and zero-footprint Portable Mode.
- **Intentionally Out of Scope:** CLI-only workflows, legacy IDE launchers, local API proxies/quota switchers, automatic Git worktree managers, or background tray daemons. Keeping CoGravity focused is what keeps it simple, trustworthy, and fast.

## Workspace Layout

```text
CoGravity/
├── Cargo.toml                         # Rust workspace manifest & release LTO profile
├── crates/
│   ├── cogravity-core/src/            # Pure-Rust Windows engine (config LockFileEx, COM shortcuts, ICO, account cache, process)
│   │   └── isolation/                 # Modular NTFS reparse-safe fs_win.rs, marketplace.rs provenance sync & tests.rs
│   └── cogravity-app/                 # React 19 + TypeScript UI & Tauri v2 desktop/headless shell
│       ├── src-tauri/src/             # Tauri IPC commands (lib.rs) & structured 24-variant CommandError contract (error.rs)
│       ├── src/                       # Modular UI (App.tsx, types/constants/errors/icons/i18n, components/ & modals/)
│       └── tests/contracts.test.ts    # Zero-dependency Node TypeScript cross-stack SSOT & error parity tests
├── docs/
│   └── SYSTEM_KNOWLEDGE.md            # Empirical Windows & Antigravity 2.0 Hidden Truths
├── extras/windows-github-bridge/      # Optional Windows Antigravity plugin for GitHub API over local proxy
├── SECURITY.md                        # Privacy, credential isolation, Win32 COM & CI verification policy
├── TERMS_AND_DISCLAIMER.txt           # Canonical ASCII Terms & MIT License bundled into installers and Portable ZIP
└── .github/workflows/release.yml      # Commit-SHA-pinned Windows x64 CI build, test, Clippy, Rustdoc & Release pipeline
```

## Local Verification Checklist (Windows)

Prerequisites: **Windows 10/11 x64**, [Rust stable](https://rustup.rs/) (MSVC toolchain), and [Node.js 26.15.1 LTS](https://nodejs.org/) recommended (`22.18.0+` minimum for unflagged native TypeScript execution in `npm test`).

Before opening a pull request, please verify all checks pass cleanly on Windows:

```powershell
# 1. Frontend dependencies, cross-stack contract tests, TypeScript check & Vite bundle
Set-Location crates\cogravity-app
npm ci
npm test
npm run build

# 2. Full workspace Rust unit tests (cogravity-core + cogravity-app)
Set-Location ..\..
cargo test --workspace

# 3. Strict workspace Clippy (zero warnings allowed)
cargo clippy --workspace --all-targets -- -D warnings

# 4. Strict Rustdoc check (zero broken doc comments)
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --no-deps --workspace
```

If your change affects Windows Portable Mode, also test launching the built binary inside a temporary folder containing an empty `portable.flag` file and verify `WebView2\` is created inside that folder without modifying `%LOCALAPPDATA%\dev.cogravity.app`.

## Pull Request Tips

- Keep PRs small, focused, and backed by unit tests in `cogravity-core` / `cogravity-app` whenever touching path, locking, isolation, account, icon, shortcut, or IPC error logic.
- Keep cross-stack invariants green in `crates/cogravity-app/tests/contracts.test.ts` (manifest lockstep, 24-variant Rust `CommandErrorCode` <-> TypeScript `ALL_COMMAND_ERROR_CODES` parity, theme/URL/sanitizer parity, CSS selector usage, and zero em/en-dashes).
- Update [README.md](README.md) (along with its translations [README.zh-TW.md](README.zh-TW.md) and [README.zh-CN.md](README.zh-CN.md)), [SECURITY.md](SECURITY.md), or [docs/SYSTEM_KNOWLEDGE.md](docs/SYSTEM_KNOWLEDGE.md) in the same PR if user-facing behavior or Antigravity 2.0 platform invariants change.
- Never commit personal `.gemini` tokens, `spaces.json` files, or hard-coded user paths.
