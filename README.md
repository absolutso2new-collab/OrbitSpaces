<div align="center">
  <img src="docs/assets/logo.svg" width="76" height="76" alt="CoGravity Logo" />
  <h1>CoGravity</h1>
  <p>
    <strong>Local Windows profile &amp; Desktop shortcut manager for unmodified Google Antigravity 2.0.</strong><br />
    Chrome-style isolated profile folders so one person can run 2 or more of their own authorized accounts side-by-side on one PC.<br />
    <strong>100% Account Isolation: zero OAuth proxy, zero quota pooling, zero binary patching, and zero auto-rotation.</strong> Color-badged shortcuts · <code>0 MB</code> background RAM.
  </p>

  <p>
    <strong>English</strong> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.zh-CN.md">简体中文</a>
  </p>

  <p>
    <a href="https://github.com/keithligh/CoGravity/releases/tag/v0.1.9"><img src="https://img.shields.io/badge/Release-v0.1.9-10b981?style=flat-square" alt="Release v0.1.9" /></a>
    <a href="https://github.com/keithligh/CoGravity/releases/latest"><img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20x64-6366f1?style=flat-square" alt="Platform Windows 10/11 x64" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT%20%C2%B7%20100%25%20Free-3b82f6?style=flat-square" alt="License MIT 100% Free" /></a>
    <img src="https://img.shields.io/badge/Idle%20Overhead-0%20MB%20RAM-0ea5e9?style=flat-square" alt="0 MB Idle RAM" />
    <img src="https://img.shields.io/badge/UI-English%20%C2%B7%20%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87%20%C2%B7%20%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-8b5cf6?style=flat-square" alt="Languages EN, Traditional Chinese, Simplified Chinese" />
  </p>

  <p>
    <a href="#download-for-windows"><strong>Download</strong></a> ·
    <a href="#visual-tour">Visual Tour</a> ·
    <a href="#built-for-heavy-antigravity-20-vibe-coders">Why CoGravity</a> ·
    <a href="#30-second-quick-start">30-Second Start</a> ·
    <a href="#peace-of-mind-clean-architecture--free-forever">Clean Architecture</a> ·
    <a href="#fair-use-policy-risks--legal-disclaimer">Fair Use &amp; Disclaimer</a> ·
    <a href="#everything-handled-under-the-hood">Under the Hood</a> ·
    <a href="#faq">FAQ</a>
  </p>

  <p>
    <a href="https://github.com/keithligh/CoGravity"><img src="https://img.shields.io/github/stars/keithligh/CoGravity?style=for-the-badge&logo=github&logoColor=fbbf24&label=%E2%98%85%20Star%20CoGravity%20on%20GitHub&color=d97706&labelColor=18181b" alt="Star CoGravity on GitHub" /></a>
    <br />
    <strong>100% Free &amp; Open Source.</strong> If CoGravity saves you time across your parallel Antigravity 2.0 workspaces, click <a href="https://github.com/keithligh/CoGravity"><strong>★ Star</strong></a> at the top right so fellow Vibe Coders can find it.
  </p>

  <br />

  <img src="docs/assets/dashboard-spaces.png" alt="CoGravity dashboard showing Primary Antigravity 2.0 alongside four parallel color-badged Account Spaces" width="900" />
</div>

---

## Built for Heavy Antigravity 2.0 Vibe Coders

If you build software in **Google Antigravity 2.0's Agent Mode** all day and max out a single top-tier paid subscription across parallel projects, buying a second full-price subscription (or keeping a personal Google account separated from an authorized work or client Google Workspace account) means you want each account and project running side-by-side on the **same Windows machine** instead of putting a second physical PC on your desk or juggling Remote Desktop VMs.

In the agentic coding era, CLIs are for AI agents while humans deserve a clean native Windows GUI: you should not have to sign out and lose momentum, wrestle with terminal flags, run sketchy local API proxies, or risk overwriting your main Antigravity 2.0 account.

> [!IMPORTANT]
> **100% Account Isolation, Zero Account Pooling (`$0` Subscription Savings):** CoGravity does **not** do account pooling, quota merging, token rotation, or API proxying. This project is the exact opposite: **strict account isolation**. Account isolation saves **`$0`** on subscriptions because every Space requires its own separately authorized, full-price account, solving a *"one PC on your desk instead of two physical PCs"* workspace problem rather than bypassing pricing or rate limits. Every Space simply launches its own independent, unmodified official `Antigravity.exe` window tied to one separate Google account and its own separate projects, just like separate Chrome Browser Profiles.

**CoGravity handles every Windows detail automatically under the hood and gets out of your way:**

