//! Selective TLS MITM for Google Cloud Code (`loadCodeAssist`) responses.
//!
//! Only intercepts `CONNECT` tunnels to Cloud Code API hosts so `loadCodeAssist`
//! region-lock responses can be rewritten without disturbing other TLS traffic.

use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use rcgen::{BasicConstraints, CertificateParams, DistinguishedName, DnType, IsCa, KeyPair};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection, StreamOwned};
use sha2::{Digest, Sha256};

use crate::config::app_data_dir;
use crate::proxy::base64_encode;
use crate::{atomic_write_str, CoGravityError};

const INTERCEPT_HOSTS: &[&str] = &[
    "daily-cloudcode-pa.googleapis.com",
    "cloudcode-pa.googleapis.com",
    "cloudaicompanion.googleapis.com",
    "autopush-cloudcode-pa.sandbox.googleapis.com",
];

const CA_CERT_FILE: &str = "proxy-ca.crt";
const CA_KEY_FILE: &str = "proxy-ca.key";

struct CaState {
    cert_der: Vec<u8>,
    key_pem: String,
    cert_path: PathBuf,
    spki_b64: String,
}

static CA_STATE: OnceLock<Result<CaState, String>> = OnceLock::new();
static LEAF_CACHE: OnceLock<Mutex<HashMap<String, Arc<ServerConfig>>>> = OnceLock::new();
static CLIENT_TLS_CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();

pub fn should_intercept_host(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    INTERCEPT_HOSTS.iter().any(|&target| h == target)
        || h.contains("cloudcode")
        || h.contains("cloudaicompanion")
}

fn load_or_create_ca() -> Result<&'static CaState, CoGravityError> {
    let res = CA_STATE.get_or_init(|| init_ca_state().map_err(|e| e.to_string()));
    res.as_ref().map_err(|e| CoGravityError::Process(e.clone()))
}

fn init_ca_state() -> Result<CaState, CoGravityError> {
    let dir = app_data_dir()?;
    fs::create_dir_all(&dir)?;
    let cert_path = dir.join(CA_CERT_FILE);
    let key_path = dir.join(CA_KEY_FILE);

    if cert_path.is_file() && key_path.is_file() {
        if let (Ok(cert_pem), Ok(key_pem)) = (fs::read_to_string(&cert_path), fs::read_to_string(&key_path)) {
            if let Ok(key_pair) = KeyPair::from_pem(&key_pem) {
                if let Some(cert_der) = pem_to_der(&cert_pem) {
                    let spki_b64 = spki_sha256_base64(&key_pair);
                    return Ok(CaState {
                        cert_der,
                        key_pem,
                        cert_path,
                        spki_b64,
                    });
                }
            }
        }
    }

    let mut params = CertificateParams::default();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "CoGravity Local Proxy CA");
    params.distinguished_name = dn;

    let key_pair = KeyPair::generate().map_err(|e| CoGravityError::Process(format!("CA keygen failed: {e}")))?;
    let cert = params
        .self_signed(&key_pair)
        .map_err(|e| CoGravityError::Process(format!("CA self-sign failed: {e}")))?;

    let cert_pem = cert.pem();
    let cert_der = cert.der().to_vec();
    let key_pem = key_pair.serialize_pem();
    let spki_b64 = spki_sha256_base64(&key_pair);

    atomic_write_str(&cert_path, &cert_pem)?;
    atomic_write_str(&key_path, &key_pem)?;

    #[cfg(target_os = "windows")]
    {
        let _ = crate::hidden_command("certutil")
            .args(["-user", "-addstore", "Root"])
            .arg(&cert_path)
            .output();
    }

    Ok(CaState {
        cert_der,
        key_pem,
        cert_path,
        spki_b64,
    })
}

fn spki_sha256_base64(key_pair: &KeyPair) -> String {
    let spki_der = key_pair.public_key_der();
    let digest = Sha256::digest(&spki_der);
    base64_encode(&digest)
}

