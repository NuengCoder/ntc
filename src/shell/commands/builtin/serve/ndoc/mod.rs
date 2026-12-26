//! `serve ndoc` — document editor web UI (Word style).
//!
//! Opens and creates DOCX, HTML, Markdown and TXT documents in the served
//! folder. Editing and saving need `--allow-write`. Same HTTP stack as the
//! other `serve` services; the page is a single embedded HTML file.

pub(crate) mod doc;
pub(crate) mod docx;
pub(crate) mod model;
pub(crate) mod webformats;

use self::model::{normalize_model, validate_and_normalize_assets, DocModel};
use self::webformats::{canonical_format, load_document, new_document, serialize_document, supported_ext};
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
use std::io::{BufRead, BufReader, Read};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

const PAGE: &str = include_str!("../assets/ndoc_web.html");
// Request body limit. Images are capped at 64 MB of raw bytes in the model,
// which is about 85 MB once base64-encoded inside the JSON request body.
const MAX_BODY_BYTES: usize = 96 * 1024 * 1024;
const IDLE_SECS: u64 = 15;

/// UI strings sent to the browser with `/api/files` so save validation and
/// warning messages use the active language pack.
const UI_KEYS: &[&str] = &[
    "cmd.serve.ndoc_ui_loading",
    "cmd.serve.ndoc_ui_loaded",
    "cmd.serve.ndoc_ui_load_failed",
    "cmd.serve.ndoc_ui_saving",
    "cmd.serve.ndoc_ui_saved",
    "cmd.serve.ndoc_ui_save_failed",
    "cmd.serve.ndoc_ui_saving_needs_write",
    "cmd.serve.ndoc_ui_created",
    "cmd.serve.ndoc_ui_create_failed",
    "cmd.serve.ndoc_ui_read_only_new",
    "cmd.serve.ndoc_ui_name_required",
    "cmd.serve.ndoc_ui_no_files",
    "cmd.serve.ndoc_ui_list_failed",
    "cmd.serve.ndoc_ui_folder",
    "cmd.serve.ndoc_ui_image_type_only",
    "cmd.serve.ndoc_ui_image_too_large",
    "cmd.serve.ndoc_ui_images_total_limit",
    "cmd.serve.ndoc_ui_image_read_failed",
    "cmd.serve.ndoc_ui_image_invalid",
    "cmd.serve.ndoc_ui_image_load_failed",
    "cmd.serve.ndoc_ui_image_file_read_failed",
    "cmd.serve.ndoc_ui_image_inserted",
    "cmd.serve.ndoc_ui_image_replaced",
    "cmd.serve.ndoc_ui_image_updated",
    "cmd.serve.ndoc_ui_unsaved_confirm",
    "cmd.serve.ndoc_ui_click_in_document",
    "cmd.serve.ndoc_ui_place_cursor",
    "cmd.serve.ndoc_ui_nothing_undo",
    "cmd.serve.ndoc_ui_nothing_redo",
    "cmd.serve.ndoc_ui_undo",
    "cmd.serve.ndoc_ui_redo",
    "cmd.serve.ndoc_ui_page_layout_updated",
    "cmd.serve.ndoc_ui_column_width_updated",
];

fn ndoc_ui_i18n() -> Value {
    let mut map = serde_json::Map::new();
    for key in UI_KEYS {
        let short = key.strip_prefix("cmd.serve.ndoc_ui_").unwrap_or(key);
        map.insert(short.to_string(), Value::String(t!(*key)));
    }
    Value::Object(map)
}

#[derive(Clone)]
struct ServerState {
    root: PathBuf,
    canonical_root: PathBuf,
    web_dir: Option<PathBuf>,
    shutdown: Arc<AtomicBool>,
    allow_write: bool,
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

enum ResolveError {
    InvalidPath,
    NotFound,
}

/// Resolve a user-supplied relative path inside the served folder.
///
/// Only plain relative paths made of normal components are allowed, and the
/// canonical target must stay under the served folder (so symlinks cannot
/// escape). Invalid paths and missing files are reported separately so the
/// API can return 400 vs 404.
fn resolve_safe(
    root: &Path,
    canonical_root: &Path,
    rel: &str,
) -> Result<PathBuf, ResolveError> {
    let raw = rel.trim();
    if raw.is_empty() {
        return Err(ResolveError::InvalidPath);
    }
    // Absolute paths (including drive-prefixed Windows paths) are rejected
    // before trying to join them.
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

/// Write `bytes` to a temporary file next to `target`, then rename it into
/// place. Falls back to a copy on platforms where rename cannot replace an
/// existing file.
fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let file_name = target
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "document".to_string());
    let mut tmp = parent.join(format!(
        ".{}.{}.tmp",
        file_name,
        std::process::id()
    ));
    let mut n = 0u32;
    while tmp.exists() {
        n += 1;
        tmp = parent.join(format!(
            ".{}.{}.{}.tmp",
            file_name,
            std::process::id(),
            n
        ));
    }
    std::fs::write(&tmp, bytes).map_err(|e| format!("{}", e))?;
    if std::fs::rename(&tmp, target).is_err() {
        let copy_res = std::fs::copy(&tmp, target).map_err(|e| format!("{}", e));
        let _ = std::fs::remove_file(&tmp);
        copy_res?;
    }
    Ok(())
}

