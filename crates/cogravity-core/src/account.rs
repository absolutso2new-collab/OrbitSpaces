//! Read-only Google account email and token freshness detection for Antigravity 2.0.
//!
//! Inspects local metadata (`app_storage.json`, `google_accounts.json`, and Go
//! `StoredToken` JSON files under `.gemini/`) strictly read-only to surface which
//! Google email is signed into each Space (as well as the user's untouched Primary
//! Antigravity 2.0 installation) so CoGravity can warn about duplicate quota usage.
//! Uses a bounded `(len, mtime)` metadata fingerprint cache (with an automatic
//! unrefreshable JWT/RFC3339 expiry TTL) to avoid re-reading and re-parsing
//! unchanged files on steady-state dashboard polls.
//! Never sends network requests, decrypts OS keyrings, or transmits tokens.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::{BaseDirs, UserDirs};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Single Source of Truth for Antigravity 2.0 OAuth token filenames across detection and account reset.
pub(crate) const OAUTH_TOKEN_FILES: &[&str] = &[
    "jetski-standalone-oauth-token",
    "antigravity-oauth-token",
    "jetski-cli-oauth-token",
];

/// Additional Google account metadata files managed alongside OAuth tokens.
pub(crate) const AUTH_METADATA_FILES: &[&str] = &["google_accounts.json", "oauth_creds.json"];

/// Single Source of Truth for `.gemini` subdirectories where Antigravity 2.0 / `compositeTokenStorage`
/// may persist OAuth token files.
pub(crate) fn oauth_token_dirs(gemini_dir: &Path) -> [PathBuf; 4] {
    [
        gemini_dir.to_path_buf(),
        gemini_dir.join("antigravity"),
        gemini_dir.join("cache"),
        gemini_dir.join("antigravity").join("cache"),
    ]
}

/// Subdirectories where `google_accounts.json` / `oauth_creds.json` may reside.
pub(crate) fn auth_metadata_dirs(gemini_dir: &Path) -> [PathBuf; 2] {
    [gemini_dir.to_path_buf(), gemini_dir.join("antigravity")]
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedAccount {
    pub email: Option<String>,
    pub signed_in: bool,
    pub token_expired: bool,
}

#[derive(Debug, Default)]
struct TokenInspection {
    email: Option<String>,
    signed_in: bool,
    valid_or_refreshable: bool,
    has_refresh_token: bool,
    expired: bool,
    next_expiry_epoch_s: Option<i64>,
}

fn decode_b64_char(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'-' | b'+' => Some(62),
        b'_' | b'/' => Some(63),
        _ => None,
    }
}

/// Pure-Rust URL-safe Base64 decoder (zero external crate dependency) used strictly to inspect
/// JWT `email` and `exp` claims in read-only account detection.
fn decode_base64url(input: &str) -> Option<Vec<u8>> {
    let trimmed = input.trim().trim_end_matches('=');
    let mut vals = Vec::with_capacity(trimmed.len());
    for &b in trimmed.as_bytes() {
        vals.push(decode_b64_char(b)?);
    }

    let mut out = Vec::with_capacity((vals.len() * 3) / 4);
    let mut i = 0;
    while i < vals.len() {
        let rem = vals.len() - i;
        if rem == 1 {
            return None;
        }
        let a = vals[i];
        let b = vals[i + 1];
        out.push((a << 2) | (b >> 4));
        if rem >= 3 {
            let c = vals[i + 2];
            out.push((b << 4) | (c >> 2));
            if rem >= 4 {
                let d = vals[i + 3];
                out.push((c << 6) | d);
            }
        }
        i += 4;
    }
    Some(out)
}

fn extract_jwt_claims(raw_token: &str) -> Option<Value> {
    let payload_segment = raw_token.trim().split('.').nth(1)?;
    let bytes = decode_base64url(payload_segment)?;
    serde_json::from_slice(&bytes).ok()
}