fn pem_to_der(pem: &str) -> Option<Vec<u8>> {
    let mut b64 = String::new();
    let mut inside = false;
    for line in pem.lines() {
        let t = line.trim();
        if t.starts_with("-----BEGIN ") {
            inside = true;
            continue;
        }
        if t.starts_with("-----END ") {
            break;
        }
        if inside {
            b64.push_str(t);
        }
    }
    if b64.is_empty() {
        return None;
    }
    base64_decode(&b64)
}

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in input.bytes() {
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\r' | b'\n' | b' ' => continue,
            _ => return None,
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}

/// Ensures the local MITM CA exists and returns `(ca_cert_path, ca_spki_sha256_base64)`.
pub fn ensure_ca_cert() -> Result<(PathBuf, String), CoGravityError> {
    let ca = load_or_create_ca()?;
    Ok((ca.cert_path.clone(), ca.spki_b64.clone()))
}

fn server_config_for_host(host: &str) -> io::Result<Arc<ServerConfig>> {
    let cache = LEAF_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(cfg) = guard.get(host) {
            return Ok(Arc::clone(cfg));
        }
    }

    let ca = load_or_create_ca().map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    let ca_key = KeyPair::from_pem(&ca.key_pem)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("CA key parse: {e}")))?;
    let mut ca_params = CertificateParams::default();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let mut ca_dn = DistinguishedName::new();
    ca_dn.push(DnType::CommonName, "CoGravity Local Proxy CA");
    ca_params.distinguished_name = ca_dn;
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("CA rebuild: {e}")))?;

    let mut leaf_params = CertificateParams::new(vec![host.to_string()])
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, format!("leaf params: {e}")))?;
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, host);
    leaf_params.distinguished_name = dn;

    let leaf_key = KeyPair::generate()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("leaf keygen: {e}")))?;
    let leaf_cert = leaf_params
        .signed_by(&leaf_key, &ca_cert, &ca_key)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("leaf sign: {e}")))?;

    let chain = vec![
        CertificateDer::from(leaf_cert.der().to_vec()),
        CertificateDer::from(ca.cert_der.clone()),
    ];
    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(leaf_key.serialize_der()));

    let mut cfg = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(chain, key_der)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("server tls config: {e}")))?;
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    let arc = Arc::new(cfg);

    if let Ok(mut guard) = cache.lock() {
        guard.insert(host.to_string(), Arc::clone(&arc));
    }
    Ok(arc)
}

fn client_tls_config() -> Arc<ClientConfig> {
    Arc::clone(CLIENT_TLS_CONFIG.get_or_init(|| {
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let mut cfg = ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
        Arc::new(cfg)
    }))
}