| | What You Get Out of the Box |
| :--- | :--- |
| **One-Click Parallel Spaces** | Create a dedicated **Space** for each Google account in 3 seconds. Every Space has its own Google login, chat history, and independent Projects sidebar inside Antigravity 2.0, while your **Primary Antigravity 2.0** installation stays 100% untouched. |
| **Color-Badged Shortcuts (`0 MB` Idle RAM)** | Each Space writes a distinct color-badged `Antigravity (<Name>).lnk` icon natively via Win32 COM (zero `powershell.exe` child processes) on your Desktop (including OneDrive-backed Desktops) and Start Menu (`Win + S`). Double-clicking launches that account directly and exits the launcher immediately, with zero tray daemon required. |
| **Peace of Mind & Duplicate-Quota Guard** | CoGravity displays your untouched **Primary Antigravity 2.0** account read-only at the top, detects each Space's signed-in Google email automatically, warns immediately if two Spaces share the same Google account quota, and gives you 1-click **Switch Account** without deleting your Space. |
| **Safe Skills, Plugins & Presets Sharing** | One checkbox safely links your installed Antigravity 2.0 skills, plugins, sidecars, and `node_modules` and seeds a sanitized copy of your permission & model presets (`Turbo`, sandbox toggle, preferred models, stripping remote-control and billing keys) while logins and chats remain 100% isolated. |
| **True Zero-Footprint Portable Mode** | Extract `CoGravity-Portable\` onto any NTFS drive (local drive, second SSD, or NTFS-formatted USB drive) and run `CoGravity.exe`. Settings (`spaces.json`), isolated `Spaces\`, and WebView2 cache stay strictly inside that folder, automatically re-anchoring `Spaces\` if you ever move or rename the folder. |
| **Instant `EN · 繁 · 简` UI Toggle** | Defaults cleanly to **English**, with 1-click switching to **Traditional Chinese (`繁體中文`)** and **Simplified Chinese (`简体中文`)** remembered across launches. |

---

## Visual Tour

Everything is clean, plain-English, and visible at a glance: no hidden config files and no terminal guesswork.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/assets/onboarding-welcome.png" alt="CoGravity 3-step guided Welcome Guide onboarding screen" />
      <p align="center"><strong>Guided 3-Step Onboarding</strong><br />Clear first-run walkthrough, reopenable anytime via <strong>Quick Guide</strong> or <strong>Show Welcome Guide</strong> inside <strong>Help</strong>.</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/assets/create-space-modal.png" alt="CoGravity Create a New Space dialog with 6 subtle dark window tints and safe sharing toggles" />
      <p align="center"><strong>3-Second Setup &amp; 6 Subtle Window Tints</strong><br />Pick a name and dark Hub surface tint (<code>Nebula Indigo</code> through <code>Pure Obsidian</code>) so side-by-side windows never blend together.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/assets/how-it-works-modal.png" alt="CoGravity Settings dialog showing exact Portable runtime mode, Antigravity.exe path, and Spaces Folder with Open Folder and Copy Path" />
      <p align="center"><strong>100% Transparent Runtime Details</strong><br />Open <strong>Settings</strong> anytime to inspect or change your exact mode (<code>Portable</code> vs <code>Installed</code>), detected <code>Antigravity.exe</code> path, and <code>Spaces Folder</code> (with 1-click <strong>Open Folder</strong> and <strong>Copy Path</strong>), or click <strong>Help</strong> for a plain-English overview.</p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/assets/multilingual-cjk.png" alt="CoGravity 4-Space dashboard in Traditional Chinese with EN, Traditional Chinese, and Simplified Chinese toggle" />
      <p align="center"><strong>Native <code>EN · 繁 · 简</code> Language Toggle</strong><br />Defaults to English; switch to Traditional or Simplified Chinese in one click with region-accurate Windows CJK typography.</p>
    </td>
  </tr>
</table>

---

## Download for Windows

Grab the latest Windows x64 build from [**GitHub Releases**](https://github.com/keithligh/CoGravity/releases/latest): completely free, built transparently by GitHub Actions with SHA-256 checksums published on every release.

| Edition | Best For | Where Data Lives |
| :--- | :--- | :--- |
| **[`CoGravity_<version>_x64-portable.zip`](https://github.com/keithligh/CoGravity/releases/latest)** | **Zero-install Portable folder:** extract `CoGravity-Portable\` anywhere (e.g., `D:\Tools\CoGravity-Portable\`) and run `CoGravity.exe`. Move or copy anytime. | 100% inside `CoGravity-Portable\` (`spaces.json`, `Spaces\`, `WebView2\`), zero host `%LOCALAPPDATA%` footprint |
| **[`CoGravity_<version>_x64-setup.exe`](https://github.com/keithligh/CoGravity/releases/latest)** | **Standard Windows Installer (recommended for most users):** installs cleanly with Start Menu integration. | `%APPDATA%\CoGravity\spaces.json` and `%USERPROFILE%\.cogravity\spaces\` |
| **[`CoGravity_<version>_x64_en-US.msi`](https://github.com/keithligh/CoGravity/releases/latest)** | **Windows MSI Package:** standard `.msi` installer for preference or managed PCs. | `%APPDATA%\CoGravity\spaces.json` and `%USERPROFILE%\.cogravity\spaces\` |

Downloading CoGravity? Please click [**★ Star** at the top of this page](https://github.com/keithligh/CoGravity) while your installer downloads so more Antigravity 2.0 Vibe Coders can discover a clean, proxy-free account-isolation launcher.

> [!NOTE]
> **First-Launch Windows SmartScreen Tip:** CoGravity is 100% free, open-source MIT software and is not signed with a paid commercial EV certificate. On first run, Windows Defender SmartScreen may show *"Windows protected your PC"*. Click **More info** -> **Run anyway** to launch CoGravity, or verify the SHA-256 checksum on the GitHub Release page or compile directly from source below.

---

## 30-Second Quick Start

1. **Open CoGravity & Accept Terms:** Launch CoGravity from your Start Menu or from `CoGravity-Portable\CoGravity.exe`, review and accept the one-time built-in **Terms of Use, Fair Use & Legal Disclaimer** (readable in `EN · 繁 · 简` and re-openable anytime from **Settings** or the bottom footer).
   - Your untouched **Primary Antigravity 2.0** account appears read-only at the top so you always know which Google account your main installation uses.
2. **Create a Space:** Click **Create Your First Space** (or **New Space**), name it (for example, `SaaS Studio` or `Account 2`), pick a subtle window tint, and keep **Add color-badged shortcut to Desktop & Start Menu** and **Share my installed skills, plugins & presets** checked.
3. **Create, Launch & Sign In Once:** Click **Create & Launch** (or **Create Only** and click **Launch Antigravity** on the Space card later). Sign into your second Google account normally inside the newly opened Antigravity 2.0 window and open your second project.
4. **Close CoGravity and Work Normally:** Closing CoGravity leaves all running Antigravity 2.0 windows open. From then on, double-click your color-badged **`Antigravity (<Name>)`** Desktop shortcut (or press `Win + S`) to launch directly at **`0 MB` background RAM**. Need a refresher later? Click **Quick Guide** above your Spaces (or **Show Welcome Guide** inside **Help**) anytime.

> [!TIP]
> **Signed into the same Google account twice by mistake?** CoGravity detects duplicate accounts across your Primary install and Spaces automatically and shows a warning banner with 1-click **Switch Account**, clearing only that Space's sign-in tokens while keeping your projects, chats, tint, and shortcut intact.

---

## Peace of Mind, Clean Architecture & Free Forever

CoGravity is designed from day one to be **boring, clean, transparent, and trustworthy**, like Chrome Browser Profiles for Google Antigravity 2.0, never a hacky proxy or credential harvester.

| Principle | CoGravity (Clean Profile Launcher) | Typical Proxy / Multiplexer Workarounds |
| :--- | :--- | :--- |
| **Antigravity Binary** | Launches Google's **unmodified official `Antigravity.exe`** with per-Space `--user-data-dir` and isolated `USERPROFILE` / `HOME` environment separation (see [Risk Disclosure](#3-technical--account-risk-disclosure-assumption-of-risk) & [Under the Hood](#everything-handled-under-the-hood)) | Often injects DLLs, patches binaries, or wraps unofficial clients |
| **Google Sign-In & Auth** | **Official Google browser OAuth only** inside each Space's own window; CoGravity never handles passwords or runs an OAuth client | Intercepts, scrapes, or pools OAuth tokens across accounts |
| **API Traffic & Quotas** | **Zero proxy, zero MITM, zero quota spoofing.** Each Space uses its own separate authorized Google account and plan | Routes API calls through local proxies to rotate/spoof limits |
| **Network & Telemetry** | **Zero backend/API calls, `0` analytics, `0` tracking SDKs.** Runs 100% offline using native Windows fonts (`0` Google Fonts or external CDN requests in both the interactive GUI and headless `--launch` shortcuts) | Frequently phones home or sends telemetry |
| **License & Cost** | **100% Free & Open Source ([MIT License with Creator Attribution](LICENSE)):** free for personal and commercial use, zero paywalls, zero license keys; source code use must retain attribution to **Keith Li** ([LinkedIn](https://www.linkedin.com/in/keithlihk/) · [keithli.com](https://keithli.com)) | Subscriptions, closed-source binaries, or paywalled features |

Read the full privacy and credential-isolation breakdown in [**SECURITY.md**](SECURITY.md), and review the mandatory [**Fair Use Policy, Risks & Legal Disclaimer**](#fair-use-policy-risks--legal-disclaimer) below before using CoGravity.

---

## Fair Use Policy, Risks & Legal Disclaimer

### 1. Intended Fair Use (Authorized Accounts Only)

CoGravity is provided strictly as a local Windows profile and shortcut manager for **legitimate, authorized multi-account workflows by a single individual user**, such as running separate paid Google AI / Antigravity subscriptions that you personally own on independent projects in parallel, or keeping a personal Google account separated from an authorized work or client Google Workspace account on the same Windows PC.

You must hold valid, lawful authorization for every Google account you sign into and must comply in full with the [Google Terms of Service](https://policies.google.com/terms), the [Google Antigravity Additional Terms of Service](https://antigravity.google/terms) (including Section 6), any applicable third-party model provider terms, and any applicable employer or Google Workspace administrator policies.

### 2. Strictly Prohibited Abuse (Zero Tolerance)

> [!CAUTION]
> **Abuse Is Strictly Forbidden:** The authors and maintainers of CoGravity **strictly forbid** using this software to abuse, circumvent, interfere with, or violate Google's Terms of Service, third-party model terms, or applicable laws. CoGravity is **not** built for, and must **never** be used for, any of the following prohibited activities:
>
> - **Free-tier, trial, or promotional quota farming ("Sybil abuse"):** Creating, rotating, or operating bulk, fake, or disposable free accounts to evade rate limits, usage caps, or paid subscription tiers.
> - **Account sharing, pooling, or reselling:** Sharing, pooling, sublicensing, or reselling individual account entitlements or seats across multiple people, or operating shared or commercial proxy setups (prohibited under Section 6(c) of `antigravity.google/terms`).
> - **Unauthorized access or ban evasion:** Accessing any account you do not own or lack explicit permission to use, circumventing a prior suspension or restriction, or bypassing employer/Workspace security policies.
> - **Service interference or unlawful automation:** Any manual or automated activity that harms, disrupts, scrapes, or abuses Google's infrastructure or violates applicable law.

### 3. Technical & Account Risk Disclosure (Assumption of Risk)

- **Unofficial Windows Isolation Behavior:** Although CoGravity launches Google's unmodified official `Antigravity.exe` binary without modifying executables or proxying network traffic, its Windows keyring-collision isolation (`--user-data-dir`, `USERPROFILE` / `HOME` scoping, `SSH_CONNECTION`, and local `-keyring-unavailable` cache markers) relies on Antigravity's internal environment and file-storage fallback behavior rather than an officially supported or Google-endorsed multi-account desktop feature. Future Antigravity updates may alter, restrict, or break this behavior at any time without notice.
- **Local Credential & Portable Storage Security Risk:** To prevent parallel Spaces from overwriting your Primary Windows Credential Manager entry, secondary Spaces rely on Antigravity's local file-backed token storage inside `<space>\home\.gemini\` (including auto-refreshing OAuth session files), protected by Windows OS/filesystem permissions rather than Windows Credential Manager. You are solely responsible for securing your PC, avoiding shared or untrusted hosts, never syncing `Spaces\` to public or shared cloud storage, and encrypting removable media (for example, with BitLocker) if you run Portable Mode from a USB drive.
- **Sole Enforcement Discretion Belongs to Google:** Running multiple concurrent sessions from the same machine or public IP address remains visible to Google. Google LLC retains sole discretion to interpret and enforce its Terms of Service, apply rate limits, challenge sessions, or suspend or terminate Antigravity or account access. **Using CoGravity does not grant immunity from Google's Terms of Service or anti-abuse enforcement.**
- **Local Workspace & Data Precaution:** You remain solely responsible for maintaining backups of your repositories, local workspaces, and configuration files when using any third-party launcher or profile management utility.

### 4. Disclaimer of Warranties, Limitation of Liability & Sole User Responsibility

- **Provided "AS IS" Without Warranty:** Pursuant to the [MIT License](LICENSE), CoGravity is provided strictly **"AS IS" and "AS AVAILABLE", without warranty of any kind**, express or implied, including without limitation any warranties of merchantability, fitness for a particular purpose, non-infringement, accuracy, or ongoing compatibility with Google Antigravity.
- **Zero Responsibility for How Others Use This Software:** **The authors, maintainers, and contributors of CoGravity are not responsible or liable for how any user or third party chooses to use or misuse this software.** To the maximum extent permitted by applicable law, in no event shall the authors, maintainers, or contributors be liable for any claim, loss, or direct, indirect, incidental, special, exemplary, or consequential damages under any legal theory (whether in contract, tort, negligence, strict liability, or otherwise), including without limitation **Antigravity access restrictions, account flags, suspensions, bans, quota or subscription forfeiture, credential exposure, data loss, or business interruption**, arising from, out of, or in connection with CoGravity or the use or inability to use the software.
- **Sole User Responsibility & Hold Harmless:** By downloading, compiling, installing, or running CoGravity, you acknowledge that you use this software **entirely at your own risk**, that you alone are responsible for your accounts, conduct, and compliance with all third-party terms and applicable laws, and (to the maximum extent permitted by applicable law) that you agree to indemnify and hold harmless the authors, maintainers, and contributors from any claims, liabilities, or damages arising out of your misuse of the software or violation of third-party terms or laws.
- **No Support for Abuse & Right to Discontinue:** Maintainers will not provide technical support for abusive or Terms-violating usage and reserve the right to modify, suspend, or discontinue CoGravity or remove releases at any time without notice.
- **License Scope Boundary:** The [MIT License](LICENSE) governs copyright permissions for CoGravity's own source code only and grants no rights, licenses, endorsements, or exemptions under Google's or any third party's Terms of Service.

### 5. Non-Affiliation, Trademarks & Non-Legal-Advice Notice

CoGravity is an independent, community-developed open-source utility and is **not affiliated with, associated with, authorized by, sponsored by, or endorsed by Google LLC or Alphabet Inc.** "Google" and "Google Antigravity" are trademarks or registered trademarks of Google LLC, referenced strictly for nominative compatibility identification. *Nothing in this README or repository constitutes legal advice.*

---

## Everything Handled Under the Hood

Every subtle Windows and Antigravity 2.0 edge case is solved cleanly in pure Rust ([`crates/cogravity-core`](crates/cogravity-core)) and documented openly in [**docs/SYSTEM_KNOWLEDGE.md**](docs/SYSTEM_KNOWLEDGE.md):

```mermaid
flowchart LR
    Primary["Primary Antigravity 2.0 (Account 1 · Project A, Untouched)"]
    Shared["Host Skills, Plugins & Sidecars (Optional Deletion-Safe NTFS Junctions)"]
    Space2["CoGravity Space 2 (Account 2 · Project B, Isolated Profile & Keyring)"]
    Space3["CoGravity Space 3 (Account 3 · Project C, Isolated Profile & Keyring)"]
    Shortcut2["Color-Badged Desktop Shortcut (0 MB Idle RAM)"]
    Shortcut3["Color-Badged Desktop Shortcut (0 MB Idle RAM)"]

    Primary -. Read-only email check .- Space2
    Shared --> Space2
    Shared --> Space3
    Shortcut2 --> Space2
    Shortcut3 --> Space3