fn now_epoch_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Pure-Rust RFC3339 timestamp parser (`YYYY-MM-DDTHH:MM:SS[.frac](Z|±HH:MM)`) returning
/// Unix epoch seconds via Howard Hinnant's civil-calendar formula (zero external crates).
fn parse_rfc3339_epoch_secs(input: &str) -> Option<i64> {
    let s = input.trim();
    let b = s.as_bytes();
    if b.len() < 20 {
        return None;
    }
    if b[4] != b'-'
        || b[7] != b'-'
        || !matches!(b[10], b'T' | b't' | b' ')
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }

    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let hour: u32 = s.get(11..13)?.parse().ok()?;
    let minute: u32 = s.get(14..16)?.parse().ok()?;
    let second: u32 = s.get(17..19)?.parse().ok()?;

    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour >= 24
        || minute >= 60
        || second > 60
    {
        return None;
    }

    let mut rest = s.get(19..)?;
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits = after_dot.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            return None;
        }
        rest = after_dot.get(digits..)?;
    }

    let offset_secs: i64 = if rest.eq_ignore_ascii_case("z") {
        0
    } else {
        let sign: i64 = match rest.as_bytes().first().copied()? {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        let tz = rest.get(1..)?;
        let (tz_h, tz_m): (i64, i64) = if tz.len() == 5 && tz.as_bytes()[2] == b':' {
            (tz.get(0..2)?.parse().ok()?, tz.get(3..5)?.parse().ok()?)
        } else if tz.len() == 4 {
            (tz.get(0..2)?.parse().ok()?, tz.get(2..4)?.parse().ok()?)
        } else {
            return None;
        };
        if tz_h >= 24 || tz_m >= 60 {
            return None;
        }
        sign * (tz_h * 3_600 + tz_m * 60)
    };

    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u32;
    let m_adj = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * m_adj + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + i64::from(doe) - 719_468;

    Some(
        days * 86_400
            + i64::from(hour) * 3_600
            + i64::from(minute) * 60
            + i64::from(second)
            - offset_secs,
    )
}

fn non_empty_str<'a>(map: &'a serde_json::Map<String, Value>, key: &str) -> Option<&'a str> {
    map.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn extract_email_from_jwt(raw: &str) -> Option<String> {
    extract_jwt_claims(raw)?
        .get("email")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

fn inspect_token_payload_at(raw: &str, now: i64) -> TokenInspection {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return TokenInspection::default();
    }

    let mut out = TokenInspection::default();

    // 1. Primary Antigravity 2.0 format: Go `StoredToken` JSON object
    // {"token": {"access_token": "...", "refresh_token": "...", "expiry": "..."}, "id_token_email": "..."}
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(trimmed) {
        if let Some(email) = non_empty_str(&map, "id_token_email") {
            out.signed_in = true;
            out.email = Some(email.to_string());
        }

        if let Some(Value::Object(tok)) = map.get("token") {
            let has_refresh = non_empty_str(tok, "refresh_token").is_some();
            let access_token = non_empty_str(tok, "access_token");
            if has_refresh || access_token.is_some() {
                out.signed_in = true;
            }

            if out.email.is_none() {
                // OAuth2 access_token values (`ya29.*`) are opaque; try JWT extraction on each
                // candidate independently so `id_token` is never short-circuited by an opaque token.
                out.email = access_token
                    .and_then(extract_email_from_jwt)
                    .or_else(|| non_empty_str(tok, "id_token").and_then(extract_email_from_jwt))
                    .or_else(|| non_empty_str(&map, "id_token").and_then(extract_email_from_jwt));
            }

            // A valid OAuth2 refresh_token silently renews expired 1-hour access tokens on launch;
            // only mark expired when no refresh_token is present and the access token/expiry lapsed.
            if has_refresh {
                out.valid_or_refreshable = true;
                out.has_refresh_token = true;
            } else if access_token.is_some() {
                let exp_opt = access_token
                    .and_then(extract_jwt_claims)
                    .and_then(|c| c.get("exp").and_then(Value::as_i64))
                    .or_else(|| non_empty_str(tok, "expiry").and_then(parse_rfc3339_epoch_secs));
                if let Some(exp) = exp_opt {
                    if exp > 0 && exp <= now {
                        out.expired = true;
                    } else {
                        out.valid_or_refreshable = true;
                        if exp > 0 {
                            out.next_expiry_epoch_s = Some(exp);
                        }
                    }
                } else {
                    out.valid_or_refreshable = true;
                }
            }
        } else if out.email.is_none() {
            out.email = non_empty_str(&map, "id_token").and_then(extract_email_from_jwt);
            if out.email.is_some() {
                out.signed_in = true;
            }
        }
        return out;
    }

    // 2. Fallback: raw JWT string (`header.payload.signature`)
    out.signed_in = true;
    if let Some(claims) = extract_jwt_claims(trimmed) {
        if let Some(email) = claims
            .get("email")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            out.email = Some(email.to_string());
        }
        if let Some(exp) = claims.get("exp").and_then(Value::as_i64) {
            if exp > 0 && exp <= now {
                out.expired = true;
            } else {
                out.valid_or_refreshable = true;
                if exp > 0 {
                    out.next_expiry_epoch_s = Some(exp);
                }
            }
        } else {
            out.valid_or_refreshable = true;
        }
    }
    out
}

