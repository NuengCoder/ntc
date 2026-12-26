//! `serve nppt` — PowerPoint viewer web UI.
//!
//! Opens `.pptx` presentations from the served folder and renders their
//! slides on a 1280 x 720 canvas with a dark Office-style UI, thumbnails and
//! a slideshow mode. Read-only: this first phase does not write PPTX files.
//! Same HTTP stack as the other `serve` services; the page is a single
//! embedded HTML file.

pub(crate) mod model;
pub(crate) mod pptx;
pub(crate) mod writer;

use super::share::print_share_block;
use super::tunnel::spawn_cloudflared;
use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info};
use crate::shell::commands::support::net::http::{
    json_ok, parse_query, response_bytes, write_all_retry,
};
use crate::shell::commands::support::net::tokenize;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use writer::UploadedAsset;

const PAGE: &str = include_str!("../assets/nppt_web.html");
const IDLE_SECS: u64 = 15;
const MAX_BODY_BYTES: usize = 96 * 1024 * 1024;
const MAX_UPLOAD_BYTES: usize = 25 * 1024 * 1024;
static UPLOAD_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
struct ServerState {
    root: PathBuf,
    canonical_root: PathBuf,
    web_dir: Option<PathBuf>,
    shutdown: Arc<AtomicBool>,
    allow_write: bool,
    uploads: Arc<Mutex<HashMap<String, UploadedAsset>>>,
}

fn err_json(status: u16, code: &str, message: &str) -> Vec<u8> {
    response_bytes(
        status,
        "application/json",
        serde_json::to_vec(&json!({"error": code, "message": message})).unwrap_or_default(),
    )
}

fn ok_json(v: &Value) -> Vec<u8> {
    json_ok(serde_json::to_vec(v).unwrap_or_default())
}

fn supported_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "pptx" | "pptm" | "ppsx"
    )
}

enum ResolveError {
    InvalidPath,
    NotFound,
}

/// Resolve a relative path inside the served folder and reject traversal.
fn resolve_safe(
    root: &Path,
    canonical_root: &Path,
    rel: &str,
) -> Result<PathBuf, ResolveError> {
    let raw = rel.trim();
    if raw.is_empty() {
        return Err(ResolveError::InvalidPath);
    }
    let p = Path::new(raw);
    if p.is_absolute() {
        return Err(ResolveError::InvalidPath);
    }
    let mut saw_normal = false;
    for comp in p.components() {
        match comp {
            Component::Normal(_) => saw_normal = true,
            _ => return Err(ResolveError::InvalidPath),
        }
    }
    if !saw_normal {
        return Err(ResolveError::InvalidPath);
    }
    let full = root.join(p);
    let canon = match std::fs::canonicalize(&full) {
        Ok(c) => c,
        Err(_) => return Err(ResolveError::NotFound),
    };
    if !canon.starts_with(canonical_root) {
        return Err(ResolveError::InvalidPath);
    }
    if !canon.is_file() {
        return Err(ResolveError::NotFound);
    }
    Ok(canon)
}

fn list_files(root: &Path, writable: bool) -> Vec<Value> {
    let mut files: Vec<(String, String, u64)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root) {
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !supported_ext(&ext) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            files.push((name, ext, size));
        }
    }
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    files
        .into_iter()
        .map(|(name, format, size)| {
            json!({
                "name": name,
                "path": name,
                "format": format,
                "editable": writable,
                "size": size,
            })
        })
        .collect()
}

#[cfg(test)]
fn route_api(state: &ServerState, method: &str, path: &str, query: &str) -> Vec<u8> {
    route_api_body(state, method, path, query, &[])
}