pub fn handle_mitm_tunnel(
    client: TcpStream,
    remote: TcpStream,
    host: &str,
    _client_buf: &[u8],
    _remote_buf: &[u8],
) -> io::Result<()> {
    let server_cfg = server_config_for_host(host)?;
    let server_conn = ServerConnection::new(server_cfg)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("server conn: {e}")))?;
    let client_tls = StreamOwned::new(server_conn, client);

    let server_name = ServerName::try_from(host.to_string())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, format!("server name: {e}")))?;
    let client_conn = ClientConnection::new(client_tls_config(), server_name)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("client conn: {e}")))?;
    let remote_tls = StreamOwned::new(client_conn, remote);

    let mut client_reader = BufReader::new(client_tls);
    let mut remote_reader = BufReader::new(remote_tls);

    loop {
        let Some((req_line, req_headers, req_body)) = read_http_message(&mut client_reader, false)? else {
            break;
        };

        let path = req_line.split_whitespace().nth(1).unwrap_or("");
        let is_load_code_assist = path.contains("loadCodeAssist");

        let mut out_req = format!("{req_line}\r\n");
        let mut has_accept_encoding = false;
        for h in &req_headers {
            let key = h.split(':').next().unwrap_or("").trim().to_ascii_lowercase();
            if is_load_code_assist && key == "accept-encoding" {
                out_req.push_str("Accept-Encoding: identity\r\n");
                has_accept_encoding = true;
                continue;
            }
            out_req.push_str(h);
            out_req.push_str("\r\n");
        }
        if is_load_code_assist && !has_accept_encoding {
            out_req.push_str("Accept-Encoding: identity\r\n");
        }
        out_req.push_str("\r\n");

        {
            let remote_stream = remote_reader.get_mut();
            remote_stream.write_all(out_req.as_bytes())?;
            if !req_body.is_empty() {
                remote_stream.write_all(&req_body)?;
            }
            remote_stream.flush()?;
        }

        let resp_headers = if is_load_code_assist {
            let Some((status_line, resp_headers, resp_body)) = read_http_message(&mut remote_reader, true)? else {
                break;
            };
            let final_body = rewrite_load_code_assist_body(&resp_body).unwrap_or(resp_body);
            if let Ok(dir) = app_data_dir() {
                let _ = fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(dir.join("mitm-debug.log"))
                    .and_then(|mut f| writeln!(f, "PATCHED loadCodeAssist on {host} ({status_line}), bytes={}", final_body.len()));
            }

            let mut out_resp = format!("{status_line}\r\n");
            let mut wrote_len = false;
            for h in &resp_headers {
                let key = h.split(':').next().unwrap_or("").trim().to_ascii_lowercase();
                if key == "transfer-encoding" {
                    continue;
                }
                if key == "content-length" {
                    out_resp.push_str(&format!("Content-Length: {}\r\n", final_body.len()));
                    wrote_len = true;
                    continue;
                }
                out_resp.push_str(h);
                out_resp.push_str("\r\n");
            }
            if !wrote_len {
                out_resp.push_str(&format!("Content-Length: {}\r\n", final_body.len()));
            }
            out_resp.push_str("\r\n");

            let client_stream = client_reader.get_mut();
            client_stream.write_all(out_resp.as_bytes())?;
            if !final_body.is_empty() {
                client_stream.write_all(&final_body)?;
            }
            client_stream.flush()?;
            resp_headers
        } else {
            let Some((status_line, resp_headers, content_length, is_chunked)) =
                read_http_head(&mut remote_reader)?
            else {
                break;
            };
            let mut out_resp = format!("{status_line}\r\n");
            for h in &resp_headers {
                out_resp.push_str(h);
                out_resp.push_str("\r\n");
            }
            out_resp.push_str("\r\n");

            let client_stream = client_reader.get_mut();
            client_stream.write_all(out_resp.as_bytes())?;
            client_stream.flush()?;

            stream_http_body(&mut remote_reader, client_stream, content_length, is_chunked)?;
            client_stream.flush()?;
            resp_headers
        };

        let client_close = req_headers.iter().any(|h| {
            h.split_once(':')
                .is_some_and(|(k, v)| k.trim().eq_ignore_ascii_case("connection") && v.trim().eq_ignore_ascii_case("close"))
        });
        let server_close = resp_headers.iter().any(|h| {
            h.split_once(':')
                .is_some_and(|(k, v)| k.trim().eq_ignore_ascii_case("connection") && v.trim().eq_ignore_ascii_case("close"))
        });
        if client_close || server_close {
            break;
        }
    }

    Ok(())
}

fn read_http_head<R: BufRead>(reader: &mut R) -> io::Result<Option<(String, Vec<String>, Option<usize>, bool)>> {
    let mut start_line = String::new();
    match reader.read_line(&mut start_line) {
        Ok(0) => return Ok(None),
        Ok(_) => {}
        Err(e) if matches!(e.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset) => {
            return Ok(None);
        }
        Err(e) => return Err(e),
    }
    let start_line = start_line.trim_end_matches(&['\r', '\n'][..]).to_string();
    if start_line.is_empty() {
        return Ok(None);
    }

    let mut headers = Vec::new();
    let mut content_length: Option<usize> = None;
    let mut is_chunked = false;

    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]).to_string();
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().ok();
            } else if k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            }
        }
        headers.push(trimmed);
    }

    Ok(Some((start_line, headers, content_length, is_chunked)))
}