type FileStamp = Option<(u64, u128)>;

#[derive(Debug, Clone)]
struct CachedAccount {
    stamps: Vec<FileStamp>,
    next_expiry_epoch_s: Option<i64>,
    account: DetectedAccount,
}

static ACCOUNT_CACHE: OnceLock<Mutex<HashMap<(String, String), CachedAccount>>> = OnceLock::new();
const MAX_ACCOUNT_CACHE_ENTRIES: usize = 64;

fn stat_stamp(path: &Path) -> FileStamp {
    let meta = fs::metadata(path).ok()?;
    let mtime_ns = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Some((meta.len(), mtime_ns))
}

fn collect_account_stamps(user_data_dir: &Path, gemini_dir: &Path) -> Vec<FileStamp> {
    let mut stamps = Vec::with_capacity(1 + 2 + 4 * OAUTH_TOKEN_FILES.len());
    stamps.push(stat_stamp(&user_data_dir.join("app_storage.json")));
    for dir in auth_metadata_dirs(gemini_dir) {
        stamps.push(stat_stamp(&dir.join("google_accounts.json")));
    }
    for dir in oauth_token_dirs(gemini_dir) {
        for filename in OAUTH_TOKEN_FILES {
            stamps.push(stat_stamp(&dir.join(filename)));
        }
    }
    stamps
}

fn compute_account_from_dirs_at(
    user_data_dir: &Path,
    gemini_dir: &Path,
    now: i64,
) -> (DetectedAccount, Option<i64>) {
    let mut info = DetectedAccount::default();

    // 1. Primary Antigravity 2.0 source: <user_data>/app_storage.json -> agy.onboarding.lastLoginUsername
    let app_storage = user_data_dir.join("app_storage.json");
    if let Ok(raw) = fs::read_to_string(&app_storage) {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&raw) {
            if let Some(email) = non_empty_str(&map, "agy.onboarding.lastLoginUsername") {
                info.email = Some(email.to_string());
                info.signed_in = true;
            }
        }
    }

    // 2. Secondary source: google_accounts.json -> active across .gemini/ and .gemini/antigravity/
    if info.email.is_none() {
        for dir in auth_metadata_dirs(gemini_dir) {
            let accounts_file = dir.join("google_accounts.json");
            if let Ok(raw) = fs::read_to_string(&accounts_file) {
                if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&raw) {
                    if let Some(active) = non_empty_str(&map, "active") {
                        info.email = Some(active.to_string());
                        info.signed_in = true;
                        break;
                    }
                }
            }
        }
    }

    // 3. Aggregate OAuth token files across all canonical `.gemini` token locations (read-only).
    // Never short-circuit on an empty `{}` or stale file if another token file holds an active session.
    let mut has_valid_or_refreshable = false;
    let mut has_refresh_token = false;
    let mut saw_expired = false;
    let mut earliest_future_exp: Option<i64> = None;

    for dir in oauth_token_dirs(gemini_dir) {
        for filename in OAUTH_TOKEN_FILES {
            let token_file = dir.join(filename);
            if let Ok(raw) = fs::read_to_string(&token_file) {
                let inspected = inspect_token_payload_at(&raw, now);
                if inspected.signed_in {
                    info.signed_in = true;
                }
                if info.email.is_none() {
                    if let Some(email) = inspected.email {
                        info.email = Some(email);
                    }
                }
                if inspected.valid_or_refreshable {
                    has_valid_or_refreshable = true;
                }
                if inspected.has_refresh_token {
                    has_refresh_token = true;
                }
                if inspected.expired {
                    saw_expired = true;
                }
                if let Some(exp) = inspected.next_expiry_epoch_s {
                    earliest_future_exp = Some(match earliest_future_exp {
                        Some(current) => current.min(exp),
                        None => exp,
                    });
                }
            }
        }
    }

    info.token_expired = saw_expired && !has_valid_or_refreshable;
    let next_expiry = if has_refresh_token {
        None
    } else {
        earliest_future_exp
    };
    (info, next_expiry)
}