```

### Every Technical Detail Considered

| Windows / Antigravity 2.0 Detail | How CoGravity Handles It Automatically |
| :--- | :--- |
| **Windows Credential Manager Collisions (`gemini:antigravity`)** | Isolates `USERPROFILE` / `HOME` with `SSH_CONNECTION` and refreshes `-keyring-unavailable` cache markers (`jetski-standalone-keyring-unavailable`, `antigravity-keyring-unavailable`, `jetski-cli-keyring-unavailable`) on launch so `compositeTokenStorage` stores OAuth tokens privately inside each Space without setting `WSL_INTEROP=1`, keeping native Windows tools unaffected. |
| **Agent Terminal Tooling (`npm`, `git`, `cargo`, Browsers)** | Keeps real Windows `APPDATA`, `LOCALAPPDATA`, and `PATH` intact so every CLI tool, SDK cache, and browser inside your Antigravity 2.0 agent terminals works identically to your Primary install. |
| **Native Win32 COM Shortcuts & OneDrive Desktops** | Resolves real Windows Known Folders (`FOLDERID_Desktop`, `Documents`, `Downloads`) via `SHGetKnownFolderPath` (`directories::UserDirs`), normalizes Unicode whitespace in shortcut labels, and writes `.lnk` files natively via Win32 COM (`IShellLinkW` + `IPersistFile`) with zero `powershell.exe` child processes, working reliably on OneDrive-backed Desktops and enterprise hosts under PowerShell Constrained Language Mode or AppLocker. |
| **Windows Explorer `IconCache.db` Stale Icons** | Composites an anti-aliased Space color badge directly onto the 32-bpp BGRA DIB frames unpacked in `resources\app.asar.unpacked\icon.ico` in pure Rust (zero external image crates) and atomically writes `<space>\space-<theme>.ico` before removing stale icons so Windows Explorer updates shortcut badges immediately when you change tints. |
| **Safe Skills, Plugins, Sidecars & Preset Sync** | Links `.gemini/antigravity/skills`, `.gemini/config/{plugins,skills,sidecars,node_modules}`, `.gemini/skills`, and `.agents/skills` via deletion-safe NTFS junctions, seeds an allowlisted, sanitized `.gemini/config/config.json` (`permissionPreset`, `enableTerminalSandbox`, `autoExecutionPolicy`, orchestrator models; stripping `remoteControlEnabled`, `remoteControlHostname`, `globalPermissionGrants`, `useAiCredits`, and per-Space `mcp` variables), and pools/backfills Marketplace `installedFrom` catalog receipts across Primary and shared Spaces (failing closed if a shared target directory is unreadable, pruning orphaned pooled receipts when uninstalled or when sharing is toggled off, preserving built-in toggles and Space-local installs, and keeping Primary strictly read-only). |
| **Deletion-Safe NTFS Junction Unlinking** | Deleting a Space explicitly unlinks every managed NTFS junction (`Desktop`, `Documents`, `Downloads`, and shared skill/plugin folders) *before* removing the Space directory, so host files can never be deleted. |
| **Clean Exit & Silent Update Auto-Healing** | Defaults secondary Spaces to `runInBackground: "false"` so closing a Space window cleanly exits its `language_server.exe`, suppresses conflicting secondary auto-update restarts, and fingerprints `Antigravity.exe` on every launch to clear stale crash locks and temporary caches whenever Google updates Antigravity 2.0. |
| **Low-Overhead Account & Expiry Detection** | Inspects `app_storage.json`, `google_accounts.json`, and Go `StoredToken` JSON (`id_token_email` + `refresh_token`-aware expiry) strictly read-only through a bounded `(len, mtime)` metadata cache (with unrefreshable JWT expiry TTL) alongside visibility-gated UI polling that pauses while CoGravity is hidden or minimized. |
| **Cross-Process Locked & Crash-Safe Atomic Writes** | Serializes every `spaces.json` mutation across concurrent GUI actions and headless `--launch` shortcuts using an exclusive Win32 OS file lock (`LockFileEx` on `spaces.json.lock`), and writes `spaces.json`, `config.json`, `app_storage.json`, `GEMINI.md`, and `space-<theme>.ico` via sibling `.tmp` + `sync_data()` + atomic replace so crashes or power loss never corrupt state. |
| **True Zero-Footprint Relocate-Safe Portable Mode** | When `portable.flag` sits beside `CoGravity.exe`, automatically re-anchors `Spaces\` across folder moves/renames and binds Tauri v2's per-window `WebviewWindowBuilder::data_directory(<portable>\WebView2)`, keeping `%LOCALAPPDATA%\dev.cogravity.app` completely untouched and avoiding process-wide `WEBVIEW2_USER_DATA_FOLDER` leakage into launched `Antigravity.exe` child processes. |

### Exact Disk Layout of a Space

Every Space lives transparently in `%USERPROFILE%\.cogravity\spaces\<space-id>\` (or `<portable-folder>\Spaces\<space-id>\` in Portable Mode):

```text
<spaces-root>\<space-id>\
├── user-data\            # Passed via --user-data-dir=... (independent Electron storage & app_storage.json)
├── home\                 # Assigned as USERPROFILE / HOME (isolated .gemini OAuth tokens, chats & safe junctions)
└── space-<theme>.ico     # Pure-Rust color-badged multi-resolution Windows shortcut icon
```

---

## FAQ

- **Does CoGravity touch my main Antigravity 2.0 account, chats, or projects?**  
  Never. Your Primary Antigravity 2.0 installation is strictly read-only to CoGravity (used only to show your primary email for duplicate-quota reference and optionally link shared skills/plugins).
- **Can I run 2, 3, or 4 Antigravity 2.0 windows at the exact same time?**  
  Yes. Every Space runs as an independent, detached `Antigravity.exe` process tree with its own `--user-data-dir`, its own isolated `.gemini` token store, and its own subtle window tint.
- **How is CoGravity's Chrome-style profile isolation different from OAuth proxies, runtime patchers, or automated account-switching tools?**  
  Third-party tools addressed under Section 6 of the [Google Antigravity Terms](https://antigravity.google/terms) and the [official Antigravity FAQ](https://antigravity.google/docs/faq) typically extract or reuse Antigravity OAuth credentials inside external clients (such as `OpenClaw` or `OpenCode`), expose Antigravity as a `localhost` model proxy, patch `app.asar` or runtime binaries, wrap headless `agy -p` inside another coding agent, or monitor rate limits to automatically rotate or pool accounts. CoGravity does **none** of those things: it is strictly a local Windows profile folder and `.lnk` shortcut manager (its headless `--launch` shortcuts exit immediately after spawning `Antigravity.exe` for `0 MB` background RAM, with zero resident daemon) that starts Google's **unmodified official `Antigravity.exe`** using per-Space `--user-data-dir`, separate `USERPROFILE` / `HOME` directories, and local Windows Credential Manager collision-avoidance scoping (`SSH_CONNECTION` / `SSH_CLIENT` plus local `-keyring-unavailable` cache markers inside `<space>\home\.gemini\` so secondary Spaces do not overwrite your Primary keyring entry). You sign in manually through Google's own browser OAuth screen inside each Antigravity window and operate each window manually yourself; CoGravity reads local metadata strictly read-only in memory solely to display each Space's email and warn if two Spaces accidentally sign into the same Google account. CoGravity is an independent utility (not affiliated with or endorsed by Google LLC), and Google retains sole discretion to interpret and enforce its Terms of Service; see [**Fair Use Policy, Risks & Legal Disclaimer**](#fair-use-policy-risks--legal-disclaimer).
- **Do I need to install Marketplace plugins in every Antigravity 2.0 window, and why does clicking Install twice say `Another plugin is already installed in the folder "<name>"`?**  
  For Spaces that have **Share my installed skills, plugins & presets** enabled with an active shared `.gemini\config\plugins` junction (rather than sharing disabled or a preserved local `plugins` folder, which stays independent), no: install each Marketplace plugin **once in Primary Antigravity 2.0** instead of clicking Install in multiple windows. Because CoGravity links `.gemini\config\plugins` (and `.gemini\config\skills`) via NTFS junctions, installing a plugin once makes its files immediately available across Primary and all shared Spaces, while plugin OAuth sign-ins (`plugin_data` and MCP tokens) remain isolated per Space (just sign in under **Skills & Customizations -> Installed -> Plugins** in each window that uses it). Antigravity 2.0 stores the plugin files in the shared `plugins\<name>` folder and writes the Marketplace catalog receipt (`installedFrom`) only to the installing window's `config.json`; CoGravity automatically pools and backfills those receipts across shared Spaces on launch while keeping Primary strictly read-only, so installing once in Primary keeps the Marketplace `Installed` badge, `<plugin-card>` sign-in prompts, and auto-updates aligned everywhere (if you installed a plugin inside a Space first, Primary still loads it under **Installed -> Plugins**, or you can uninstall once in that Space and install once in Primary).
- **Are Git, GitHub CLI (`gh`), and CodeRabbit CLI shared across Spaces, and why can `gh auth status` (`The token in keyring is invalid`) or WebSocket CLIs (`403 WebSocket upgrades are not allowed`) fail inside Antigravity 2.0 on Windows?**  
  Yes, `git`, `gh`, and `%LOCALAPPDATA%` CLIs (such as `coderabbit.exe`) remain shared across all Spaces (`GIT_CONFIG_GLOBAL`, `%APPDATA%\GitHub CLI`, `%LOCALAPPDATA%`, and Windows Credential Manager stay intact while only Google Antigravity OAuth is isolated), so `git push` and `git pull` work out of the box. On Windows Antigravity 2.0 (`v2.38.0+`), Antigravity injects a local Layer-7 proxy (`127.0.0.1:<port>`, `CN=antigravity CA`) whenever **Terminal Sandbox** is on, or even in **Turbo** mode whenever an enabled plugin has an `auth.json` without a `"clis"` list (specifically **Scientific Literature** / `scientific-literature`, even when unconnected; Google Workspace plugins such as `gmail`, `gdrive`, `gdocs`, and `gslides` declare `"clis"` and do not trigger it). That proxy makes Go `gh.exe` fail TLS (`x509`, misreported as `"The token in keyring is invalid"`), causes Windows Schannel `curl.exe` to exit `60`, and blocks WebSocket upgrades (`403`, causing `coderabbit.exe v0.9.1+` `con_err: webSocket connection failed`). In **Turbo** mode, disabling **Scientific Literature** and every other enabled plugin whose `auth.json` omits `"clis"` under **Skills & Customizations -> Installed -> Plugins** removes `HTTPS_PROXY` live with zero restart so `gh.exe`, `curl.exe`, and `coderabbit.exe` all connect natively (disable them in existing Spaces too; newly created Spaces inherit your Primary plugin state automatically). Whenever Terminal Sandbox or any such plugin must stay enabled, copy the optional [**`extras/windows-github-bridge`**](extras/windows-github-bridge) plugin from a host PowerShell session (outside an isolated Space) into `%USERPROFILE%\.gemini\config\plugins\windows-github-bridge\` once (shared automatically across Spaces with an active shared `plugins` junction; copy it separately into independent Spaces with sharing disabled or a preserved local `plugins` folder) so agents call `https://api.github.com` via in-memory `gh auth token` + PowerShell `Invoke-RestMethod` without false re-login prompts.
