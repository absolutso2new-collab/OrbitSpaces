# Windows GitHub CLI Bridge (Optional Antigravity 2.0 Plugin)

Optional local Antigravity 2.0 plugin bundled with [CoGravity](../../README.md) that prevents false `"The token in keyring is invalid"` stops on Windows across your Primary Antigravity 2.0 installation and all shared CoGravity Spaces.

## Why This Happens on Windows

CoGravity preserves your host `APPDATA`, `LOCALAPPDATA`, `.gitconfig` (`GIT_CONFIG_GLOBAL`), and Windows Credential Manager entries (`git:https://github.com` and `gh:github.com:<user>`), so your `git` and `gh` sign-ins are shared across Spaces.

However, inside Antigravity 2.0 (`v2.38.0+`) on Windows, the agent command runner injects a local Layer-7 proxy (`127.0.0.1:<port>`, signed by `CN=antigravity CA`, passed via `SSL_CERT_FILE`, `GIT_SSL_CAINFO`, and `CURL_CA_BUNDLE`) in two situations: when **Terminal Sandbox** is enabled, or even in **Turbo** mode whenever an enabled plugin has an `auth.json` manifest omitting `"clis"` (such as **Scientific Literature** / `scientific-literature`, even with zero API keys connected):

- `git` honors `GIT_SSL_CAINFO` and authenticates via Git Credential Manager (`git push`, `git pull`, `git fetch`, and `git ls-remote` work natively).
- `gh.exe` (Go on Windows) ignores `SSL_CERT_FILE` and fails TLS with `x509: certificate signed by unknown authority`, which `gh auth status` misleadingly prints as `"The token in keyring is invalid."`
- Windows Schannel `curl.exe` (`System32` and `Git\mingw64\bin`) fails with `exit 60 (SEC_E_UNTRUSTED_ROOT)`.
- WebSocket-based CLIs (such as `coderabbit.exe v0.9.1+` `review` and `google-colab-cli`) fail with `HTTP/1.1 403 Forbidden: WebSocket upgrades are not allowed`.
- `gh auth token` reads your valid Windows Credential Manager token locally with zero network call, and Windows PowerShell `Invoke-RestMethod` / `Invoke-WebRequest -UseBasicParsing` authenticates cleanly against `https://api.github.com`.

## Tip: Native Direct Mode in Turbo (No Proxy)

If you run Antigravity 2.0 in **Turbo** mode (`Terminal Sandbox` off) and do not need **Scientific Literature** or any other plugin whose `auth.json` lacks `"clis"`, disabling **Scientific Literature** and every other enabled plugin whose `auth.json` omits `"clis"` under **Skills & Customizations -> Installed -> Plugins** removes `HTTPS_PROXY` live with zero restart (Google Workspace plugins such as `gmail`, `gdrive`, `gdocs`, and `gslides` declare `"clis"` and can stay enabled). Once `HTTPS_PROXY` is unset, `gh.exe`, `curl.exe`, and WebSocket CLIs like `coderabbit.exe` all connect directly. Keeping `windows-github-bridge` installed still protects you automatically whenever Terminal Sandbox or any `"clis"`-less plugin must stay enabled.

## 1-Step Installation

Run this idempotent PowerShell snippet from a **regular host Windows PowerShell session** (outside an isolated CoGravity Space, because inside a Space `$env:USERPROFILE` resolves to `<space>\home`) at the CoGravity repository root once to install or update the plugin inside your global Antigravity plugins directory:

```powershell
$dest = "$env:USERPROFILE\.gemini\config\plugins\windows-github-bridge"
New-Item -ItemType Directory -Force -Path $dest | Out-Null
Copy-Item -Path 'extras\windows-github-bridge\*' -Destination $dest -Recurse -Force
```

Antigravity 2.0 discovers and enables plugins under `%USERPROFILE%\.gemini\config\plugins\` automatically from the next turn (no restart required). Every CoGravity Space with **Share my installed skills, plugins & presets** enabled and an active NTFS junction links `%USERPROFILE%\.gemini\config\plugins` automatically (if a Space was created before that folder existed on your host and does not already have a local `plugins` folder, it picks up the junction on its next launch). For independent Spaces (sharing disabled or a preserved local `plugins` folder), copy `extras\windows-github-bridge\*` into `<space>\home\.gemini\config\plugins\windows-github-bridge\` separately.