fn detect_account_from_dirs_at(
    user_data_dir: &Path,
    gemini_dir: &Path,
    now: i64,
) -> DetectedAccount {
    let key = (
        crate::normalize_path_key(user_data_dir),
        crate::normalize_path_key(gemini_dir),
    );
    let stamps = collect_account_stamps(user_data_dir, gemini_dir);
    let cache = ACCOUNT_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    {
        let guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.get(&key) {
            let within_expiry = entry.next_expiry_epoch_s.is_none_or(|exp| now < exp);
            if entry.stamps == stamps && within_expiry {
                return entry.account.clone();
            }
        }
    }

    let (fresh, next_expiry_epoch_s) = compute_account_from_dirs_at(user_data_dir, gemini_dir, now);
    {
        let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        if guard.len() >= MAX_ACCOUNT_CACHE_ENTRIES && !guard.contains_key(&key) {
            guard.clear();
        }
        guard.insert(
            key,
            CachedAccount {
                stamps,
                next_expiry_epoch_s,
                account: fresh.clone(),
            },
        );
    }
    fresh
}

/// SSOT read-only account detector shared by isolated Spaces and the host Primary Antigravity 2.0 install.
/// Uses a bounded `(len, mtime)` metadata stamp cache (with unrefreshable JWT expiry TTL) so
/// steady-state polls skip JSON reads when unchanged.
pub(crate) fn detect_account_from_dirs(user_data_dir: &Path, gemini_dir: &Path) -> DetectedAccount {
    detect_account_from_dirs_at(user_data_dir, gemini_dir, now_epoch_secs())
}

/// Detects the signed-in Google account email and token status for an isolated Antigravity 2.0 Space
/// without exposing or mutating any credentials.
pub fn detect_space_account(space_root: &Path) -> DetectedAccount {
    detect_account_from_dirs(
        &space_root.join("user-data"),
        &space_root.join("home").join(".gemini"),
    )
}