fn route_api_body(state: &ServerState, method: &str, path: &str, query: &str, body: &[u8]) -> Vec<u8> {
    match (method, path) {
        ("GET", "/api/files") => {
            let files = list_files(&state.root, state.allow_write);
            ok_json(&json!({
                "root": state.root.to_string_lossy(),
                "files": files,
                "writable": state.allow_write,
            }))
        }
        ("GET", "/api/presentation") => {
            let q = parse_query(query);
            let Some(rel) = q.get("path").map(|s| s.as_str()) else {
                return err_json(400, "missing_path", "path is required");
            };
            let full = match resolve_safe(&state.root, &state.canonical_root, rel) {
                Ok(p) => p,
                Err(ResolveError::InvalidPath) => {
                    return err_json(400, "invalid_path", "That path is not allowed");
                }
                Err(ResolveError::NotFound) => {
                    return err_json(404, "not_found", "That file is not in the served folder");
                }
            };
            let ext = full
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !supported_ext(&ext) {
                return err_json(400, "unsupported_format", "Open PPTX files only");
            }
            let name = full
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            match pptx::load_presentation(&full) {
                Ok(pres) => ok_json(&json!({
                    "path": rel,
                    "name": name,
                    "format": "pptx",
                    "presentation": pres,
                })),
                Err(e) => err_json(422, "load_failed", &e),
            }
        }
        ("GET", "/api/asset") => {
            let q = parse_query(query);
            let Some(rel) = q.get("path").map(|s| s.as_str()) else {
                return err_json(400, "missing_path", "path is required");
            };
            let Some(id) = q.get("id").map(|s| s.as_str()) else {
                return err_json(400, "missing_id", "id is required");
            };
            let full = match resolve_safe(&state.root, &state.canonical_root, rel) {
                Ok(p) => p,
                Err(ResolveError::InvalidPath) => {
                    return err_json(400, "invalid_path", "That path is not allowed");
                }
                Err(ResolveError::NotFound) => {
                    return err_json(404, "not_found", "That file is not in the served folder");
                }
            };
            if id.starts_with("upload:") {
                let uploads = state.uploads.lock().unwrap();
                if let Some(up) = uploads.get(id) {
                    return response_bytes(200, &up.mime, up.bytes.clone());
                }
                return err_json(404, "asset_not_found", "Uploaded image not found");
            }
            match pptx::read_asset(&full, id) {
                Ok((bytes, mime)) => response_bytes(200, &mime, bytes),
                Err(e) => err_json(404, "asset_not_found", &e),
            }
        }
        ("POST", "/api/save") => {
            if !state.allow_write {
                return err_json(403, "write_disabled", "Saving needs --allow-write");
            }
            let q = parse_query(query);
            let Some(rel) = q.get("path").map(|s| s.as_str()) else {
                return err_json(400, "missing_path", "path is required");
            };
            let full = match resolve_safe(&state.root, &state.canonical_root, rel) {
                Ok(p) => p,
                Err(ResolveError::InvalidPath) => {
                    return err_json(400, "invalid_path", "That path is not allowed");
                }
                Err(ResolveError::NotFound) => {
                    return err_json(404, "not_found", "That file is not in the served folder");
                }
            };
            let ext = full
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(ext.as_str(), "pptx" | "pptm" | "ppsx") {
                return err_json(400, "unsupported_format", "Save PPTX files only");
            }
            let Ok(root) = serde_json::from_slice::<Value>(body) else {
                return err_json(400, "bad_json", "Request body must be JSON");
            };
            let Some(pres_val) = root.get("presentation").cloned() else {
                return err_json(400, "missing_presentation", "presentation is required");
            };
            let pres: model::Presentation = match serde_json::from_value(pres_val) {
                Ok(p) => p,
                Err(e) => return err_json(400, "bad_presentation", &format!("Invalid presentation data: {}", e)),
            };
            let uploads = state.uploads.lock().unwrap().clone();
            match writer::save_presentation(&full, &pres, &uploads) {
                Ok(()) => ok_json(&json!({
                    "ok": true,
                    "path": rel,
                    "slides": pres.slides.len(),
                })),
                Err(e) => err_json(422, "save_failed", &e),
            }
        }
        ("POST", "/api/upload") => {
            if !state.allow_write {
                return err_json(403, "write_disabled", "Uploads need --allow-write");
            }
            let q = parse_query(query);
            if let Some(rel) = q.get("path").map(|s| s.as_str()) {
                if let Err(e) = resolve_safe(&state.root, &state.canonical_root, rel) {
                    return match e {
                        ResolveError::InvalidPath => err_json(400, "invalid_path", "That path is not allowed"),
                        ResolveError::NotFound => err_json(404, "not_found", "That file is not in the served folder"),
                    };
                }
            }
            if body.is_empty() {
                return err_json(400, "empty_upload", "Image data is empty");
            }
            if body.len() > MAX_UPLOAD_BYTES {
                return err_json(413, "too_large", "Image is too large (25 MB limit)");
            }
            let ext = q
                .get("ext")
                .map(|s| s.trim().trim_start_matches('.').to_ascii_lowercase())
                .unwrap_or_default();
            let (ext, mime) = match ext.as_str() {
                "png" => ("png", "image/png"),
                "jpg" | "jpeg" => ("jpg", "image/jpeg"),
                "gif" => ("gif", "image/gif"),
                "webp" => ("webp", "image/webp"),
                _ => return err_json(400, "unsupported_image", "Use PNG, JPG, GIF or WebP images"),
            };
            let seq = UPLOAD_SEQ.fetch_add(1, Ordering::Relaxed);
            let id = format!("upload:img_{}_{}.{}", std::process::id(), seq, ext);
            state.uploads.lock().unwrap().insert(
                id.clone(),
                UploadedAsset {
                    bytes: body.to_vec(),
                    mime: mime.to_string(),
                    ext: ext.to_string(),
                },
            );
            ok_json(&json!({"id": id, "mime": mime, "size": body.len()}))
        }
        _ => err_json(404, "not_found", "Unknown nppt endpoint"),
    }
}