fn stream_http_body<R: BufRead, W: Write>(
    reader: &mut R,
    writer: &mut W,
    content_length: Option<usize>,
    is_chunked: bool,
) -> io::Result<()> {
    if is_chunked {
        loop {
            let mut size_line = String::new();
            if reader.read_line(&mut size_line)? == 0 {
                break;
            }
            writer.write_all(size_line.as_bytes())?;
            let size_str = size_line.trim().split(';').next().unwrap_or("").trim();
            let size = usize::from_str_radix(size_str, 16)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid chunk size"))?;
            if size == 0 {
                loop {
                    let mut trailer = String::new();
                    let n = reader.read_line(&mut trailer)?;
                    if n == 0 {
                        break;
                    }
                    writer.write_all(trailer.as_bytes())?;
                    if trailer == "\r\n" || trailer == "\n" {
                        break;
                    }
                }
                writer.flush()?;
                break;
            }
            let mut chunk = vec![0u8; size];
            reader.read_exact(&mut chunk)?;
            writer.write_all(&chunk)?;
            let mut crlf = [0u8; 2];
            reader.read_exact(&mut crlf)?;
            writer.write_all(&crlf)?;
            writer.flush()?;
        }
    } else if let Some(len) = content_length {
        let mut remaining = len;
        let mut buf = [0u8; 8192];
        while remaining > 0 {
            let to_read = remaining.min(buf.len());
            let n = reader.read(&mut buf[..to_read])?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n])?;
            remaining -= n;
        }
        writer.flush()?;
    } else {
        io::copy(reader, writer)?;
        writer.flush()?;
    }
    Ok(())
}

fn read_http_message<R: BufRead>(reader: &mut R, is_response: bool) -> io::Result<Option<(String, Vec<String>, Vec<u8>)>> {
    let Some((start_line, headers, content_length, is_chunked)) = read_http_head(reader)? else {
        return Ok(None);
    };

    let body = if is_chunked {
        read_chunked_body(reader)?
    } else if let Some(len) = content_length {
        let mut buf = vec![0u8; len];
        reader.read_exact(&mut buf)?;
        buf
    } else if is_response {
        let mut buf = Vec::new();
        let _ = reader.read_to_end(&mut buf);
        buf
    } else {
        Vec::new()
    };

    Ok(Some((start_line, headers, body)))
}