/// Read-only detection of the user's primary host Google Antigravity 2.0 account
/// (`%APPDATA%\Antigravity` + `%USERPROFILE%\.gemini`), never modifying host data.
pub fn detect_main_account() -> DetectedAccount {
    let Some(base_dirs) = BaseDirs::new() else {
        return DetectedAccount::default();
    };
    let Some(user_dirs) = UserDirs::new() else {
        return DetectedAccount::default();
    };
    detect_account_from_dirs(
        &base_dirs.config_dir().join("Antigravity"),
        &user_dirs.home_dir().join(".gemini"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rfc3339_utc_and_offset_timestamps() {
        assert_eq!(parse_rfc3339_epoch_secs("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_rfc3339_epoch_secs("2026-01-01T00:00:00Z"),
            Some(1_767_225_600)
        );
        assert_eq!(
            parse_rfc3339_epoch_secs("2026-01-01T08:00:00.512+08:00"),
            Some(1_767_225_600)
        );
        assert_eq!(parse_rfc3339_epoch_secs("not-a-timestamp"), None);
    }

    #[test]
    fn aggregates_tokens_handles_opaque_access_token_and_nested_antigravity_dir() {
        let base = std::env::temp_dir().join(format!("cogravity_acct_json_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let gemini = base.join("home").join(".gemini");
        let ag_dir = gemini.join("antigravity");
        fs::create_dir_all(&ag_dir).expect("create .gemini/antigravity");

        // 1. Empty `{}` in first token filename must NOT shadow a real token in antigravity/ subdir.
        fs::write(gemini.join("jetski-standalone-oauth-token"), "{}").expect("write empty json");
        // Opaque `ya29.opaque` access_token must NOT short-circuit `id_token` JWT email fallback.
        // JWT payload: {"email":"vibe@example.com","exp":1000}
        fs::write(
            ag_dir.join("antigravity-oauth-token"),
            r#"{
                "token": {
                    "access_token": "ya29.opaque-non-jwt",
                    "token_type": "Bearer",
                    "refresh_token": "1//valid-refresh",
                    "expiry": "2020-01-01T00:00:00Z"
                },
                "id_token": "eyJhbGciOiJub25lIn0.eyJlbWFpbCI6InZpYmVAZXhhbXBsZS5jb20iLCJleHAiOjEwMDB9.sig"
            }"#,
        )
        .expect("write nested antigravity-oauth-token");

        let aggregated = detect_space_account(&base);
        assert_eq!(aggregated.email.as_deref(), Some("vibe@example.com"));
        assert!(aggregated.signed_in);
        assert!(
            !aggregated.token_expired,
            "valid refresh_token in any token file must prevent false expiry warning"
        );

        // 2. Replace with expired token lacking refresh_token -> expired.
        let _ = fs::remove_file(ag_dir.join("antigravity-oauth-token"));
        fs::write(
            gemini.join("jetski-standalone-oauth-token"),
            r#"{
                "token": {
                    "access_token": "ya29.expired",
                    "token_type": "Bearer",
                    "expiry": "2020-01-01T00:00:00Z"
                },
                "id_token_email": "expired@example.com"
            }"#,
        )
        .expect("write expired token without refresh");

        let without_refresh = detect_space_account(&base);
        assert_eq!(
            without_refresh.email.as_deref(),
            Some("expired@example.com")
        );
        assert!(without_refresh.signed_in);
        assert!(without_refresh.token_expired);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn decodes_base64url_and_detects_app_storage_and_jwt_accounts() {
        let base = std::env::temp_dir().join(format!("cogravity_acct_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let user_data = base.join("user-data");
        let gemini = base.join("home").join(".gemini");
        fs::create_dir_all(&user_data).expect("create user-data");
        fs::create_dir_all(&gemini).expect("create .gemini");

        assert!(!detect_space_account(&base).signed_in);

        // Verify JWT email + expired detection (payload: {"email":"vibe@example.com","exp":1000})
        fs::write(
            gemini.join("jetski-standalone-oauth-token"),
            "eyJhbGciOiJub25lIn0.eyJlbWFpbCI6InZpYmVAZXhhbXBsZS5jb20iLCJleHAiOjEwMDB9.sig",
        )
        .expect("write jwt");
        let from_jwt = detect_space_account(&base);
        assert_eq!(from_jwt.email.as_deref(), Some("vibe@example.com"));
        assert!(from_jwt.signed_in);
        assert!(from_jwt.token_expired);

        // Verify Antigravity 2.0 app_storage.json takes priority for email display
        fs::write(
            user_data.join("app_storage.json"),
            r#"{"agy.onboarding.lastLoginUsername":"primary@example.com"}"#,
        )
        .expect("write app_storage");
        let from_storage = detect_space_account(&base);
        assert_eq!(from_storage.email.as_deref(), Some("primary@example.com"));
        assert!(from_storage.signed_in);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn invalidates_account_cache_immediately_when_token_or_storage_changes() {
        let base =
            std::env::temp_dir().join(format!("cogravity_acct_cache_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let user_data = base.join("user-data");
        let gemini = base.join("home").join(".gemini");
        fs::create_dir_all(&user_data).expect("create user-data");
        fs::create_dir_all(&gemini).expect("create .gemini");

        let storage_file = user_data.join("app_storage.json");
        fs::write(
            &storage_file,
            r#"{"agy.onboarding.lastLoginUsername":"first@example.com"}"#,
        )
        .expect("write first email");
        let first = detect_space_account(&base);
        assert_eq!(first.email.as_deref(), Some("first@example.com"));

        // Second identical read hits cache cleanly.
        let cached = detect_space_account(&base);
        assert_eq!(cached, first);

        // Changing byte length invalidates cache immediately even within the same filesystem mtime tick.
        fs::write(
            &storage_file,
            r#"{"agy.onboarding.lastLoginUsername":"second-longer@example.com"}"#,
        )
        .expect("write second email");
        let updated = detect_space_account(&base);
        assert_eq!(updated.email.as_deref(), Some("second-longer@example.com"));

        // Deleting the file invalidates cache back to unsigned state.
        fs::remove_file(&storage_file).expect("remove app_storage");
        let cleared = detect_space_account(&base);
        assert_eq!(cleared.email, None);
        assert!(!cleared.signed_in);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn bypasses_account_cache_when_unrefreshable_jwt_expiry_lapses_without_file_change() {
        let base =
            std::env::temp_dir().join(format!("cogravity_acct_exp_ttl_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let user_data = base.join("user-data");
        let gemini = base.join("home").join(".gemini");
        fs::create_dir_all(&user_data).expect("create user-data");
        fs::create_dir_all(&gemini).expect("create .gemini");

        // Payload: {"email":"vibe@example.com","exp":1000}
        fs::write(
            gemini.join("jetski-standalone-oauth-token"),
            "eyJhbGciOiJub25lIn0.eyJlbWFpbCI6InZpYmVAZXhhbXBsZS5jb20iLCJleHAiOjEwMDB9.sig",
        )
        .expect("write jwt");

        let before = detect_account_from_dirs_at(&user_data, &gemini, 900);
        assert!(before.signed_in);
        assert!(!before.token_expired);

        let still_cached = detect_account_from_dirs_at(&user_data, &gemini, 999);
        assert!(!still_cached.token_expired);

        // Once clock reaches exp (1000), cache bypasses automatically without any file write.
        let lapsed = detect_account_from_dirs_at(&user_data, &gemini, 1000);
        assert!(lapsed.signed_in);
        assert!(lapsed.token_expired);

        let _ = fs::remove_dir_all(&base);
    }
}
