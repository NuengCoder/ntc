//! HTTP router and minimal request/response plumbing for `serve editor`.
//!
//! One request per connection, like the other `serve` services: enough for
//! `fetch()` and for the single WebSocket upgrade at `/ws/term`. The parser
//! reads the request head byte-by-byte so a WebSocket client that pipelines
//! frames right after the handshake cannot lose bytes to a read-ahead buffer.
//!
//! Security gates live here so every API shares them:
//! * optional `--auth user:pass`: Basic auth or the session cookie issued
//!   after a successful Basic request (`WWW-Authenticate` on failure);
//! * mutating requests and WebSocket upgrades must carry an `Origin` that
//!   matches `Host` (requests without `Origin`, like curl or tests, pass);
//! * non-loopback binds are read-only: write, session, workspace-cd,
//!   terminal and exec/run handlers call [`EditorServer::require_local`].

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use super::state::{ApiError, ApiResult, EditorServer};
use super::{assets, auth, fs_api, git_api, lsp_api, query_api, session_api, term, theme_api, ws};
use crate::t;

/// Largest request body: a 4 MiB source file plus JSON escaping/encoding.
pub const MAX_BODY: usize = 12 * 1024 * 1024;
/// Largest request head (URL + headers).
pub const MAX_HEAD: usize = 64 * 1024;

/// Parsed HTTP request shared with the API handlers.
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn query(&self, key: &str) -> Option<&str> {
        self.query.get(key).map(String::as_str)
    }

}

fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        411 => "Length Required",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        _ => "Error",
    }
}

/// Write a complete HTTP response with `Connection: close`.
pub fn send_bytes(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    data: &[u8],
    extra_headers: &[(String, String)],
) {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n",
        status,
        reason_phrase(status),
        content_type,
        data.len()
    );
    for (key, value) in extra_headers {
        head.push_str(key);
        head.push_str(": ");
        head.push_str(value);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(data);
    let _ = stream.flush();
}

pub fn send_json(
    stream: &mut TcpStream,
    status: u16,
    value: &Value,
    extra_headers: &[(String, String)],
) {
    let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
    send_bytes(
        stream,
        status,
        "application/json; charset=utf-8",
        &body,
        extra_headers,
    );
}

pub fn send_error(
    stream: &mut TcpStream,
    status: u16,
    message: &str,
    extra_headers: &[(String, String)],
) {
    send_json(stream, status, &json!({ "error": message }), extra_headers);
}

/// Read and parse one request. `Err(status)` is a protocol-level failure
/// (bad request line, oversized head/body, read error).
pub fn read_request(stream: &mut TcpStream) -> Result<HttpRequest, u16> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let mut head: Vec<u8> = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => return Err(400),
            Ok(_) => {
                head.push(byte[0]);
                if head.ends_with(b"\r\n\r\n") || head.ends_with(b"\n\n") {
                    break;
                }
                if head.len() > MAX_HEAD {
                    return Err(431);
                }
            }
            Err(_) => return Err(400),
        }
    }
    let text = String::from_utf8_lossy(&head);
    let mut lines = text.split('\n').map(|l| l.trim_end_matches('\r'));
    let request_line = lines.next().ok_or(400u16)?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().ok_or(400u16)?.to_string();
    let target = parts.next().ok_or(400u16)?.to_string();
    if method.is_empty() || target.is_empty() {
        return Err(400);
    }

    let mut headers: HashMap<String, String> = HashMap::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }

    // Absolute-form targets from proxies: strip scheme + authority.
    let target = if let Some(rest) = target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("https://"))
    {
        match rest.split_once('/') {
            Some((_, path)) => format!("/{}", path),
            None => "/".to_string(),
        }
    } else {
        target
    };
    let (raw_path, raw_query) = target.split_once('?').unwrap_or((&target, ""));
    let path = percent_decode(raw_path);
    let query = parse_query(raw_query);

    if headers
        .get("transfer-encoding")
        .map(|v| v.to_ascii_lowercase().contains("chunked"))
        .unwrap_or(false)
    {
        // The editor frontend never streams bodies; reject rather than
        // half-implement chunked decoding.
        return Err(411);
    }
    let content_length: usize = headers
        .get("content-length")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);
    if content_length > MAX_BODY {
        return Err(413);
    }
    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        stream.read_exact(&mut body).map_err(|_| 400u16)?;
    }

    Ok(HttpRequest {
        method,
        path,
        query,
        headers,
        body,
    })
}