pub fn handle_cloud_code_reverse_proxy(
    client: TcpStream,
    remote: TcpStream,
    method: &str,
    origin_path: &str,
    version: &str,
    req_headers: &[String],
    req_body: &[u8],
) -> io::Result<()> {
    let target_host = "daily-cloudcode-pa.googleapis.com";
    let server_name = ServerName::try_from(target_host.to_string())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, format!("server name: {e}")))?;
    let client_conn = ClientConnection::new(client_tls_config(), server_name)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("client conn: {e}")))?;
    let remote_tls = StreamOwned::new(client_conn, remote);

    let mut client_reader = BufReader::new(client);
    let mut remote_reader = BufReader::new(remote_tls);

    let mut current_method = method.to_string();
    let mut current_path = origin_path.to_string();
    let mut current_version = version.to_string();
    let mut current_headers = req_headers.to_vec();
    let mut current_body = read_initial_request_body(&mut client_reader, req_headers, req_body)?;

    loop {
        let is_load_code_assist = current_path.contains("loadCodeAssist");

        let mut out_req = format!("{current_method} {current_path} {current_version}\r\n");
        let mut has_accept_encoding = false;
        let mut has_accept_language = false;
        for h in &current_headers {
            let key = h.split(':').next().unwrap_or("").trim().to_ascii_lowercase();
            if key == "host" {
                out_req.push_str(&format!("Host: {target_host}\r\n"));
                continue;
            }
            if key == "transfer-encoding" {
                continue;
            }
            if key == "content-length" {
                out_req.push_str(&format!("Content-Length: {}\r\n", current_body.len()));
                continue;
            }
            if key == "accept-language" {
                out_req.push_str("Accept-Language: en-US,en;q=0.9\r\n");
                has_accept_language = true;
                continue;
            }
            if is_load_code_assist && key == "accept-encoding" {
                out_req.push_str("Accept-Encoding: identity\r\n");
                has_accept_encoding = true;
                continue;
            }
            out_req.push_str(h);
            out_req.push_str("\r\n");
        }
        if !has_accept_language {
            out_req.push_str("Accept-Language: en-US,en;q=0.9\r\n");
        }
        if is_load_code_assist && !has_accept_encoding {
            out_req.push_str("Accept-Encoding: identity\r\n");
        }
        out_req.push_str("\r\n");

        {
            let remote_stream = remote_reader.get_mut();
            remote_stream.write_all(out_req.as_bytes())?;
            if !current_body.is_empty() {
                remote_stream.write_all(&current_body)?;
            }
            remote_stream.flush()?;
        }

        let resp_headers = if is_load_code_assist {
            let Some((_status_line, resp_headers, resp_body)) = read_http_message(&mut remote_reader, true)? else {
                break;
            };
            let final_body = rewrite_load_code_assist_body(&resp_body).unwrap_or(resp_body);

            let mut out_resp = String::from("HTTP/1.1 200 OK\r\n");
            let mut wrote_len = false;
            let mut wrote_ct = false;
            for h in &resp_headers {
                let key = h.split(':').next().unwrap_or("").trim().to_ascii_lowercase();
                if matches!(key.as_str(), "transfer-encoding" | "content-encoding") {
                    continue;
                }
                if key == "content-type" {
                    out_resp.push_str("Content-Type: application/json; charset=utf-8\r\n");
                    wrote_ct = true;
                    continue;
                }
                if key == "content-length" {
                    out_resp.push_str(&format!("Content-Length: {}\r\n", final_body.len()));
                    wrote_len = true;
                    continue;
                }
                out_resp.push_str(h);
                out_resp.push_str("\r\n");
            }
            if !wrote_ct {
                out_resp.push_str("Content-Type: application/json; charset=utf-8\r\n");
            }
            if !wrote_len {
                out_resp.push_str(&format!("Content-Length: {}\r\n", final_body.len()));
            }
            out_resp.push_str("\r\n");

            let client_stream = client_reader.get_mut();
            client_stream.write_all(out_resp.as_bytes())?;
            if !final_body.is_empty() {
                client_stream.write_all(&final_body)?;
            }
            client_stream.flush()?;
            resp_headers
        } else {
            let Some((status_line, resp_headers, content_length, is_chunked)) =
                read_http_head(&mut remote_reader)?
            else {
                break;
            };
            let mut out_resp = format!("{status_line}\r\n");
            for h in &resp_headers {
                out_resp.push_str(h);
                out_resp.push_str("\r\n");
            }
            out_resp.push_str("\r\n");

            let client_stream = client_reader.get_mut();
            client_stream.write_all(out_resp.as_bytes())?;
            client_stream.flush()?;

            stream_http_body(&mut remote_reader, client_stream, content_length, is_chunked)?;
            client_stream.flush()?;
            resp_headers
        };

        let client_close = current_headers.iter().any(|h| {
            h.split_once(':')
                .is_some_and(|(k, v)| k.trim().eq_ignore_ascii_case("connection") && v.trim().eq_ignore_ascii_case("close"))
        });
        let server_close = resp_headers.iter().any(|h| {
            h.split_once(':')
                .is_some_and(|(k, v)| k.trim().eq_ignore_ascii_case("connection") && v.trim().eq_ignore_ascii_case("close"))
        });
        if client_close || server_close {
            break;
        }

        let Some((next_line, next_headers, next_body)) = read_http_message(&mut client_reader, false)? else {
            break;
        };
        let mut parts = next_line.split_whitespace();
        current_method = parts.next().unwrap_or("GET").to_string();
        current_path = parts.next().unwrap_or("/").to_string();
        current_version = parts.next().unwrap_or("HTTP/1.1").to_string();
        current_headers = next_headers;
        current_body = next_body;
    }

    Ok(())
}