fn list_files(root: &Path) -> Vec<Value> {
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
            files.push((name, canonical_format(&ext).to_string(), size));
        }
    }
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    files
        .into_iter()
        .map(|(name, format, size)| {
            json!({"name": name, "path": name, "format": format, "editable": true, "size": size})
        })
        .collect()
}

fn route_api(state: &ServerState, method: &str, path: &str, query: &str, body: &[u8]) -> Vec<u8> {
    match (method, path) {
        ("GET", "/api/files") => {
            let files = list_files(&state.root);
            ok_json(&json!({
                "root": state.root.to_string_lossy(),
                "files": files,
                "writable": state.allow_write,
                "i18n": ndoc_ui_i18n(),
            }))
        }
        ("GET", "/api/doc") => {
            let q = parse_query(query);
            let Some(rel) = q.get("path").map(|s| s.as_str()) else {
                return err_json(400, "missing_path", &t!("cmd.serve.ndoc_msg_path_required"));
            };
            let full = match resolve_safe(&state.root, &state.canonical_root, rel) {
                Ok(p) => p,
                Err(ResolveError::InvalidPath) => {
                    return err_json(400, "invalid_path", &t!("cmd.serve.ndoc_msg_path_not_allowed"));
                }
                Err(ResolveError::NotFound) => {
                    return err_json(404, "not_found", &t!("cmd.serve.ndoc_msg_not_found"));
                }
            };
            let ext = full
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !supported_ext(&ext) {
                return err_json(400, "unsupported_format", &t!("cmd.serve.ndoc_msg_open_only"));
            }
            let name = full
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            match load_document(&full) {
                Ok((doc, warnings)) => ok_json(&json!({
                    "path": rel,
                    "name": name,
                    "format": doc.format,
                    "editable": true,
                    "writable": state.allow_write,
                    "warnings": warnings,
                    "doc": doc,
                })),
                Err(e) => err_json(422, "load_failed", &e),
            }
        }
        ("POST", "/api/new") => {
            if !state.allow_write {
                return err_json(403, "write_disabled", &t!("cmd.serve.ndoc_msg_create_disabled"));
            }
            let Ok(v) = serde_json::from_slice::<Value>(body) else {
                return err_json(400, "bad_request", &t!("cmd.serve.ndoc_msg_bad_json"));
            };
            let raw_name = v
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if raw_name.is_empty() {
                return err_json(400, "missing_name", &t!("cmd.serve.ndoc_msg_name_required"));
            }
            if raw_name.starts_with('.')
                || raw_name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
                || raw_name.contains("..")
            {
                return err_json(400, "invalid_name", &t!("cmd.serve.ndoc_msg_name_not_allowed"));
            }
            let req_fmt = v
                .get("format")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .trim_start_matches('.')
                .to_ascii_lowercase();
            let name_path = Path::new(&raw_name);
            let name_ext = name_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let (file_name, ext) = if !name_ext.is_empty() {
                if !supported_ext(&name_ext) {
                    return err_json(400, "unsupported_format", &t!("cmd.serve.ndoc_msg_create_only"));
                }
                (raw_name.clone(), name_ext)
            } else {
                let fmt = if req_fmt.is_empty() {
                    "docx".to_string()
                } else {
                    req_fmt
                };
                if !supported_ext(&fmt) {
                    return err_json(400, "unsupported_format", &t!("cmd.serve.ndoc_msg_create_only"));
                }
                (format!("{}.{}", raw_name, fmt), fmt)
            };
            let full = state.root.join(&file_name);
            if full.exists() {
                return err_json(409, "exists", &t!("cmd.serve.ndoc_msg_exists"));
            }
            let doc = new_document(&ext);
            let bytes = match serialize_document(&ext, &doc) {
                Ok((b, _warnings)) => b,
                Err(e) => return err_json(400, "serialize_failed", &e),
            };
            if let Err(e) = write_atomic(&full, &bytes) {
                return err_json(
                    500,
                    "write_failed",
                    &t!("cmd.serve.ndoc_msg_write_failed", e),
                );
            }
            ok_json(&json!({"ok": true, "path": file_name, "format": canonical_format(&ext)}))
        }
        ("POST", "/api/save") => {
            if !state.allow_write {
                return err_json(403, "write_disabled", &t!("cmd.serve.ndoc_msg_save_disabled"));
            }
            let Ok(v) = serde_json::from_slice::<Value>(body) else {
                return err_json(400, "bad_request", &t!("cmd.serve.ndoc_msg_bad_json"));
            };
            let Some(rel) = v.get("path").and_then(Value::as_str) else {
                return err_json(400, "missing_path", &t!("cmd.serve.ndoc_msg_path_required"));
            };
            let full = match resolve_safe(&state.root, &state.canonical_root, rel) {
                Ok(p) => p,
                Err(ResolveError::InvalidPath) => {
                    return err_json(400, "invalid_path", &t!("cmd.serve.ndoc_msg_path_not_allowed"));
                }
                Err(ResolveError::NotFound) => {
                    return err_json(404, "not_found", &t!("cmd.serve.ndoc_msg_not_found"));
                }
            };
            let ext = full
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !supported_ext(&ext) {
                return err_json(400, "read_only", &t!("cmd.serve.ndoc_msg_save_only"));
            }
            let Some(doc_val) = v.get("doc") else {
                return err_json(400, "missing_doc", &t!("cmd.serve.ndoc_msg_doc_required"));
            };
            let Ok(mut doc) = serde_json::from_value::<DocModel>(doc_val.clone()) else {
                return err_json(400, "bad_doc", &t!("cmd.serve.ndoc_msg_invalid_doc"));
            };
            normalize_model(&mut doc, canonical_format(&ext));
            if let Err(e) = validate_and_normalize_assets(&mut doc) {
                return err_json(400, "invalid_asset", &e);
            }
            let (bytes, warnings) = match serialize_document(&ext, &doc) {
                Ok(b) => b,
                Err(e) => return err_json(400, "serialize_failed", &e),
            };
            if let Err(e) = write_atomic(&full, &bytes) {
                return err_json(
                    500,
                    "write_failed",
                    &t!("cmd.serve.ndoc_msg_write_failed", e),
                );
            }
            ok_json(&json!({"ok": true, "path": rel, "saved": full.to_string_lossy(), "warnings": warnings}))
        }
        _ => err_json(404, "not_found", &t!("cmd.serve.ndoc_msg_unknown_endpoint")),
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
                let resp = err_json(413, "too_large", &t!("cmd.serve.ndoc_msg_payload_too_large"));
                let _ = write_all_retry(reader.get_mut(), &resp);
                return;
            }
            Err(_) => {
                let resp = err_json(400, "bad_request", &t!("cmd.serve.ndoc_msg_bad_request"));
                let _ = write_all_retry(reader.get_mut(), &resp);
                return;
            }
        }
    }
    if state.shutdown.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let bytes = if path.starts_with("/api/") {
        route_api(&state, &method, &path, &query, &body)
    } else if method == "GET" || method == "HEAD" {
        serve_static(&state, &path, method == "HEAD")
    } else {
        response_bytes(405, "text/plain", b"405 Method Not Allowed".to_vec())
    };
    let _ = write_all_retry(reader.get_mut(), &bytes);
}

