//! Auth and browser-origin checks for `serve editor`.
//!
//! * Optional `--auth user:pass` protects both static files and `/api/*`.
//!   Browsers get a Basic challenge first, then are issued a random session
//!   cookie (`HttpOnly`, `SameSite=Strict`) so the WebSocket upgrade can be
//!   authenticated too (browsers do not reliably attach Basic credentials to
//!   WebSocket handshakes).
//! * Every mutating API request and WebSocket upgrade is checked against the
//!   `Origin` header so another site cannot drive the editor through the
//!   user's browser.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sha1::{Digest, Sha1};

use super::state::{AuthConfig, EditorServer};
use crate::shell::commands::support::net::http::{auth_matches, basic_expectation};

pub const SESSION_COOKIE: &str = "ntc_editor_session";

/// Split `--auth <user:pass>` on the first `:`.
pub fn parse_auth_flag(value: &str) -> Result<(String, String), String> {
    match value.split_once(':') {
        Some((user, pass)) if !user.is_empty() && !pass.is_empty() => {
            Ok((user.to_string(), pass.to_string()))
        }
        _ => Err(crate::t!("cmd.serve.editor_auth_invalid")),
    }
}

/// Random per-server session token (hex).
pub fn random_token() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut hasher = Sha1::new();
    hasher.update(format!("{}:{}:{}", nanos, std::process::id(), counter).as_bytes());
    hex::encode(hasher.finalize())
}

pub fn build_auth(user: String, pass: String) -> AuthConfig {
    let expected_basic = basic_expectation(&user, &pass);
    AuthConfig {
        user,
        pass,
        expected_basic,
        token: random_token(),
    }
}

pub fn basic_ok(headers: &HashMap<String, String>, cfg: &AuthConfig) -> bool {
    headers
        .get("authorization")
        .map(|given| auth_matches(given, &cfg.expected_basic))
        .unwrap_or(false)
}

pub fn cookie_ok(headers: &HashMap<String, String>, token: &str) -> bool {
    let Some(cookie) = headers.get("cookie") else {
        return false;
    };
    for part in cookie.split(';') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix(SESSION_COOKIE) {
            if let Some(value) = value.strip_prefix('=') {
                if auth_matches(value, token) {
                    return true;
                }
            }
        }
    }
    false
}

/// True when the request may proceed under the server's auth config.
pub fn authorized(headers: &HashMap<String, String>, server: &EditorServer) -> bool {
    let Some(cfg) = &server.auth else {
        return true;
    };
    basic_ok(headers, cfg) || cookie_ok(headers, &cfg.token)
}

/// `Set-Cookie` value issued after successful Basic auth.
pub fn session_cookie(token: &str) -> String {
    format!("{}={}; HttpOnly; SameSite=Strict; Path=/", SESSION_COOKIE, token)
}

/// Browser-origin guard. Requests without an `Origin` header (curl, tests,
/// same-machine scripts) are allowed; browsers always send `Origin` on
/// mutating requests and WebSocket upgrades, and it must match `Host`.
pub fn origin_ok(headers: &HashMap<String, String>) -> bool {
    let Some(origin) = headers.get("origin") else {
        return true;
    };
    if origin.trim().eq_ignore_ascii_case("null") {
        return false;
    }
    let Some(host) = headers.get("host") else {
        return false;
    };
    let authority = origin
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or(origin.trim());
    authority.eq_ignore_ascii_case(host.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_credentials_and_rejects_bad_shapes() {
        assert_eq!(
            parse_auth_flag("admin:s3cret").unwrap(),
            ("admin".to_string(), "s3cret".to_string())
        );
        assert_eq!(
            parse_auth_flag("admin:p:a:ss").unwrap(),
            ("admin".to_string(), "p:a:ss".to_string())
        );
        assert!(parse_auth_flag("noseparator").is_err());
        assert!(parse_auth_flag(":pass").is_err());
        assert!(parse_auth_flag("user:").is_err());
    }

    #[test]
    fn basic_and_cookie_auth_work() {
        let cfg = build_auth("u".into(), "p".into());
        let mut headers = HashMap::new();
        assert!(!authorized(&headers, &EditorServer::new(".".into(), true, Some(cfg.clone()))));
        headers.insert("authorization".into(), cfg.expected_basic.clone());
        let server = EditorServer::new(".".into(), true, Some(cfg.clone()));
        assert!(authorized(&headers, &server));
        let mut cookie_headers = HashMap::new();
        cookie_headers.insert(
            "cookie".into(),
            format!("foo=bar; {}={}", SESSION_COOKIE, cfg.token),
        );
        assert!(authorized(&cookie_headers, &server));
        cookie_headers.insert(
            "cookie".into(),
            format!("{}={}x", SESSION_COOKIE, cfg.token),
        );
        assert!(!authorized(&cookie_headers, &server));
    }

    #[test]
    fn origin_must_match_host() {
        let mut headers = HashMap::new();
        assert!(origin_ok(&headers));
        headers.insert("host".into(), "127.0.0.1:48765".into());
        assert!(origin_ok(&headers));
        headers.insert("origin".into(), "http://127.0.0.1:48765".into());
        assert!(origin_ok(&headers));
        headers.insert("origin".into(), "https://evil.example".into());
        assert!(!origin_ok(&headers));
        headers.insert("origin".into(), "null".into());
        assert!(!origin_ok(&headers));
    }
}