fn serve_static(state: &ServerState, path: &str, is_head: bool) -> Vec<u8> {
    if path == "/" || path == "/index.html" {
        if let Some(dir) = &state.web_dir {
            let fp = dir.join("index.html");
            if let Ok(data) = std::fs::read(&fp) {
                if is_head {
                    return format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                        data.len()
                    )
                    .into_bytes();
                }
                return response_bytes(200, "text/html; charset=utf-8", data);
            }
        }
        let data = PAGE.as_bytes().to_vec();
        if is_head {
            return format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
                data.len()
            )
            .into_bytes();
        }
        return response_bytes(200, "text/html; charset=utf-8", data);
    }
    if path == "/favicon.ico" {
        return response_bytes(204, "image/x-icon", Vec::new());
    }
    response_bytes(404, "text/plain", b"404 Not Found".to_vec())
}

fn read_body_capped(reader: &mut BufReader<TcpStream>, len: u64) -> std::io::Result<Option<Vec<u8>>> {
    if len as usize > MAX_BODY_BYTES {
        return Ok(None);
    }
    let mut buf = vec![0u8; len as usize];
    reader.read_exact(&mut buf)?;
    Ok(Some(buf))
}

fn handle_connection(stream: TcpStream, state: ServerState) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(IDLE_SECS)));
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    match reader.read_line(&mut request_line) {
        Ok(0) | Err(_) => return,
        Ok(_) => {}
    }
    let request_line = request_line.trim().to_string();
    if request_line.is_empty() {
        return;
    }
    let parts: Vec<&str> = request_line.splitn(3, ' ').collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0].to_string();
    let full_path = parts[1].to_string();
    let (path, query) = full_path
        .split_once('?')
        .unwrap_or((full_path.as_str(), ""));
    let path = path.to_string();
    let query = query.to_string();

    let mut content_length: u64 = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() {
            return;
        }
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = Vec::new();
    if method == "POST" {
        match read_body_capped(&mut reader, content_length) {
            Ok(Some(b)) => body = b,
            Ok(None) => {
                let resp = err_json(413, "too_large", "Request body is too large");
                let _ = write_all_retry(reader.get_mut(), &resp);
                return;
            }
            Err(_) => {
                let resp = err_json(400, "bad_request", "Cannot read request body");
                let _ = write_all_retry(reader.get_mut(), &resp);
                return;
            }
        }
    }
    if state.shutdown.load(Ordering::Relaxed) {
        return;
    }

    let bytes = if path.starts_with("/api/") {
        route_api_body(&state, &method, &path, &query, &body)
    } else if method == "GET" || method == "HEAD" {
        serve_static(&state, &path, method == "HEAD")
    } else {
        response_bytes(405, "text/plain", b"405 Method Not Allowed".to_vec())
    };
    let _ = write_all_retry(reader.get_mut(), &bytes);
}