fn print_ndoc_serve_help() {
    println!("{}", t!("cmd.serve.ndoc_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.ndoc_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!("  {}", t!("cmd.serve.help_port"));
    println!("  {}", t!("cmd.serve.ndoc_help_allow_write"));
    println!("  {}", t!("cmd.serve.help_bind"));
    println!("  {}", t!("cmd.serve.help_tunnel"));
    println!("  {}", t!("cmd.serve.help_share"));
    println!("  {}", t!("cmd.serve.help_qr"));
    println!("  {}", t!("cmd.serve.help_no_qr"));
    println!("  {}", t!("cmd.serve.help_web_dir"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.example_ndoc_default"));
    println!("  {}", t!("cmd.serve.example_ndoc_port"));
    println!("  {}", t!("cmd.serve.example_ndoc_dir"));
    println!("  {}", t!("cmd.serve.example_ndoc_write"));
}

pub fn cmd_serve_ndoc(args: &str, nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if crate::shell::commands::support::args::is_help_request(&tokens) {
        print_ndoc_serve_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Ndoc);
    let mut bind = Config::global_get_serve_bind(ServeService::Ndoc);
    let mut use_tunnel = false;
    let mut share_mode = false;
    let mut share_path: Option<String> = None;
    let mut no_qr = false;
    let mut want_qr = false;
    let mut web_dir = String::new();
    let mut allow_write = false;
    let mut root_arg: Option<String> = None;

    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "help" | "--help" | "-h" => {
                print_ndoc_serve_help();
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
                anyhow::bail!("{}", t!("cmd.serve.ndoc_no_auth"));
            }
            "--spa" => {
                anyhow::bail!(
                    "{} (`serve ndoc` is always an SPA)",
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
                print_error(&t!("cmd.serve.ndoc_no_dir", dir));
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
    };

    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&format!(
        "{} ({})",
        t!("cmd.serve.ndoc_serving", root.display()),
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

    fn test_state(dir: &Path) -> ServerState {
        let root = dir.to_path_buf();
        let canonical_root = std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
        ServerState {
            root,
            canonical_root,
            web_dir: None,
            shutdown: Arc::new(AtomicBool::new(false)),
            allow_write: true,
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
    fn read_only_blocks_new_and_save() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = test_state(dir.path());
        st.allow_write = false;
        let (status, v) = parse_resp(&route_api(
            &st,
            "POST",
            "/api/new",
            "",
            br#"{"name":"a","format":"docx"}"#,
        ));
        assert_eq!(status, 403);
        assert_eq!(v["error"], "write_disabled");
        let (status, _) = parse_resp(&route_api(
            &st,
            "POST",
            "/api/save",
            "",
            br#"{"path":"a.docx","doc":{"blocks":[]}}"#,
        ));
        assert_eq!(status, 403);
    }

    #[test]
    fn creates_and_saves_txt_and_roundtrips() {
        let dir = tempfile::tempdir().unwrap();
        let st = test_state(dir.path());
        let (status, v) = parse_resp(&route_api(
            &st,
            "POST",
            "/api/new",
            "",
            br#"{"name":"note","format":"txt"}"#,
        ));
        assert_eq!(status, 200, "{:?}", v);
        assert_eq!(v["path"], "note.txt");

        let doc = json!({
            "version": 1,
            "format": "txt",
            "page": {},
            "blocks": [
                {"type":"paragraph","id":"p1","style":"normal","align":"left","runs":[{"text":"Hello","style":{}}]},
                {"type":"paragraph","id":"p2","style":"normal","align":"left","runs":[{"text":"World","style":{}}]}
            ],
            "assets": {}
        });
        let body = serde_json::to_vec(&json!({"path":"note.txt","doc":doc})).unwrap();
        let (status, v) = parse_resp(&route_api(&st, "POST", "/api/save", "", &body));
        assert_eq!(status, 200, "{:?}", v);
        let text = std::fs::read_to_string(dir.path().join("note.txt")).unwrap();
        assert_eq!(text, "Hello\nWorld\n");

        let (status, v) = parse_resp(&route_api(&st, "GET", "/api/doc", "path=note.txt", &[]));
        assert_eq!(status, 200, "{:?}", v);
        let blocks = v["doc"]["blocks"].as_array().unwrap();
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0]["runs"][0]["text"], "Hello");
        let leftovers: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temporary files left behind");
    }

    #[test]
    fn path_errors_distinguish_invalid_missing_and_unsupported() {
        let dir = tempfile::tempdir().unwrap();
        let st = test_state(dir.path());
        std::fs::write(dir.path().join("ok.txt"), "hello").unwrap();
        std::fs::write(dir.path().join("tool.exe"), "x").unwrap();

        let (status, v) = parse_resp(&route_api(&st, "GET", "/api/doc", "path=../ok.txt", &[]));
        assert_eq!(status, 400, "{:?}", v);
        assert_eq!(v["error"], "invalid_path");

        let (status, v) = parse_resp(&route_api(&st, "GET", "/api/doc", "path=/etc/passwd", &[]));
        assert_eq!(status, 400, "{:?}", v);
        assert_eq!(v["error"], "invalid_path");

        let (status, v) = parse_resp(&route_api(&st, "GET", "/api/doc", "path=missing.txt", &[]));
        assert_eq!(status, 404, "{:?}", v);
        assert_eq!(v["error"], "not_found");

        let (status, v) = parse_resp(&route_api(&st, "GET", "/api/doc", "path=tool.exe", &[]));
        assert_eq!(status, 400, "{:?}", v);
        assert_eq!(v["error"], "unsupported_format");

        let (status, v) = parse_resp(&route_api(&st, "GET", "/api/doc", "", &[]));
        assert_eq!(status, 400, "{:?}", v);
        assert_eq!(v["error"], "missing_path");

        let body = serde_json::to_vec(&json!({
            "path": "../ok.txt",
            "doc": {"blocks": []}
        }))
        .unwrap();
        let (status, v) = parse_resp(&route_api(&st, "POST", "/api/save", "", &body));
        assert_eq!(status, 400, "{:?}", v);
        assert_eq!(v["error"], "invalid_path");

        let body = serde_json::to_vec(&json!({
            "path": "missing.txt",
            "doc": {"blocks": []}
        }))
        .unwrap();
        let (status, v) = parse_resp(&route_api(&st, "POST", "/api/save", "", &body));
        assert_eq!(status, 404, "{:?}", v);
        assert_eq!(v["error"], "not_found");

        let body = serde_json::to_vec(&json!({
            "name": "../evil",
            "format": "txt"
        }))
        .unwrap();
        let (status, v) = parse_resp(&route_api(&st, "POST", "/api/new", "", &body));
        assert_eq!(status, 400, "{:?}", v);
        assert_eq!(v["error"], "invalid_name");
    }

    #[test]
    fn save_rejects_invalid_assets_and_accepts_valid_png() {
        let dir = tempfile::tempdir().unwrap();
        let st = test_state(dir.path());
        let (status, _) = parse_resp(&route_api(
            &st,
            "POST",
            "/api/new",
            "",
            br#"{"name":"page","format":"html"}"#,
        ));
        assert_eq!(status, 200);
        let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2n1cAAAAASUVORK5CYII=";
        let make_doc = |mime: &str, data: &str| {
            json!({
                "version": 1,
                "format": "html",
                "page": {},
                "blocks": [{
                    "type": "image", "id": "i1", "assetId": "a1",
                    "width": 10, "height": 10, "align": "center", "alt": "p"
                }],
                "assets": {
                    "a1": {
                        "mime": mime, "filename": "x.png",
                        "dataBase64": data, "width": 10, "height": 10
                    }
                }
            })
        };
        for (mime, data) in [
            ("image/svg+xml", png),
            ("image/webp", png),
            ("image/png", "bad base64!!!"),
        ] {
            let body = serde_json::to_vec(&json!({
                "path": "page.html",
                "doc": make_doc(mime, data)
            }))
            .unwrap();
            let (status, v) = parse_resp(&route_api(&st, "POST", "/api/save", "", &body));
            assert_eq!(status, 400, "{} -> {:?}", mime, v);
            assert_eq!(v["error"], "invalid_asset");
        }
        let body = serde_json::to_vec(&json!({
            "path": "page.html",
            "doc": make_doc("image/png", png)
        }))
        .unwrap();
        let (status, v) = parse_resp(&route_api(&st, "POST", "/api/save", "", &body));
        assert_eq!(status, 200, "{:?}", v);
        let saved = std::fs::read_to_string(dir.path().join("page.html")).unwrap();
        assert!(saved.contains("data:image/png;base64,"));
        assert!(saved.contains("<img"));
    }

    #[test]
    fn save_returns_format_drop_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let st = test_state(dir.path());
        let (status, _) = parse_resp(&route_api(
            &st,
            "POST",
            "/api/new",
            "",
            br#"{"name":"note","format":"md"}"#,
        ));
        assert_eq!(status, 200);
        let doc = json!({
            "version": 1,
            "format": "md",
            "page": {},
            "blocks": [{
                "type": "paragraph", "id": "p1", "style": "normal", "align": "center",
                "runs": [{"text": "Hi", "style": {"bold": true, "fontSizePt": 18}}]
            }],
            "assets": {}
        });
        let body = serde_json::to_vec(&json!({"path": "note.md", "doc": doc})).unwrap();
        let (status, v) = parse_resp(&route_api(&st, "POST", "/api/save", "", &body));
        assert_eq!(status, 200, "{:?}", v);
        let warnings = v["warnings"].as_array().unwrap();
        assert!(!warnings.is_empty(), "{:?}", v);
        assert!(warnings.iter().any(|w| w.as_str().unwrap().contains("alignment")));
        let saved = std::fs::read_to_string(dir.path().join("note.md")).unwrap();
        assert!(saved.contains("**Hi**"));
    }
}
