//! Global upstream HTTP/SOCKS5 proxy config and lightweight detached loopback forwarder.
//!
//! Spawns `CoGravity.exe --proxy-daemon` on demand (no Tauri/WebView2) so Desktop/Start Menu
//! shortcuts keep working even when the CoGravity GUI is closed. The forwarder listens on
//! `127.0.0.1:<port>` without auth and injects upstream Basic Auth / SOCKS5 auth transparently,
//! avoiding Chromium/Electron proxy password prompts and credential leakage in CLI args.

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};

use crate::config::{app_data_dir, load_settings, settings_path, AppSettings};
use crate::{atomic_write_str, CoGravityError};

pub const PROXY_DAEMON_ARG: &str = "--proxy-daemon";
pub const DEFAULT_LOCAL_PROXY_PORT: u16 = 18089;
pub const NO_PROXY_VALUE: &str = "localhost,127.0.0.1,::1";
pub const PROXY_BYPASS_LIST: &str = "<local>;localhost;127.0.0.1;::1";

pub const GOOGLE_AI_NODES: &[&str] = &[
    "https://oauth2.googleapis.com",
    "https://cloudaicompanion.googleapis.com",
    "https://aicode.googleapis.com",
    "https://generativelanguage.googleapis.com",
    "https://daily-cloudcode-pa.googleapis.com",
];

pub const HARDENED_CHROMIUM_ARGS: &[&str] = &[
    "--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1",
    "--disable-quic",
    "--disable-features=DnsOverHttps,WebRtcHideLocalIpsWithMdns,Ipv6Probing",
    "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
    "--webrtc-ip-handling-policy=disable_non_proxied_udp",
    "--lang=en-US",
    "--accept-lang=en-US,en",
    "--disable-breakpad",
    "--disable-crash-reporter",
    "--no-pings",
];