fn print_nppt_serve_help() {
    println!("{}", t!("cmd.serve.nppt_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.nppt_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!("  {}", t!("cmd.serve.help_port"));
    println!("  {}", t!("cmd.serve.nppt_help_allow_write"));
    println!("  {}", t!("cmd.serve.help_bind"));
    println!("  {}", t!("cmd.serve.help_tunnel"));
    println!("  {}", t!("cmd.serve.help_share"));
    println!("  {}", t!("cmd.serve.help_qr"));
    println!("  {}", t!("cmd.serve.help_no_qr"));
    println!("  {}", t!("cmd.serve.help_web_dir"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.example_nppt_default"));
    println!("  {}", t!("cmd.serve.example_nppt_port"));
    println!("  {}", t!("cmd.serve.example_nppt_dir"));
}

pub fn cmd_serve_nppt(args: &str, nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if crate::shell::commands::support::args::is_help_request(&tokens) {
        print_nppt_serve_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Nppt);
    let mut bind = Config::global_get_serve_bind(ServeService::Nppt);
    let mut use_tunnel = false;
    let mut share_mode = false;
    let mut share_path: Option<String> = None;
    let mut no_qr = false;
    let mut want_qr = false;
    let mut allow_write = false;
    let mut web_dir = String::new();
    let mut root_arg: Option<String> = None;

    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "help" | "--help" | "-h" => {
                print_nppt_serve_help();
                return Ok(false);
            }
            "-p" | "--port" => {
                i += 1;
                port = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_port")))?
                    .parse()
                    .map_err(|_| anyhow::anyhow!("{}", t!("cmd.serve.invalid_port")))?;
            }
            "-b" | "--bind" => {
                i += 1;
                bind = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_bind")))?
                    .clone();
            }
            "-t" | "--tunnel" => use_tunnel = true,
            "--allow-write" | "--write" => allow_write = true,
            "--share" => {
                share_mode = true;
                if let Some(next) = tokens.get(i + 1) {
                    if !next.starts_with('-') && root_arg.is_some() {
                        share_path = Some(next.clone());
                        i += 1;
                    }
                }
            }
            "--qr" => {
                want_qr = true;
                share_mode = true;
            }
            "--no-qr" => no_qr = true,
            "-w" | "--web-dir" => {
                i += 1;
                web_dir = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_dir")))?
                    .clone();
            }
            "--auth" => {
                anyhow::bail!("{}", t!("cmd.serve.nppt_no_auth"));
            }
            "--spa" => {
                anyhow::bail!(
                    "{} (`serve nppt` is always an SPA)",
                    t!("cmd.serve.unknown_option", tokens[i])
                );
            }
            "--" => break,
            other => {
                if let Ok(p) = other.parse::<u16>() {
                    port = p;
                } else if other.starts_with('-') {
                    anyhow::bail!("{}", t!("cmd.serve.unknown_option", other));
                } else if root_arg.is_none() {
                    root_arg = Some(other.to_string());
                } else {
                    anyhow::bail!("{}", t!("cmd.serve.unknown_option", other));
                }
            }
        }
        i += 1;
    }

    let root = match root_arg {
        Some(dir) => {
            let expanded = crate::utils::paths::expand_path_str(&dir);
            let p = PathBuf::from(&expanded);
            let full = if p.is_absolute() {
                p
            } else {
                nav.current_path().join(p)
            };
            if !full.is_dir() {
                print_error(&t!("cmd.serve.nppt_no_dir", dir));
                return Ok(false);
            }
            full
        }
        None => nav.current_path().to_path_buf(),
    };
    let canonical_root = std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
    let web = if web_dir.is_empty() {
        None
    } else {
        Some(PathBuf::from(web_dir))
    };
    let shutdown = Arc::new(AtomicBool::new(false));
    let state = ServerState {
        root: root.clone(),
        canonical_root,
        web_dir: web,
        shutdown: shutdown.clone(),
        allow_write,
        uploads: Arc::new(Mutex::new(HashMap::new())),
    };

    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&format!(
        "{} ({})",
        t!("cmd.serve.nppt_serving", root.display()),
        format!("http://{}", addr).cyan()
    ));
    if share_mode {
        print_share_block(port, &bind, share_path.as_deref(), !no_qr || want_qr);
    }
    if use_tunnel {
        spawn_cloudflared(port);
    }
    crate::shell::commands::init_ctrlc_handler();
    crate::shell::commands::register_shutdown_flag(shutdown.clone());
    listener.set_nonblocking(true)?;

    while !shutdown.load(std::sync::atomic::Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let st = state.clone();
                std::thread::spawn(move || handle_connection(stream, st));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => print_error(&format!("Accept: {}", e)),
        }
    }
    print_info(&t!("cmd.serve.stopped"));
    crate::shell::commands::unregister_shutdown_flag(&shutdown);
    crate::shell::commands::init_ctrlc_handler();
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_state(root: &Path) -> ServerState {
        let root = root.to_path_buf();
        let canonical_root = std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
        ServerState {
            root,
            canonical_root,
            web_dir: None,
            shutdown: Arc::new(AtomicBool::new(false)),
            allow_write: false,
            uploads: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn parse_resp(bytes: &[u8]) -> (u16, Value) {
        let text = String::from_utf8_lossy(bytes);
        let status: u16 = text
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let body = text
            .split_once("\r\n\r\n")
            .map(|(_, b)| b)
            .unwrap_or("");
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    }

    #[test]
    fn static_page_is_served() {
        let dir = tempfile::tempdir().unwrap();
        let state = test_state(dir.path());
        let page = serve_static(&state, "/", false);
        let text = String::from_utf8_lossy(&page);
        assert!(text.starts_with("HTTP/1.1 200 OK"));
        assert!(text.contains("ntc nppt"));
    }

    #[test]
    fn rejects_traversal_and_unsupported_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("note.txt"), "hello").unwrap();
        let state = test_state(dir.path());
        let (st, v) = parse_resp(&route_api(
            &state,
            "GET",
            "/api/presentation",
            "path=../report.pptx",
        ));
        assert_eq!(st, 400, "{:?}", v);
        let (st, v) = parse_resp(&route_api(
            &state,
            "GET",
            "/api/presentation",
            "path=/etc/passwd",
        ));
        assert_eq!(st, 400, "{:?}", v);
        let (st, v) = parse_resp(&route_api(
            &state,
            "GET",
            "/api/presentation",
            "path=note.txt",
        ));
        assert_eq!(st, 400, "{:?}", v);
        let (st, v) = parse_resp(&route_api(&state, "GET", "/api/presentation", "path=missing.pptx"));
        assert_eq!(st, 404, "{:?}", v);
        let (st, v) = parse_resp(&route_api(&state, "GET", "/api/asset", "path=note.txt&id=ppt/media/x.png"));
        assert!(st == 400 || st == 404, "{:?}", v);
    }

    #[test]
    fn parses_report_pptx_when_present() {
        let path = Path::new("report.pptx");
        if !path.exists() {
            return;
        }
        let pres = pptx::load_presentation(path).expect("parse report.pptx");
        assert_eq!(pres.slides.len(), 28);
        assert!((pres.width - 1280.0).abs() < 0.01);
        assert!((pres.height - 720.0).abs() < 0.01);
        assert!(!pres.assets.is_empty());

        let slide1 = &pres.slides[0];
        let title = slide1
            .shapes
            .iter()
            .find_map(|s| s.text.as_ref())
            .expect("slide 1 has text");
        assert!(!title.paragraphs.is_empty());
        assert!(slide1.shapes.iter().any(|s| s.kind == "image"));
        // Slide 28 has nested groups flattened into shapes and links.
        let last = pres.slides.last().unwrap();
        assert!(last
            .shapes
            .iter()
            .filter_map(|s| s.text.as_ref())
            .flat_map(|t| t.paragraphs.iter())
            .flat_map(|p| p.runs.iter())
            .any(|r| r.link.as_deref() == Some("https://nuengcoder.github.io/ADOPLAY")));
        // Rounded rectangles carry a radius, and pictures keep their crop.
        assert!(pres
            .slides
            .iter()
            .flat_map(|s| s.shapes.iter())
            .any(|s| s.radius.unwrap_or(0.0) > 0.0));
        assert!(pres
            .slides
            .iter()
            .flat_map(|s| s.shapes.iter())
            .filter_map(|s| s.image.as_ref())
            .any(|img| img.crop.is_some()));
    }

    #[test]
    fn serves_presentation_and_asset_from_report() {
        if !Path::new("report.pptx").exists() {
            return;
        }
        let state = test_state(Path::new("."));
        let (st, v) = parse_resp(&route_api(
            &state,
            "GET",
            "/api/presentation",
            "path=report.pptx",
        ));
        assert_eq!(st, 200, "{:?}", v);
        assert_eq!(v["presentation"]["slides"].as_array().unwrap().len(), 28);
        let asset = v["presentation"]["assets"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone();
        let query = format!("path=report.pptx&id={}", asset.replace('/', "%2F"));
        let resp = route_api(&state, "GET", "/api/asset", &query);
        let text = String::from_utf8_lossy(&resp);
        assert!(text.starts_with("HTTP/1.1 200 OK"));
        assert!(text.contains("Content-Type: image/png"));
        let (st, _) = parse_resp(&route_api(
            &state,
            "GET",
            "/api/asset",
            "path=report.pptx&id=ppt/media/../slides/slide1.xml",
        ));
        assert_eq!(st, 404);
    }

    #[test]
    fn read_only_blocks_save_and_upload() {
        let dir = tempfile::tempdir().unwrap();
        let state = test_state(dir.path());
        let (st, v) = parse_resp(&route_api_body(
            &state,
            "POST",
            "/api/save",
            "path=x.pptx",
            b"{}",
        ));
        assert_eq!(st, 403, "{:?}", v);
        let (st, v) = parse_resp(&route_api_body(
            &state,
            "POST",
            "/api/upload",
            "ext=png",
            b"png",
        ));
        assert_eq!(st, 403, "{:?}", v);
        let (st, v) = parse_resp(&route_api(&state, "GET", "/api/files", ""));
        assert_eq!(st, 200, "{:?}", v);
        assert_eq!(v["writable"], false);
    }

    #[test]
    fn writable_state_saves_edits_and_uploads() {
        if !Path::new("report.pptx").exists() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let copy = dir.path().join("copy.pptx");
        std::fs::copy("report.pptx", &copy).unwrap();
        let mut state = test_state(dir.path());
        state.allow_write = true;

        let (st, v) = parse_resp(&route_api(&state, "GET", "/api/files", ""));
        assert_eq!(st, 200, "{:?}", v);
        assert_eq!(v["writable"], true);
        assert_eq!(v["files"][0]["editable"], true);

        let png = b"\x89PNG\r\n\x1a\nfake".to_vec();
        let (st, up) = parse_resp(&route_api_body(
            &state,
            "POST",
            "/api/upload",
            "path=copy.pptx&ext=png",
            &png,
        ));
        assert_eq!(st, 200, "{:?}", up);
        let upload_id = up["id"].as_str().unwrap().to_string();
        let asset_resp = route_api(
            &state,
            "GET",
            "/api/asset",
            &format!("path=copy.pptx&id={}", upload_id.replace(':', "%3A")),
        );
        assert!(String::from_utf8_lossy(&asset_resp).starts_with("HTTP/1.1 200 OK"));

        let mut pres = pptx::load_presentation(&copy).unwrap();
        pres.slides[0].background = Some("#102030".into());
        pres.slides[0].shapes[0].geom = "ellipse".into();
        pres.slides[0].shapes[0].rotation = 30.0;
        pres.slides[0].shapes[0].link = Some("https://example.com".into());
        let mut replaced_image = false;
        for slide in pres.slides.iter_mut() {
            for shape in slide.shapes.iter_mut() {
                if shape.kind == "image" {
                    if let Some(img) = shape.image.as_mut() {
                        img.asset = upload_id.clone();
                        img.crop = None;
                        replaced_image = true;
                        break;
                    }
                }
            }
            if replaced_image {
                break;
            }
        }
        assert!(replaced_image, "report.pptx has images");

        let body = serde_json::to_vec(&json!({ "presentation": pres })).unwrap();
        let (st, v) = parse_resp(&route_api_body(
            &state,
            "POST",
            "/api/save",
            "path=copy.pptx",
            &body,
        ));
        assert_eq!(st, 200, "{:?}", v);

        let saved = pptx::load_presentation(&copy).unwrap();
        assert_eq!(saved.slides.len(), 28);
        assert_eq!(saved.slides[0].background.as_deref(), Some("#102030"));
        let sh = &saved.slides[0].shapes[0];
        assert_eq!(sh.geom, "ellipse");
        assert!((sh.rotation - 30.0).abs() < 0.01);
        assert_eq!(sh.link.as_deref(), Some("https://example.com"));
        assert!(saved
            .slides
            .iter()
            .flat_map(|s| s.shapes.iter())
            .filter_map(|s| s.image.as_ref())
            .any(|img| img.asset.starts_with("ppt/media/") && img.asset.contains("img_")));
    }
}