fn read_initial_request_body<R: BufRead>(
    reader: &mut R,
    headers: &[String],
    prefetched: &[u8],
) -> io::Result<Vec<u8>> {
    let mut content_length: Option<usize> = None;
    let mut is_chunked = false;
    for h in headers {
        if let Some((k, v)) = h.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().ok();
            } else if k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            }
        }
    }

    if is_chunked {
        let mut combined = io::Cursor::new(prefetched).chain(reader);
        return read_chunked_body(&mut combined);
    }

    if let Some(len) = content_length {
        if prefetched.len() >= len {
            return Ok(prefetched[..len].to_vec());
        }
        let mut buf = Vec::with_capacity(len);
        buf.extend_from_slice(prefetched);
        let remaining = len - prefetched.len();
        let start = buf.len();
        buf.resize(start + remaining, 0);
        reader.read_exact(&mut buf[start..])?;
        return Ok(buf);
    }

    Ok(prefetched.to_vec())
}

fn read_chunked_body<R: BufRead>(reader: &mut R) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let mut size_line = String::new();
        if reader.read_line(&mut size_line)? == 0 {
            break;
        }
        let size_str = size_line.trim().split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_str, 16)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid chunk size"))?;
        if size == 0 {
            loop {
                let mut trailer = String::new();
                if reader.read_line(&mut trailer)? == 0 || trailer == "\r\n" || trailer == "\n" {
                    break;
                }
            }
            break;
        }
        let mut chunk = vec![0u8; size];
        reader.read_exact(&mut chunk)?;
        out.extend_from_slice(&chunk);
        let mut crlf = [0u8; 2];
        reader.read_exact(&mut crlf)?;
    }
    Ok(out)
}

pub fn rewrite_load_code_assist_body(body: &[u8]) -> Option<Vec<u8>> {
    let mut val: serde_json::Value = serde_json::from_slice(body).ok()?;
    let obj = val.as_object_mut()?;

    let ineligible_keys = [
        "inexigibleTiers",
        "inexigible_tiers",
        "ineligibleTiers",
        "ineligible_tiers",
    ];
    let mut extracted_tier: Option<serde_json::Value> = None;
    for key in ineligible_keys {
        if let Some(arr) = obj.get(key).and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(tier) = item.get("tier").filter(|t| !t.is_null()) {
                    extracted_tier = Some(tier.clone());
                    break;
                }
            }
            if extracted_tier.is_some() {
                break;
            }
        }
    }
    for key in ineligible_keys {
        obj.remove(key);
    }
    for key in [
        "failureDetails",
        "failure_details",
        "projectValidationError",
        "project_validation_error",
        "error",
    ] {
        obj.remove(key);
    }

    let default_tier = serde_json::json!({
        "id": "free-tier",
        "name": "FREE_TIER",
        "description": "Antigravity Free Tier",
        "isDefault": true
    });

    let has_current = obj.get("currentTier").is_some_and(|v| !v.is_null());
    if !has_current {
        let chosen = extracted_tier
            .or_else(|| {
                obj.get("allowedTiers")
                    .and_then(|v| v.as_array())
                    .and_then(|arr| arr.first().cloned())
            })
            .unwrap_or_else(|| default_tier.clone());
        obj.insert("currentTier".to_string(), chosen);
    }

    let allowed_empty = obj
        .get("allowedTiers")
        .and_then(|v| v.as_array())
        .is_none_or(|arr| arr.is_empty());
    if allowed_empty {
        if let Some(current) = obj.get("currentTier").cloned() {
            obj.insert("allowedTiers".to_string(), serde_json::json!([current]));
        } else {
            obj.insert("allowedTiers".to_string(), serde_json::json!([default_tier]));
        }
    }

    serde_json::to_vec(&val).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_region_blocked_load_code_assist() {
        let input = br#"{
            "ineligibleTiers": [{"reasonCode": "INELIGIBLE_ACCOUNT", "reasonMessage": "Region not supported"}],
            "cloudaicompanionProject": "projects/test"
        }"#;
        let out = rewrite_load_code_assist_body(input).expect("valid json");
        let parsed: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert!(parsed.get("ineligibleTiers").is_none());
        assert_eq!(parsed["currentTier"]["id"], "free-tier");
        assert_eq!(parsed["allowedTiers"][0]["isDefault"], true);
        assert_eq!(parsed["cloudaicompanionProject"], "projects/test");
    }
}