const DAEMON_STATE_FILE: &str = "proxy-daemon.json";
const LAST_CHECK_FILE: &str = "last-proxy-check.txt";
const HEALTH_PATH: &str = "/__cogravity_proxy_health";
const SHUTDOWN_PATH: &str = "/__cogravity_proxy_shutdown";
const HEALTH_MARKER: &str = "cogravity-proxy-ok:";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeCheckResult {
    pub url: String,
    pub ok: bool,
    pub status_code: u16,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyCheckReport {
    pub external_ip: Option<String>,
    pub google_204_status: u16,
    pub spam_blocked: bool,
    pub passed: usize,
    pub total: usize,
    pub latency_ms: u64,
    pub nodes: Vec<NodeCheckResult>,
}

impl ProxyCheckReport {
    pub fn format_summary(&self) -> String {
        let mut out = String::new();
        match self.external_ip.as_deref() {
            Some(ip) if !ip.is_empty() => out.push_str(&format!("IP: {ip} ({} ms)\n", self.latency_ms)),
            _ => out.push_str(&format!("IP: unavailable ({} ms)\n", self.latency_ms)),
        }
        if self.spam_blocked {
            out.push_str("Google 204: 429 / captcha block detected\n");
        }
        out.push_str(&format!("Google AI nodes: {}/{}\n", self.passed, self.total));
        for node in &self.nodes {
            let short = node.url.strip_prefix("https://").unwrap_or(&node.url);
            if node.ok {
                out.push_str(&format!("  [OK] {short} (HTTP {})\n", node.status_code));
            } else if let Some(ref err) = node.error {
                out.push_str(&format!("  [FAIL] {short} ({err})\n"));
            } else {
                out.push_str(&format!("  [FAIL] {short} (HTTP {})\n", node.status_code));
            }
        }
        out
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DaemonState {
    port: u16,
    pid: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UpstreamScheme {
    Http,
    Socks5,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UpstreamProxy {
    scheme: UpstreamScheme,
    host: String,
    port: u16,
    username: Option<String>,
    password: Option<String>,
}

impl UpstreamProxy {
    fn parse(raw: &str) -> Result<Self, CoGravityError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(CoGravityError::Process("Proxy URL cannot be empty.".to_string()));
        }

        let (scheme, rest) = if let Some((s, r)) = trimmed.split_once("://") {
            let scheme = match s.to_ascii_lowercase().as_str() {
                "http" | "https" => UpstreamScheme::Http,
                "socks5" | "socks5h" => UpstreamScheme::Socks5,
                other => {
                    return Err(CoGravityError::Process(format!(
                        "Unsupported proxy scheme '{other}'. Use http:// or socks5://."
                    )));
                }
            };
            (scheme, r)
        } else {
            (UpstreamScheme::Http, trimmed)
        };

        let authority = rest.split('/').next().unwrap_or(rest).trim();
        let (creds, hostport) = match authority.rsplit_once('@') {
            Some((c, h)) => (Some(c), h),
            None => (None, authority),
        };

        let (host, port_str) = if let Some(after_bracket) = hostport.strip_prefix('[') {
            let (h, p) = after_bracket.split_once("]:").ok_or_else(|| {
                CoGravityError::Process("Proxy URL must include a port (e.g. host:8000).".to_string())
            })?;
            (h.to_string(), p)
        } else {
            let (h, p) = hostport.rsplit_once(':').ok_or_else(|| {
                CoGravityError::Process("Proxy URL must include a port (e.g. host:8000).".to_string())
            })?;
            (h.to_string(), p)
        };

        let host = host.trim().to_string();
        if host.is_empty() {
            return Err(CoGravityError::Process("Proxy host cannot be empty.".to_string()));
        }
        let port: u16 = port_str.trim().parse().map_err(|_| {
            CoGravityError::Process(format!("Invalid proxy port '{port_str}'."))
        })?;
        if port == 0 {
            return Err(CoGravityError::Process("Proxy port must be between 1 and 65535.".to_string()));
        }

        let (username, password) = match creds {
            Some(c) => match c.split_once(':') {
                Some((u, p)) => (Some(percent_decode(u)), Some(percent_decode(p))),
                None => (Some(percent_decode(c)), Some(String::new())),
            },
            None => (None, None),
        };

        Ok(Self {
            scheme,
            host,
            port,
            username,
            password,
        })
    }

    fn basic_auth_header(&self) -> Option<String> {
        let user = self.username.as_deref()?;
        let pass = self.password.as_deref().unwrap_or("");
        Some(format!("Basic {}", base64_encode(format!("{user}:{pass}").as_bytes())))
    }

    fn connect(&self) -> io::Result<TcpStream> {
        let addr_str = if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        };
        let addr = addr_str
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Upstream proxy host not resolved"))?;
        let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(12))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(60)));
        let _ = stream.set_nodelay(true);
        Ok(stream)
    }
}

pub fn validate_proxy_config(cfg: &ProxyConfig) -> Result<(), CoGravityError> {
    if cfg.enabled {
        let _ = UpstreamProxy::parse(&cfg.url)?;
    } else if !cfg.url.trim().is_empty() {
        let _ = UpstreamProxy::parse(&cfg.url)?;
    }
    Ok(())
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub(crate) fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 0x3f) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 0x3f) as usize] as char } else { '=' });
    }
    out
}

fn daemon_state_path() -> Result<PathBuf, CoGravityError> {
    Ok(app_data_dir()?.join(DAEMON_STATE_FILE))
}