- **What happens when Google updates Antigravity 2.0?**  
  Only **Primary Antigravity 2.0** checks for updates and shows **Restart to Update** automatically (CoGravity sets `autoCheckForUpdates: "false"` in secondary Spaces so parallel background downloads into `%LOCALAPPDATA%\antigravity-updater\` never collide; if you manually trigger an update check inside a Space first, that first click only checks/fetches the update without closing any window). Because Primary and all Spaces share the same `%LOCALAPPDATA%\Programs\Antigravity\Antigravity.exe` installation, clicking **Restart to Update** in Primary immediately closes **only Primary** at first while other open Space windows stay visibly open for ~10 to 12 seconds, after which Google's NSIS installer runs PowerShell `Stop-Process` (`TerminateProcess`) in the background to abruptly force-kill any remaining `Antigravity.exe` and `language_server.exe` processes before replacing the binaries and relaunching Primary (leaving every Space's Google sign-in, projects, chat history, and `Antigravity (<Name>).lnk` shortcuts untouched). **Recommended habit:** let active agent turns finish and manually close your open Space windows **before** clicking **Restart to Update** in Primary so every Space exits gracefully instead of being force-killed mid-turn by the NSIS installer (if the installer briefly pauses with a **Retry** dialog while a busy `language_server.exe` releases a file lock, wait 2 to 3 seconds and click **Retry**, never **Abort**). When you reopen your Spaces from their Desktop shortcuts afterward, CoGravity detects the new `Antigravity.exe` binary/version fingerprint and automatically heals stale crash locks, clears outdated caches, and refreshes each Space's badged `.ico`.
- **Can I move or copy my `CoGravity-Portable` folder to another drive later?**  
  Yes. Keep `portable.flag` beside `CoGravity.exe`, and CoGravity automatically re-anchors `Spaces\` to `<portable-folder>\Spaces` while keeping `WebView2\` inside the portable folder.
- **What happens to my shared Skills, Plugins, or `Documents` when I delete a Space?**  
  They stay 100% untouched. CoGravity unlinks all NTFS junctions first before deleting the Space folder.
- **Does CoGravity guarantee my Google account cannot be flagged or restricted?**  
  No. Architecturally, CoGravity launches Google's unmodified official `Antigravity.exe` with official Google browser OAuth and zero proxies, token harvesting, or quota pooling; it does not modify Google software or intercept traffic. However, Google LLC has sole discretion to interpret and enforce its Terms of Service, CoGravity makes no legal representation regarding compliance, abuse (such as free-tier quota farming or multi-user account sharing) is strictly forbidden, and you use CoGravity entirely at your own risk; see [**Fair Use Policy, Risks & Legal Disclaimer**](#fair-use-policy-risks--legal-disclaimer).

---

## Build Locally on Windows

Prerequisites: [Rust](https://rustup.rs/) (MSVC toolchain) and [Node.js 26.15.1 LTS](https://nodejs.org/) recommended (`22.18.0+` minimum).

```powershell
# 1. Run full workspace Rust unit tests (cogravity-core + cogravity-app)
cargo test --workspace

# 2. Verify zero Clippy and Rustdoc warnings across the workspace
cargo clippy --workspace --all-targets -- -D warnings
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --no-deps --workspace

# 3. Install frontend dependencies, run cross-stack contract tests, and build installers
Set-Location crates\cogravity-app
npm ci
npm test
npx tauri build
```

Built artifacts appear in:
- `target\release\CoGravity.exe`
- `target\release\bundle\nsis\` (Windows `.exe` setup installer)
- `target\release\bundle\msi\` (Windows `.msi` installer)

---

## Support CoGravity

<div align="center">
  <p>
    <a href="https://github.com/keithligh/CoGravity"><img src="https://img.shields.io/github/stars/keithligh/CoGravity?style=for-the-badge&logo=github&logoColor=fbbf24&label=%E2%98%85%20Star%20CoGravity%20on%20GitHub&color=d97706&labelColor=18181b" alt="Star CoGravity on GitHub" /></a>
  </p>
  <p>
    <strong>CoGravity is 100% free and open source, with zero paywalls and zero telemetry.</strong><br />
    If it helps you stay in flow across your parallel Antigravity 2.0 workspaces, click <a href="https://github.com/keithligh/CoGravity"><strong>★ Star</strong></a> on GitHub and share it with fellow Vibe Coders.
  </p>
</div>

---

## Project Documents

- [**繁體中文說明 (README.zh-TW.md)**](README.zh-TW.md) · [**简体中文说明 (README.zh-CN.md)**](README.zh-CN.md): Traditional Chinese and Simplified Chinese translations of this README (English `README.md` is primary)
- [**Windows GitHub CLI Bridge Plugin (extras/windows-github-bridge)**](extras/windows-github-bridge): Optional Antigravity 2.0 plugin preventing false `"The token in keyring is invalid"` stops on Windows across Primary and all CoGravity Spaces
- [**TERMS_AND_DISCLAIMER.txt**](TERMS_AND_DISCLAIMER.txt): Canonical plain-text Terms of Use, Fair Use Policy, Risk Disclosure, Legal Disclaimer & MIT License (bundled in installers and Portable ZIP)
- [**SECURITY.md**](SECURITY.md): Privacy model, credential isolation guarantees, and vulnerability reporting
- [**CONTRIBUTING.md**](CONTRIBUTING.md): Product philosophy, workspace architecture, and contributor checklist
- [**CHANGELOG.md**](CHANGELOG.md): Full version history and release highlights
- [**docs/SYSTEM_KNOWLEDGE.md**](docs/SYSTEM_KNOWLEDGE.md): Empirical Windows & Antigravity 2.0 platform truths encoded in the codebase
- [**LICENSE**](LICENSE): MIT License with Original Creator Attribution to **Keith Li** ([LinkedIn](https://www.linkedin.com/in/keithlihk/) · [keithli.com](https://keithli.com); source code use must retain creator attribution)

---

<p align="center">
  <em>Created by <a href="https://www.linkedin.com/in/keithlihk/">Keith Li</a> (<a href="https://keithli.com">keithli.com</a>). CoGravity is an independent open-source utility provided "AS IS" without warranty under the <a href="LICENSE">MIT License with Original Creator Attribution</a> (which governs CoGravity's code only and grants no rights under third-party terms). Strictly not affiliated with or endorsed by Google LLC; users assume all risk and are solely responsible for complying with Google's Terms of Service.</em>
</p>
