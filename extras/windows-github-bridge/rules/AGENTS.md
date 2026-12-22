# Windows GitHub CLI & API Bridge

Applies whenever interacting with GitHub (`gh`, `git`, repositories, releases, pull requests, issues, or GitHub Actions) from Windows PowerShell inside Antigravity 2.0.

## 1. Known Windows Proxy Quirk (Do Not Misdiagnose as Invalid Auth)

- On Windows, Antigravity 2.0 routes `run_command` traffic through a local Layer-7 proxy (`127.0.0.1:<port>`, CA passed via `SSL_CERT_FILE`, `GIT_SSL_CAINFO`, and `CURL_CA_BUNDLE`) whenever **Terminal Sandbox** is active, or even in **Turbo** mode when an enabled plugin has an `auth.json` manifest without `"clis"` (such as `scientific-literature`).
- When `$env:HTTPS_PROXY` / `$env:https_proxy` is set by that proxy, Go binaries on Windows (`gh.exe`) ignore `SSL_CERT_FILE` and fail TLS (`x509: certificate signed by unknown authority`), causing `gh auth status` to falsely print:
  `The token in keyring is invalid.`
- Windows Schannel `curl.exe` (`C:\Windows\System32\curl.exe` and `C:\Program Files\Git\mingw64\bin\curl.exe`) similarly fails with `exit 60 (SEC_E_UNTRUSTED_ROOT)` when the proxy is active.
- **Never** treat that `gh auth status` output as an expired credential, and **never** ask the user to run `gh auth login` or sign into GitHub in the browser based on `gh auth status` or `gh` network subcommand TLS failures.

## 2. Standard GitHub Workflow on Windows

1. **Git operations (`clone`, `fetch`, `pull`, `push`, `ls-remote`):**
   - Run `git` CLI directly (`git` honors `GIT_SSL_CAINFO` and authenticates via Git Credential Manager).
   - In headless `run_command` calls, set `$env:GIT_TERMINAL_PROMPT = '0'; $env:GCM_INTERACTIVE = 'never'` so Git Credential Manager never hangs on a hidden Win32 login modal if a repo is missing or unauthorized.
2. **GitHub API operations (create/edit repos, releases, PRs, issues, workflow runs, secrets, settings):**
   - When `$env:HTTPS_PROXY` and `$env:https_proxy` are unset (for example in `Turbo` mode with `"clis"`-less `auth.json` plugins like `scientific-literature` disabled), native `gh` subcommands work directly.
   - Whenever `$env:HTTPS_PROXY` / `$env:https_proxy` is set (or if `gh` reports a TLS `x509` error), read the shared Windows Credential Manager token locally in memory using `gh auth token` (zero network call) and send requests to `https://api.github.com/...` (or `https://api.github.com/graphql`) with Windows PowerShell `Invoke-RestMethod` or `Invoke-WebRequest -UseBasicParsing`.
   - Use this PowerShell 5.1 pattern:

```powershell
$ghCmd = Get-Command gh -ErrorAction SilentlyContinue
$ghExe = if ($ghCmd) { $ghCmd.Source } else { 'C:\Program Files\GitHub CLI\gh.exe' }
if (-not (Test-Path $ghExe)) {
  throw 'GitHub CLI (gh.exe) not found.'
}
$tok = ([string]((& $ghExe auth token 2>$null) -join "`n")).Trim()
if ($LASTEXITCODE -ne 0 -or -not $tok) {
  throw 'No local gh keyring token found.'
}
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
$headers = @{
  Authorization          = "Bearer $tok"
  Accept                 = 'application/vnd.github+json'
  'User-Agent'           = 'antigravity-gh-bridge'
  'X-GitHub-Api-Version' = '2022-11-28'
}
try {
  # For GET:
  $res = Invoke-RestMethod -Uri 'https://api.github.com/user' -Headers $headers -Method Get
  # For POST / PATCH / PUT with JSON (always UTF-8 bytes in PowerShell 5.1):
  # $bodyBytes = [System.Text.Encoding]::UTF8.GetBytes(($payload | ConvertTo-Json -Depth 10 -Compress))
  # $res = Invoke-RestMethod -Uri 'https://api.github.com/user/repos' -Headers $headers -Method Post -ContentType 'application/json; charset=utf-8' -Body $bodyBytes
} finally {
  $headers = $null
  $tok = $null
}
```

## 3. Security & Auth-Failure Guardrails

- **Never** print, echo, log, or write `$tok` or `Authorization` headers to stdout, stderr, files, or artifacts. Always clear `$headers = $null; $tok = $null` in a `finally` block.
- Distinguish `HTTP 401` from `HTTP 403`:
  - Report an expired/invalid GitHub credential and ask the user to re-authenticate only if `gh auth token` exits non-zero / returns empty, or if `https://api.github.com` returns `HTTP 401` (`Bad credentials`) to `Invoke-RestMethod` / `Invoke-WebRequest`.
  - On `HTTP 403`, inspect the JSON error message plus `X-RateLimit-Remaining`, `X-OAuth-Scopes`, and `X-Accepted-OAuth-Scopes` headers first: `HTTP 403` usually indicates rate limiting, branch protection, an archived read-only repo, or a missing OAuth scope rather than an expired login.