fn read_daemon_state() -> Option<DaemonState> {
    let raw = fs::read_to_string(daemon_state_path().ok()?).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_daemon_state(state: &DaemonState) {
    if let Ok(path) = daemon_state_path() {
        if let Ok(json) = serde_json::to_string_pretty(state) {
            let _ = atomic_write_str(&path, &json);
        }
    }
}

fn probe_daemon_health(port: u16) -> bool {
    let addr = ([127, 0, 0, 1], port).into();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(200)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
    if stream
        .write_all(format!("GET {HEALTH_PATH} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").as_bytes())
        .is_err()
    {
        return false;
    }
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    resp.contains(HEALTH_MARKER)
}

fn find_running_daemon_port() -> Option<u16> {
    if let Some(state) = read_daemon_state() {
        if probe_daemon_health(state.port) {
            return Some(state.port);
        }
    }
    if probe_daemon_health(DEFAULT_LOCAL_PROXY_PORT) {
        return Some(DEFAULT_LOCAL_PROXY_PORT);
    }
    None
}

pub fn stop_proxy_daemon_if_running() {
    let Some(port) = find_running_daemon_port() else {
        return;
    };
    let addr = ([127, 0, 0, 1], port).into();
    if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(300)) {
        let _ = stream.write_all(
            format!("GET {SHUTDOWN_PATH} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        );
    }
    if let Ok(path) = daemon_state_path() {
        let _ = fs::remove_file(path);
    }
}

/// Ensures the detached local proxy forwarder daemon is running when `settings.global_proxy.enabled`
/// is true. Returns `Some("http://127.0.0.1:<port>")` when active, or `None` when disabled.
pub fn ensure_proxy_daemon(settings: &AppSettings) -> Result<Option<String>, CoGravityError> {
    if !settings.global_proxy.enabled {
        return Ok(None);
    }
    let _ = UpstreamProxy::parse(&settings.global_proxy.url)?;

    if let Some(port) = find_running_daemon_port() {
        return Ok(Some(format!("http://127.0.0.1:{port}")));
    }

    let exe = env::current_exe().map_err(|e| {
        CoGravityError::Process(format!("Could not locate CoGravity.exe for proxy daemon: {e}"))
    })?;

    let mut cmd = Command::new(&exe);
    cmd.arg(PROXY_DAEMON_ARG)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW (0x0800_0000) | CREATE_NEW_PROCESS_GROUP (0x200) | DETACHED_PROCESS (0x8)
        cmd.creation_flags(crate::CREATE_NO_WINDOW | 0x0000_0200 | 0x0000_0008);
    }

    cmd.spawn().map_err(|e| {
        CoGravityError::Process(format!("Failed to start local proxy daemon: {e}"))
    })?;

    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if let Some(port) = find_running_daemon_port() {
            return Ok(Some(format!("http://127.0.0.1:{port}")));
        }
        thread::sleep(Duration::from_millis(50));
    }

    Err(CoGravityError::Process(
        "Local proxy daemon did not become ready in time.".to_string(),
    ))
}

pub fn apply_proxy_env_to_command(cmd: &mut Command, local_proxy_url: &str) {
    cmd.env("HTTP_PROXY", local_proxy_url)
        .env("HTTPS_PROXY", local_proxy_url)
        .env("ALL_PROXY", local_proxy_url)
        .env("http_proxy", local_proxy_url)
        .env("https_proxy", local_proxy_url)
        .env("all_proxy", local_proxy_url)
        .env("AG_LS_PROXY", local_proxy_url)
        .env("NO_PROXY", NO_PROXY_VALUE)
        .env("no_proxy", NO_PROXY_VALUE);
}

pub fn apply_proxy_env_to_current_process(local_proxy_url: &str) {
    env::set_var("HTTP_PROXY", local_proxy_url);
    env::set_var("HTTPS_PROXY", local_proxy_url);
    env::set_var("ALL_PROXY", local_proxy_url);
    env::set_var("http_proxy", local_proxy_url);
    env::set_var("https_proxy", local_proxy_url);
    env::set_var("all_proxy", local_proxy_url);
    env::set_var("AG_LS_PROXY", local_proxy_url);
    env::set_var("NO_PROXY", NO_PROXY_VALUE);
    env::set_var("no_proxy", NO_PROXY_VALUE);
}

fn curl_binary_path() -> PathBuf {
    #[cfg(windows)]
    {
        let sys_curl = PathBuf::from(r"C:\Windows\System32\curl.exe");
        if sys_curl.is_file() {
            return sys_curl;
        }
    }
    PathBuf::from("curl")
}

