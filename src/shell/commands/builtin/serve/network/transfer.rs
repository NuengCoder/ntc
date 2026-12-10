//! Downloading to this machine and uploading from it, from the browser.
//!
//! `dl` and `up` exist because a browser tab cannot move a file to disk or
//! read one from disk without a picker and a second copy in memory. The page
//! therefore names a path and the server does the transfer:
//!
//! * **Download** streams the body straight to `<path>.part` and renames it
//!   when it is complete, so an interrupted transfer never leaves a
//!   half-written file under the real name.
//! * **Upload** goes through [`crate::shell::commands::builtin::up::upload`],
//!   the same multipart/raw engine with the same 405/415 fallback as the
//!   terminal command, so the browser cannot send something `up` would not.

use super::exec;
use crate::shell::commands::builtin::up::{self, Transport, UpOptions};
use crate::t;
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

/// Longest a single transfer may run.
const TRANSFER_TIMEOUT: Duration = Duration::from_secs(300);

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn number(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(|v| v.as_u64())
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

/// A URL this service is willing to fetch or post to.
fn http_url(raw: &str) -> Result<String, (u16, String)> {
    let lower = raw.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err((400, t!("cmd.serve.network_url_scheme")));
    }
    Ok(raw.to_string())
}

/// `POST /api/network/dl` — fetch a URL into a file on this machine.
pub(super) fn download(body: &Value) -> Result<Value, (u16, String)> {
    let url = text(body, "url").ok_or((400, t!("cmd.serve.network_url_required")))?;
    let url = http_url(&url)?;
    let path = text(body, "path").ok_or((400, t!("cmd.serve.network_path_required")))?;
    let path = crate::utils::paths::expand_path_str(&path);
    let destination = std::path::PathBuf::from(&path);
    if destination.is_dir() {
        return Err((400, t!("cmd.serve.network_path_is_dir", path)));
    }
    let part = std::path::PathBuf::from(format!("{}.part", path));

    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(TRANSFER_TIMEOUT))
        .http_status_as_error(false)
        .build()
        .new_agent();
    let started = Instant::now();
    let response = agent.get(&url).call().map_err(|e| {
        (
            502,
            t!("cmd.serve.network_transfer_failed", format!("{:#}", e)),
        )
    })?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err((
            502,
            t!("cmd.serve.network_transfer_status", status, url.clone()),
        ));
    }
    let expected = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);

    let mut file = fs::File::create(&part).map_err(|e| {
        (
            500,
            t!(
                "cmd.serve.network_write_failed",
                part.display().to_string(),
                e.to_string()
            ),
        )
    })?;
    let mut body = response.into_body();
    let mut reader = body.as_reader();
    let mut chunk = vec![0u8; 64 * 1024];
    let mut written = 0u64;
    loop {
        let read = reader
            .read(&mut chunk)
            .map_err(|e| (502, t!("cmd.serve.network_transfer_failed", e.to_string())))?;
        if read == 0 {
            break;
        }
        file.write_all(&chunk[..read]).map_err(|e| {
            (
                500,
                t!(
                    "cmd.serve.network_write_failed",
                    path.clone(),
                    e.to_string()
                ),
            )
        })?;
        written += read as u64;
    }
    // Close before renaming: Windows will not move an open file.
    drop(file);
    fs::rename(&part, &destination).map_err(|e| {
        (
            500,
            t!(
                "cmd.serve.network_write_failed",
                path.clone(),
                e.to_string()
            ),
        )
    })?;

    Ok(json!({
        "ok": true,
        "url": url,
        "path": destination.display().to_string(),
        "size": written,
        "expected": expected,
        "status": status,
        "elapsed_ms": started.elapsed().as_millis() as u64,
    }))
}

/// `POST /api/network/up` — send a local file (or a literal body) to a URL.
pub(super) fn upload(body: &Value) -> Result<Value, (u16, String)> {
    let url = text(body, "url").ok_or((400, t!("cmd.serve.network_url_required")))?;
    let url = http_url(&url)?;
    let mut opts = UpOptions::new(url.clone());

    if let Some(path) = text(body, "path") {
        let expanded = crate::utils::paths::expand_path_str(&path);
        if !std::path::Path::new(&expanded).is_file() {
            return Err((400, t!("cmd.serve.network_file_missing", path)));
        }
        opts.file = Some(expanded);
    } else if let Some(data) = body.get("data").and_then(|v| v.as_str()) {
        opts.data = Some(data.to_string());
    } else {
        return Err((400, t!("cmd.serve.network_file_required")));
    }

    opts.method = if text(body, "method").as_deref() == Some("PUT") {
        "PUT"
    } else {
        "POST"
    };
    opts.transport = if flag(body, "raw") {
        Transport::Raw
    } else {
        Transport::Multipart
    };
    opts.no_fallback = flag(body, "no_fallback");
    if let Some(secs) = number(body, "timeout") {
        opts.timeout = secs.clamp(1, TRANSFER_TIMEOUT.as_secs());
    }
    if let Some(token) = text(body, "bearer") {
        opts.bearer = Some(token);
    } else if let Some(user) = text(body, "user") {
        let password = text(body, "password").unwrap_or_default();
        opts.auth = Some(format!("{}:{}", user, password));
    }
    if let Some(headers) = body.get("headers").and_then(|v| v.as_array()) {
        for header in headers.iter().take(32) {
            let name = header.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let value = header.get("value").and_then(|v| v.as_str()).unwrap_or("");
            if name.trim().is_empty() || name.contains(['\r', '\n']) || value.contains(['\r', '\n'])
            {
                return Err((400, t!("cmd.serve.network_headers_invalid")));
            }
            opts.headers
                .push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    if let Some(forms) = body.get("forms").and_then(|v| v.as_array()) {
        for field in forms.iter().take(32) {
            let name = field.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let value = field.get("value").and_then(|v| v.as_str()).unwrap_or("");
            if !name.trim().is_empty() {
                opts.forms
                    .push((name.trim().to_string(), value.to_string()));
            }
        }
    }

    let (method, outcome) = up::upload(&opts).map_err(|e| {
        (
            502,
            t!("cmd.serve.network_transfer_failed", format!("{:#}", e)),
        )
    })?;
    Ok(json!({
        "ok": true,
        "url": url,
        "method": method,
        "status": outcome.status,
        "status_text": outcome.status_text,
        "elapsed_ms": outcome.elapsed.as_millis() as u64,
        "body": exec::strip_ansi(&outcome.body),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_http_urls_are_fetched() {
        assert!(http_url("ftp://example.com").is_err());
        assert!(http_url("example.com").is_err());
        assert!(http_url("https://example.com").is_ok());
    }

    #[test]
    fn a_download_needs_a_path_and_an_upload_needs_a_file() {
        assert!(download(&json!({"url": "https://example.com"})).is_err());
        assert!(upload(&json!({"url": "https://example.com"})).is_err());
        // A path that is not a file is refused before any request is made.
        assert!(
            upload(&json!({"url": "https://example.com", "path": "no-such-file-xyzzy"})).is_err()
        );
    }
}