fn parse_query(raw: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for pair in raw.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        out.insert(percent_decode(key), percent_decode(value));
    }
    out
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push(hi * 16 + lo);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Entry point for one accepted TCP connection.
pub fn handle_connection(mut stream: TcpStream, server: Arc<EditorServer>) {
    let req = match read_request(&mut stream) {
        Ok(req) => req,
        Err(status) => {
            send_error(
                &mut stream,
                status,
                &t!("cmd.serve.editor_bad_request", status),
                &[],
            );
            return;
        }
    };

    // Authentication (when `--auth` is configured) covers static assets,
    // APIs and the WebSocket upgrade.
    if !auth::authorized(&req.headers, &server) {
        let mut headers = Vec::new();
        if server.auth.is_some() {
            headers.push((
                "WWW-Authenticate".to_string(),
                "Basic realm=\"ntc editor\", charset=\"UTF-8\"".to_string(),
            ));
        }
        send_error(&mut stream, 401, "Authentication required", &headers);
        return;
    }

    let mut extra: Vec<(String, String)> = Vec::new();
    if let Some(cfg) = &server.auth {
        if auth::basic_ok(&req.headers, cfg) && !auth::cookie_ok(&req.headers, &cfg.token) {
            extra.push(("Set-Cookie".to_string(), auth::session_cookie(&cfg.token)));
        }
    }

    // WebSocket terminal: check origin, upgrade and loopback-only gate before
    // completing the 101 handshake.
    if req.path == "/ws/term" {
        if !auth::origin_ok(&req.headers) {
            send_error(
                &mut stream,
                403,
                &t!("cmd.serve.editor_bad_origin"),
                &extra,
            );
            return;
        }
        if !ws::is_upgrade(&req.headers) {
            send_error(&mut stream, 400, "WebSocket upgrade required", &extra);
            return;
        }
        if let Err(err) = server.require_local() {
            send_error(&mut stream, err.status, &err.message, &extra);
            return;
        }
        match ws::WsStream::accept(stream, &req.headers) {
            Ok(session) => term::serve(session, Arc::clone(&server)),
            Err(e) => {
                let _ = e;
            }
        }
        return;
    }

    // Mutating APIs must not be drivable from another origin.
    if is_mutating(&req.method) && !auth::origin_ok(&req.headers) {
        send_error(
            &mut stream,
            403,
            &t!("cmd.serve.editor_bad_origin"),
            &extra,
        );
        return;
    }

    if req.path.starts_with("/api/") {
        let result = dispatch(&req, &server);
        match result {
            Ok(value) => send_json(&mut stream, 200, &value, &extra),
            Err(err) => send_error(&mut stream, err.status, &err.message, &extra),
        }
        return;
    }

    if req.method == "GET" || req.method == "HEAD" {
        if let Err(err) = assets::serve(&mut stream, &req.path, &extra) {
            let _ = err;
        }
        return;
    }

    send_error(
        &mut stream,
        405,
        &t!("cmd.serve.editor_bad_request", req.method),
        &extra,
    );
}

fn is_mutating(method: &str) -> bool {
    matches!(method, "POST" | "PUT" | "PATCH" | "DELETE")
}

fn require_query<'a>(req: &'a HttpRequest, key: &str) -> Result<&'a str, ApiError> {
    req.query(key)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| ApiError::bad_request(t!("cmd.serve.editor_bad_request", format!("missing {}", key))))
}

fn dispatch(req: &HttpRequest, server: &EditorServer) -> ApiResult {
    let method = req.method.as_str();
    match (method, req.path.as_str()) {
        ("GET", "/api/editor/info") => fs_api::info(server),
        ("GET", "/api/theme") => theme_api::get(),
        ("POST", "/api/theme") => theme_api::set(&req.body),

        ("GET", "/api/fs/tree") => fs_api::tree(server, req.query("path").unwrap_or("")),
        ("GET", "/api/fs/file") => fs_api::read_file(server, req),
        ("PUT", "/api/fs/file") => {
            server.require_local()?;
            fs_api::write_file(server, &req.body)
        }
        ("POST", "/api/fs/create") => {
            server.require_local()?;
            fs_api::create(server, &req.body)
        }
        ("POST", "/api/fs/rename") => {
            server.require_local()?;
            fs_api::rename(server, &req.body)
        }
        ("POST", "/api/fs/delete") => {
            server.require_local()?;
            fs_api::delete(server, &req.body)
        }
        ("POST", "/api/fs/copy") => {
            server.require_local()?;
            fs_api::copy(server, &req.body)
        }
        ("GET", "/api/fs/find") => fs_api::find(server, req.query("q").unwrap_or("")),
        ("GET", "/api/fs/stat") => fs_api::stat(server, req),
        ("GET", "/api/search") => {
            let q = req.query("q").unwrap_or("").trim();
            if q.is_empty() {
                Ok(json!({ "results": [] }))
            } else {
                fs_api::search_files(server, q, req.query("dir").unwrap_or(""))
            }
        }

        ("GET", "/api/git/status") => git_api::status(server),
        ("GET", "/api/git/diff") => git_api::diff(server, require_query(req, "path")?),
        ("GET", "/api/git/blame") => git_api::blame(server, require_query(req, "path")?),

        ("GET", "/api/lsp/complete") | ("POST", "/api/lsp/complete") => {
            lsp_api::complete_request(req)
        }
        ("GET", "/api/lsp/hover") | ("POST", "/api/lsp/hover") => lsp_api::hover_request(req),

        ("POST", "/api/exec") => query_api::exec(server, &req.body),
        ("POST", "/api/run") => query_api::run(server, &req.body),

        ("GET", "/api/session") => session_api::get(),
        ("POST", "/api/session") => {
            server.require_local()?;
            session_api::save(&req.body)
        }

        ("POST", "/api/workspace/cd") => {
            server.require_local()?;
            fs_api::workspace_cd(server, &req.body)
        }
        ("GET", "/api/workspace/gosc") => {
            fs_api::gosc(server, req.query("q").unwrap_or(""))
        }

        _ => Err(ApiError::not_found(t!("cmd.serve.editor_not_found"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_decoding_handles_query_escapes() {
        assert_eq!(percent_decode("a%20b+c"), "a b c");
        assert_eq!(percent_decode("C%3A%5Cwork"), "C:\\work");
        assert_eq!(percent_decode("bad%zz"), "bad%zz");
    }

    #[test]
    fn query_parser_keeps_empty_values_and_repeated_last_wins() {
        let q = parse_query("path=src%2Fmain.rs&q=&q=two");
        assert_eq!(q.get("path").map(String::as_str), Some("src/main.rs"));
        assert_eq!(q.get("q").map(String::as_str), Some("two"));
    }

    #[test]
    fn mutating_methods_are_detected() {
        assert!(is_mutating("POST"));
        assert!(is_mutating("PUT"));
        assert!(is_mutating("DELETE"));
        assert!(!is_mutating("GET"));
        assert!(!is_mutating("HEAD"));
    }
}