fn curl_probe_status(proxy_url: &str, url: &str) -> (u16, String, Option<String>) {
    let mut cmd = Command::new(curl_binary_path());
    cmd.args([
        "-sS",
        "-L",
        "--ssl-no-revoke",
        "-m",
        "6",
        "-x",
        proxy_url,
        "-o",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        "-w",
        "%{http_code} %{url_effective}",
        url,
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(crate::CREATE_NO_WINDOW);
    }

    match cmd.output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let mut parts = stdout.splitn(2, ' ');
            let code: u16 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let effective_url = parts.next().unwrap_or("").to_string();
            if out.status.success() || code > 0 {
                (code, effective_url, None)
            } else {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                (0, effective_url, Some(if err.is_empty() { "connection failed".to_string() } else { err }))
            }
        }
        Err(e) => (0, String::new(), Some(e.to_string())),
    }
}

fn curl_fetch_ip(proxy_url: &str) -> Option<String> {
    let mut cmd = Command::new(curl_binary_path());
    cmd.args(["-sS", "-m", "6", "-x", proxy_url, "https://api.ipify.org"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(crate::CREATE_NO_WINDOW);
    }

    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!ip.is_empty() && ip.len() <= 64).then_some(ip)
}

/// Checks external IP, `google.com/generate_204`, and all 5 Google AI nodes in parallel
/// through `local_proxy_url`, matching Antigravity Gateway's node verification.
pub fn check_proxy_nodes(local_proxy_url: &str) -> ProxyCheckReport {
    let start = Instant::now();
    let proxy_ip = local_proxy_url.to_string();
    let ip_handle = thread::spawn(move || curl_fetch_ip(&proxy_ip));

    let proxy_204 = local_proxy_url.to_string();
    let g204_handle = thread::spawn(move || {
        curl_probe_status(&proxy_204, "https://www.google.com/generate_204")
    });

    let node_handles: Vec<_> = GOOGLE_AI_NODES
        .iter()
        .map(|&url| {
            let p = local_proxy_url.to_string();
            let u = url.to_string();
            thread::spawn(move || {
                let (code, _, err) = curl_probe_status(&p, &u);
                let ok = (100..500).contains(&code) && code != 429;
                NodeCheckResult {
                    url: u,
                    ok,
                    status_code: code,
                    error: err,
                }
            })
        })
        .collect();

    let external_ip = ip_handle.join().ok().flatten();
    let (google_204_status, effective_204, _) = g204_handle.join().unwrap_or((0, String::new(), None));
    let spam_blocked = google_204_status == 429 || effective_204.contains("sorry");

    let nodes: Vec<NodeCheckResult> = node_handles
        .into_iter()
        .filter_map(|h| h.join().ok())
        .collect();
    let passed = nodes.iter().filter(|n| n.ok).count();
    let total = nodes.len();
    let latency_ms = start.elapsed().as_millis() as u64;

    let report = ProxyCheckReport {
        external_ip,
        google_204_status,
        spam_blocked,
        passed,
        total,
        latency_ms,
        nodes,
    };

    if let Ok(dir) = app_data_dir() {
        let _ = atomic_write_str(&dir.join(LAST_CHECK_FILE), &report.format_summary());
    }

    report
}

/// Shows a native Windows check dialog on shortcut launch:
/// - Blocks launch when 0 nodes respond or Google returns 429/captcha (prevents IP leaks).
/// - Prompts Yes/No on partial node availability.
/// - Shows a 2-second auto-closing summary when all 5 nodes respond.
pub fn confirm_proxy_check_for_launch(space_label: &str, report: &ProxyCheckReport) -> bool {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        #[link(name = "user32")]
        extern "system" {
            fn MessageBoxW(hwnd: *mut core::ffi::c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
            fn MessageBoxTimeoutW(
                hwnd: *mut core::ffi::c_void,
                text: *const u16,
                caption: *const u16,
                utype: u32,
                w_language_id: u16,
                dw_milliseconds: u32,
            ) -> i32;
        }

        const MB_OK: u32 = 0x0;
        const MB_YESNO: u32 = 0x4;
        const MB_ICONERROR: u32 = 0x10;
        const MB_ICONWARNING: u32 = 0x30;
        const MB_ICONINFORMATION: u32 = 0x40;
        const IDYES: i32 = 6;

        let wide = |s: &str| -> Vec<u16> {
            OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
        };

        let title = wide(&format!("CoGravity Proxy Check - {space_label}"));
        let summary = report.format_summary();

        if report.spam_blocked || report.passed == 0 {
            let body = wide(&format!(
                "{summary}\nLaunch blocked to protect your IP.\nCheck your proxy in CoGravity Settings."
            ));
            unsafe {
                MessageBoxW(std::ptr::null_mut(), body.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR);
            }
            return false;
        }

        if report.passed < report.total {
            let body = wide(&format!(
                "{summary}\nNot all Google AI nodes responded. Launch {space_label} anyway?"
            ));
            let res = unsafe {
                MessageBoxW(std::ptr::null_mut(), body.as_ptr(), title.as_ptr(), MB_YESNO | MB_ICONWARNING)
            };
            return res == IDYES;
        }

        true
    }
    #[cfg(not(windows))]
    {
        let _ = space_label;
        !report.spam_blocked && report.passed > 0
    }
}

struct CachedUpstream {
    mtime: Option<SystemTime>,
    upstream: Option<UpstreamProxy>,
}

static UPSTREAM_CACHE: OnceLock<Mutex<CachedUpstream>> = OnceLock::new();

fn current_upstream() -> Option<UpstreamProxy> {
    let lock = UPSTREAM_CACHE.get_or_init(|| {
        Mutex::new(CachedUpstream {
            mtime: None,
            upstream: None,
        })
    });
    let path = settings_path().ok()?;
    let mtime = fs::metadata(&path).ok().and_then(|m| m.modified().ok());
    let mut cache = lock.lock().unwrap_or_else(|e| e.into_inner());
    if cache.mtime == mtime && cache.mtime.is_some() {
        return cache.upstream.clone();
    }
    let settings = load_settings().ok()?;
    let upstream = if settings.global_proxy.enabled {
        UpstreamProxy::parse(&settings.global_proxy.url).ok()
    } else {
        None
    };
    cache.mtime = mtime;
    cache.upstream = upstream.clone();
    upstream
}

/// Runs the blocking loopback HTTP proxy forwarder until shutdown is requested.
pub fn run_proxy_daemon() -> Result<(), CoGravityError> {
    if find_running_daemon_port().is_some() {
        return Ok(());
    }
    let listener = TcpListener::bind(("127.0.0.1", DEFAULT_LOCAL_PROXY_PORT))
        .or_else(|_| TcpListener::bind(("127.0.0.1", 0)))?;
    let port = listener.local_addr()?.port();
    write_daemon_state(&DaemonState {
        port,
        pid: std::process::id(),
    });

    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(60)));
        thread::spawn(move || {
            let _ = handle_client(stream);
        });
    }

    Ok(())
}

fn is_loopback_host(host: &str) -> bool {
    let h = host.trim().trim_matches(|c| c == '[' || c == ']').to_ascii_lowercase();
    h == "localhost" || h == "127.0.0.1" || h == "::1"
}

fn parse_host_port(authority: &str, default_port: u16) -> Option<(String, u16)> {
    let a = authority.trim();
    if let Some(after) = a.strip_prefix('[') {
        if let Some((h, rest)) = after.split_once(']') {
            let port = rest.strip_prefix(':').and_then(|p| p.parse().ok()).unwrap_or(default_port);
            return Some((h.to_string(), port));
        }
        return None;
    }
    if let Some((h, p)) = a.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return Some((h.to_string(), port));
        }
    }
    (!a.is_empty()).then(|| (a.to_string(), default_port))
}

fn connect_target_direct(host: &str, port: u16) -> io::Result<TcpStream> {
    let addr_str = if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    let addr = addr_str
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Target host not resolved"))?;
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(10))?;
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(60)));
    Ok(stream)
}

fn socks5_connect(upstream: &UpstreamProxy, host: &str, port: u16) -> io::Result<TcpStream> {
    let mut stream = upstream.connect()?;
    let use_auth = upstream.username.is_some();
    if use_auth {
        stream.write_all(&[0x05, 0x02, 0x00, 0x02])?;
    } else {
        stream.write_all(&[0x05, 0x01, 0x00])?;
    }
    let mut method_resp = [0u8; 2];
    stream.read_exact(&mut method_resp)?;
    if method_resp[0] != 0x05 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid SOCKS5 version"));
    }
    match method_resp[1] {
        0x00 => {}
        0x02 => {
            let user = upstream.username.as_deref().unwrap_or("").as_bytes();
            let pass = upstream.password.as_deref().unwrap_or("").as_bytes();
            if user.len() > 255 || pass.len() > 255 {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "SOCKS5 credentials too long"));
            }
            let mut auth_buf = Vec::with_capacity(3 + user.len() + pass.len());
            auth_buf.push(0x01);
            auth_buf.push(user.len() as u8);
            auth_buf.extend_from_slice(user);
            auth_buf.push(pass.len() as u8);
            auth_buf.extend_from_slice(pass);
            stream.write_all(&auth_buf)?;
            let mut auth_resp = [0u8; 2];
            stream.read_exact(&mut auth_resp)?;
            if auth_resp[1] != 0x00 {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "SOCKS5 auth failed"));
            }
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "SOCKS5 proxy rejected auth methods",
            ));
        }
    }

    let host_bytes = host.as_bytes();
    if host_bytes.len() > 255 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Hostname too long"));
    }
    let mut req = Vec::with_capacity(7 + host_bytes.len());
    req.extend_from_slice(&[0x05, 0x01, 0x00, 0x03, host_bytes.len() as u8]);
    req.extend_from_slice(host_bytes);
    req.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&req)?;

    let mut reply_hdr = [0u8; 4];
    stream.read_exact(&mut reply_hdr)?;
    if reply_hdr[0] != 0x05 || reply_hdr[1] != 0x00 {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            format!("SOCKS5 CONNECT failed with code {}", reply_hdr[1]),
        ));
    }
    match reply_hdr[3] {
        0x01 => {
            let mut skip = [0u8; 6];
            stream.read_exact(&mut skip)?;
        }
        0x03 => {
            let mut len = [0u8; 1];
            stream.read_exact(&mut len)?;
            let mut skip = vec![0u8; len[0] as usize + 2];
            stream.read_exact(&mut skip)?;
        }
        0x04 => {
            let mut skip = [0u8; 18];
            stream.read_exact(&mut skip)?;
        }
        _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid SOCKS5 ATYP")),
    }
    Ok(stream)
}

fn send_simple_response(stream: &mut TcpStream, status: &str, body: &str) -> io::Result<()> {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(resp.as_bytes())
}

fn read_http_head(reader: &mut BufReader<TcpStream>) -> io::Result<(String, Vec<String>)> {
    let mut request_line = String::new();
    let n = reader.read_line(&mut request_line)?;
    if n == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "empty request"));
    }
    let request_line = request_line.trim_end_matches(&['\r', '\n'][..]).to_string();
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        headers.push(line.trim_end_matches(&['\r', '\n'][..]).to_string());
    }
    Ok((request_line, headers))
}

fn relay_bidirectional(mut client: TcpStream, mut remote: TcpStream, client_prefix: &[u8]) -> io::Result<()> {
    if !client_prefix.is_empty() {
        remote.write_all(client_prefix)?;
    }
    let _ = client.set_read_timeout(None);
    let _ = client.set_write_timeout(None);
    let _ = remote.set_read_timeout(None);
    let _ = remote.set_write_timeout(None);

    let mut c_read = client.try_clone()?;
    let mut r_write = remote.try_clone()?;
    let t1 = thread::spawn(move || {
        let _ = io::copy(&mut c_read, &mut r_write);
        let _ = r_write.shutdown(Shutdown::Write);
    });

    let _ = io::copy(&mut remote, &mut client);
    let _ = client.shutdown(Shutdown::Write);
    let _ = t1.join();
    Ok(())
}

fn handle_client(stream: TcpStream) -> io::Result<()> {
    let mut reader = BufReader::new(stream);
    let (request_line, headers) = read_http_head(&mut reader)?;
    let buffered = reader.buffer().to_vec();
    let mut client = reader.into_inner();

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    let version = parts.next().unwrap_or("HTTP/1.1");

    if method.eq_ignore_ascii_case("GET") && target == HEALTH_PATH {
        let body = format!("{HEALTH_MARKER}{}", std::process::id());
        return send_simple_response(&mut client, "200 OK", &body);
    }
    if method.eq_ignore_ascii_case("GET") && target == SHUTDOWN_PATH {
        let _ = send_simple_response(&mut client, "200 OK", "shutting-down");
        if let Ok(path) = daemon_state_path() {
            let _ = fs::remove_file(path);
        }
        std::process::exit(0);
    }

    let Some(upstream) = current_upstream() else {
        return send_simple_response(&mut client, "503 Service Unavailable", "CoGravity proxy disabled");
    };

    if method.eq_ignore_ascii_case("CONNECT") {
        let Some((host, port)) = parse_host_port(target, 443) else {
            return send_simple_response(&mut client, "400 Bad Request", "Invalid CONNECT target");
        };
        if is_loopback_host(&host) {
            let remote = connect_target_direct(&host, port)?;
            client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
            return relay_bidirectional(client, remote, &buffered);
        }

        let remote = match upstream.scheme {
            UpstreamScheme::Socks5 => match socks5_connect(&upstream, &host, port) {
                Ok(s) => s,
                Err(e) => return send_simple_response(&mut client, "502 Bad Gateway", &e.to_string()),
            },
            UpstreamScheme::Http => {
                let mut u = match upstream.connect() {
                    Ok(s) => s,
                    Err(e) => return send_simple_response(&mut client, "502 Bad Gateway", &e.to_string()),
                };
                let mut req = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\nProxy-Connection: keep-alive\r\n");
                if let Some(auth) = upstream.basic_auth_header() {
                    req.push_str(&format!("Proxy-Authorization: {auth}\r\n"));
                }
                req.push_str("\r\n");
                u.write_all(req.as_bytes())?;

                let mut u_reader = BufReader::new(u);
                let mut status_line = String::new();
                if u_reader.read_line(&mut status_line)? == 0 {
                    return send_simple_response(&mut client, "502 Bad Gateway", "Upstream closed connection");
                }
                loop {
                    let mut hline = String::new();
                    let n = u_reader.read_line(&mut hline)?;
                    if n == 0 || hline == "\r\n" || hline == "\n" {
                        break;
                    }
                }
                if !status_line.contains(" 200") {
                    return send_simple_response(
                        &mut client,
                        "502 Bad Gateway",
                        &format!("Upstream rejected CONNECT: {}", status_line.trim()),
                    );
                }
                let u_buf = u_reader.buffer().to_vec();
                let u_inner = u_reader.into_inner();
                client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
                if !u_buf.is_empty() {
                    client.write_all(&u_buf)?;
                }
                return relay_bidirectional(client, u_inner, &buffered);
            }
        };

        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
        return relay_bidirectional(client, remote, &buffered);
    }

    // Standard HTTP proxy request (absolute-URI or origin-form)
    let (host, port, origin_path) = if let Some(after) = target.strip_prefix("http://") {
        let (auth, path) = match after.find('/') {
            Some(i) => (&after[..i], &after[i..]),
            None => (after, "/"),
        };
        let Some((h, p)) = parse_host_port(auth, 80) else {
            return send_simple_response(&mut client, "400 Bad Request", "Invalid URL host");
        };
        (h, p, path.to_string())
    } else {
        let host_hdr = headers
            .iter()
            .find_map(|h| h.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case("host")).map(|(_, v)| v.trim()))
            .unwrap_or("");
        let Some((h, p)) = parse_host_port(host_hdr, 80) else {
            return send_simple_response(&mut client, "400 Bad Request", "Missing Host header");
        };
        (h, p, target.to_string())
    };

    let use_direct = is_loopback_host(&host);
    if use_direct && port == DEFAULT_LOCAL_PROXY_PORT {
        let cc_host = "daily-cloudcode-pa.googleapis.com";
        let cc_port = 443;
        let remote = match upstream.scheme {
            UpstreamScheme::Socks5 => socks5_connect(&upstream, cc_host, cc_port)?,
            UpstreamScheme::Http => {
                let mut u = upstream.connect()?;
                let mut req = format!("CONNECT {cc_host}:{cc_port} HTTP/1.1\r\nHost: {cc_host}:{cc_port}\r\nProxy-Connection: keep-alive\r\n");
                if let Some(auth) = upstream.basic_auth_header() {
                    req.push_str(&format!("Proxy-Authorization: {auth}\r\n"));
                }
                req.push_str("\r\n");
                u.write_all(req.as_bytes())?;
                let mut u_reader = BufReader::new(u);
                let mut status_line = String::new();
                if u_reader.read_line(&mut status_line)? == 0 || !status_line.contains(" 200") {
                    return send_simple_response(&mut client, "502 Bad Gateway", "Upstream rejected CONNECT");
                }
                loop {
                    let mut hline = String::new();
                    let n = u_reader.read_line(&mut hline)?;
                    if n == 0 || hline == "\r\n" || hline == "\n" {
                        break;
                    }
                }
                u_reader.into_inner()
            }
        };
        return crate::mitm::handle_cloud_code_reverse_proxy(
            client,
            remote,
            method,
            &origin_path,
            version,
            &headers,
            &buffered,
        );
    }

    let mut remote = if use_direct {
        connect_target_direct(&host, port)?
    } else {
        match upstream.scheme {
            UpstreamScheme::Socks5 => socks5_connect(&upstream, &host, port)?,
            UpstreamScheme::Http => upstream.connect()?,
        }
    };

    let req_target = if use_direct || upstream.scheme == UpstreamScheme::Socks5 {
        origin_path
    } else if target.starts_with("http://") {
        target.to_string()
    } else {
        let host_part = if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
        format!("http://{host_part}{origin_path}")
    };

    let mut out = format!("{method} {req_target} {version}\r\n");
    for h in &headers {
        let key = h.split(':').next().unwrap_or("").trim().to_ascii_lowercase();
        if matches!(key.as_str(), "proxy-authorization" | "proxy-connection" | "connection") {
            continue;
        }
        out.push_str(h);
        out.push_str("\r\n");
    }
    if !use_direct && upstream.scheme == UpstreamScheme::Http {
        if let Some(auth) = upstream.basic_auth_header() {
            out.push_str(&format!("Proxy-Authorization: {auth}\r\n"));
        }
    }
    out.push_str("Connection: close\r\n\r\n");
    remote.write_all(out.as_bytes())?;
    relay_bidirectional(client, remote, &buffered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_http_and_socks5_upstream_urls() {
        let h = UpstreamProxy::parse("http://user:p%40ss@45.154.59.229:8000").expect("http");
        assert_eq!(h.scheme, UpstreamScheme::Http);
        assert_eq!(h.host, "45.154.59.229");
        assert_eq!(h.port, 8000);
        assert_eq!(h.username.as_deref(), Some("user"));
        assert_eq!(h.password.as_deref(), Some("p@ss"));
        assert_eq!(h.basic_auth_header().as_deref(), Some("Basic dXNlcjpwQHNz"));

        let s = UpstreamProxy::parse("socks5://VTRY6V:x1ufVq@45.154.59.229:8000").expect("socks5");
        assert_eq!(s.scheme, UpstreamScheme::Socks5);
        assert_eq!(s.host, "45.154.59.229");
        assert_eq!(s.port, 8000);
        assert_eq!(s.username.as_deref(), Some("VTRY6V"));
        assert_eq!(s.password.as_deref(), Some("x1ufVq"));

        assert!(UpstreamProxy::parse("ftp://1.2.3.4:21").is_err());
        assert!(UpstreamProxy::parse("http://no-port").is_err());
    }

    #[test]
    fn base64_encodes_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }
}
