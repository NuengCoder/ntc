//! `serve nsheet` — spreadsheet web UI (Excel / Google-Sheets style).
//!
//! Opens CSV/TSV/JSON plus XLSX/XLS workbooks from the current directory (or
//! a given folder), shows them in an Excel-style dark grid and — only when
//! started with `--allow-write` — creates and saves CSV/TSV/JSON/XLSX/XLS
//! workbooks. Same HTTP stack as the other `serve` services; the page is a
//! single embedded HTML file.

pub(crate) mod parse;

use self::parse::{is_editable_ext, load_workbook, serialize_workbook, supported_ext, SheetData};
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

const PAGE: &str = include_str!("../assets/nsheet_web.html");
const MAX_BODY_BYTES: usize = 32 * 1024 * 1024;
const IDLE_SECS: u64 = 15;

#[derive(Clone)]
struct ServerState {
    root: PathBuf,
    canonical_root: PathBuf,
    web_dir: Option<PathBuf>,
    shutdown: Arc<AtomicBool>,
    /// Saving back to disk is opt-in via `--allow-write`.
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

/// Resolve a client-supplied relative path inside `root`. Rejects absolute
/// paths, `..` traversal and symlinks that escape the served folder.
fn resolve_safe(root: &Path, canonical_root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = rel.trim().trim_start_matches(['/', '\\']);
    if rel.is_empty() {
        return None;
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return None;
    }
    for comp in p.components() {
        match comp {
            Component::Normal(_) => {}
            _ => return None,
        }
    }
    let full = root.join(p);
    if !full.is_file() {
        return None;
    }
    let canon = std::fs::canonicalize(&full).ok()?;
    if !canon.starts_with(canonical_root) {
        return None;
    }
    Some(full)
}

fn list_files(root: &Path) -> Vec<Value> {
    let mut files: Vec<(String, String, bool, u64)> = Vec::new();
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
            files.push((name.clone(), ext.clone(), is_editable_ext(&ext), size));
        }
    }
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    files
        .into_iter()
        .map(|(name, format, editable, size)| {
            json!({"name": name, "path": name, "format": format, "editable": editable, "size": size})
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
            }))
        }
        ("GET", "/api/sheet") => {
            let q = parse_query(query);
            let Some(rel) = q.get("path").map(|s| s.as_str()) else {
                return err_json(400, "missing_path", "path is required");
            };
            let Some(full) = resolve_safe(&state.root, &state.canonical_root, rel) else {
                return err_json(404, "not_found", "That file is not in the served folder");
            };
            match load_workbook(&full) {
                Ok(wb) => {
                    let sheets: Vec<Value> = wb
                        .sheets
                        .iter()
                        .map(|s| {
                            json!({
                                "name": s.name,
                                "headers": s.headers,
                                "rows": s.rows,
                                "styles": s.styles,
                            })
                        })
                        .collect();
                    ok_json(&json!({
                        "path": rel,
                        "name": full.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                        "format": wb.format,
                        "editable": wb.editable,
                        "writable": state.allow_write,
                        "sheets": sheets,
                    }))
                }
                Err(e) => err_json(422, "load_failed", &e),
            }
        }
        ("POST", "/api/new") => {
            if !state.allow_write {
                return err_json(
                    403,
                    "write_disabled",
                    "Creating files is disabled. Restart `serve nsheet` with --allow-write to create workbooks",
                );
            }
            let Ok(v) = serde_json::from_slice::<Value>(body) else {
                return err_json(400, "bad_request", "Invalid JSON body");
            };
            let raw_name = v
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if raw_name.is_empty() {
                return err_json(400, "missing_name", "A file name is required");
            }
            if raw_name.starts_with('.')
                || raw_name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
                || raw_name.contains("..")
            {
                return err_json(400, "invalid_name", "That file name is not allowed");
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
                    return err_json(
                        400,
                        "unsupported_format",
                        "Create CSV, TSV, JSON, XLSX or XLS files only",
                    );
                }
                (raw_name.clone(), name_ext)
            } else {
                let fmt = if req_fmt.is_empty() {
                    "csv".to_string()
                } else {
                    req_fmt
                };
                if !supported_ext(&fmt) {
                    return err_json(
                        400,
                        "unsupported_format",
                        "Create CSV, TSV, JSON, XLSX or XLS files only",
                    );
                }
                (format!("{}.{}", raw_name, fmt), fmt)
            };
            let full = state.root.join(&file_name);
            if full.exists() {
                return err_json(409, "exists", "A file with that name already exists");
            }
            let sheet_name = Path::new(&file_name)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Sheet1".to_string());
            let sheet = SheetData {
                name: sheet_name,
                headers: vec!["Column 1".to_string()],
                rows: Vec::new(),
                styles: std::collections::HashMap::new(),
            };
            let bytes = match serialize_workbook(&ext, &[sheet]) {
                Ok(b) => b,
                Err(e) => return err_json(400, "serialize_failed", &e),
            };
            if let Err(e) = std::fs::write(&full, &bytes) {
                return err_json(500, "write_failed", &format!("{}", e));
            }
            ok_json(&json!({"ok": true, "path": file_name, "format": ext}))
        }
        ("POST", "/api/save") => {
            if !state.allow_write {
                return err_json(
                    403,
                    "write_disabled",
                    "Saving is disabled. Restart `serve nsheet` with --allow-write to save changes",
                );
            }
            let Ok(v) = serde_json::from_slice::<Value>(body) else {
                return err_json(400, "bad_request", "Invalid JSON body");
            };
            let Some(rel) = v.get("path").and_then(Value::as_str) else {
                return err_json(400, "missing_path", "path is required");
            };
            let Some(full) = resolve_safe(&state.root, &state.canonical_root, rel) else {
                return err_json(404, "not_found", "That file is not in the served folder");
            };
            let ext = full
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !is_editable_ext(&ext) {
                return err_json(
                    400,
                    "read_only",
                    "Only CSV, TSV, JSON, XLSX and XLS files can be saved",
                );
            }
            let parse_sheet = |obj: &Value, idx: usize| -> SheetData {
                let headers: Vec<String> = obj
                    .get("headers")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|x| x.as_str().unwrap_or("").to_string())
                            .collect()
                    })
                    .unwrap_or_default();
                let rows: Vec<Vec<String>> = obj
                    .get("rows")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|r| {
                                r.as_array()
                                    .map(|cells| {
                                        cells
                                            .iter()
                                            .map(|c| c.as_str().unwrap_or("").to_string())
                                            .collect()
                                    })
                                    .unwrap_or_default()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let name = obj
                    .get("name")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("Sheet{}", idx + 1));
                let styles = obj
                    .get("styles")
                    .and_then(Value::as_object)
                    .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                    .unwrap_or_default();
                SheetData {
                    name,
                    headers,
                    rows,
                    styles,
                }
            };
            let mut sheets: Vec<SheetData> = Vec::new();
            if let Some(arr) = v.get("sheets").and_then(Value::as_array) {
                for (i, sh) in arr.iter().enumerate() {
                    sheets.push(parse_sheet(sh, i));
                }
            }
            if sheets.is_empty() {
                sheets.push(parse_sheet(&v, 0));
            }
            let bytes = match serialize_workbook(&ext, &sheets) {
                Ok(b) => b,
                Err(e) => return err_json(400, "serialize_failed", &e),
            };
            // Atomic-ish write: temp file next to the target, then rename.
            let tmp = full.with_extension(format!("{}.tmp", ext));
            if let Err(e) = std::fs::write(&tmp, &bytes) {
                return err_json(500, "write_failed", &format!("{}", e));
            }
            if std::fs::rename(&tmp, &full).is_err() {
                // Windows rename over an existing file fails: copy then drop temp.
                if let Err(e) = std::fs::copy(&tmp, &full) {
                    let _ = std::fs::remove_file(&tmp);
                    return err_json(500, "write_failed", &format!("{}", e));
                }
                let _ = std::fs::remove_file(&tmp);
            }
            ok_json(&json!({"ok": true, "path": rel, "saved": full.to_string_lossy()}))
        }
        _ => err_json(404, "not_found", "Unknown nsheet endpoint"),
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
                let resp = err_json(413, "too_large", "Payload Too Large");
                let _ = write_all_retry(reader.get_mut(), &resp);
                return;
            }
            Err(_) => {
                let resp = err_json(400, "bad_request", "Bad Request");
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

fn print_nsheet_serve_help() {
    println!("{}", t!("cmd.serve.nsheet_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.nsheet_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!("  {}", t!("cmd.serve.help_port"));
    println!("  {}", t!("cmd.serve.nsheet_help_allow_write"));
    println!("  {}", t!("cmd.serve.help_bind"));
    println!("  {}", t!("cmd.serve.help_tunnel"));
    println!("  {}", t!("cmd.serve.help_share"));
    println!("  {}", t!("cmd.serve.help_qr"));
    println!("  {}", t!("cmd.serve.help_no_qr"));
    println!("  {}", t!("cmd.serve.help_web_dir"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.example_nsheet_default"));
    println!("  {}", t!("cmd.serve.example_nsheet_port"));
    println!("  {}", t!("cmd.serve.example_nsheet_dir"));
    println!("  {}", t!("cmd.serve.example_nsheet_write"));
}

pub fn cmd_serve_nsheet(args: &str, nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if crate::shell::commands::support::args::is_help_request(&tokens) {
        print_nsheet_serve_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Nsheet);
    let mut bind = Config::global_get_serve_bind(ServeService::Nsheet);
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
                print_nsheet_serve_help();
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
                anyhow::bail!("{}", t!("cmd.serve.nsheet_no_auth"));
            }
            "--spa" => {
                anyhow::bail!(
                    "{} (`serve nsheet` is always an SPA)",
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
                print_error(&t!("cmd.serve.nsheet_no_dir", dir));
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
        t!("cmd.serve.nsheet_serving", root.display()),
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
        let body = text.split("\r\n\r\n").nth(1).unwrap_or("{}");
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    }

    #[test]
    fn lists_loads_and_saves_csv() {
        let dir = tempfile::tempdir().unwrap();
        let csv = dir.path().join("data.csv");
        std::fs::write(&csv, "name,age\nAnn,30\nBob,25\n").unwrap();
        let state = test_state(dir.path());

        let (st, v) = parse_resp(&route_api(&state, "GET", "/api/files", "", b""));
        assert_eq!(st, 200);
        assert_eq!(v["files"][0]["name"], "data.csv");
        assert_eq!(v["files"][0]["editable"], true);

        let (st, v) = parse_resp(&route_api(&state, "GET", "/api/sheet", "path=data.csv", b""));
        assert_eq!(st, 200);
        let headers = v["sheets"][0]["headers"].as_array().unwrap();
        let name_i = headers.iter().position(|h| h == "name").unwrap();
        let age_i = headers.iter().position(|h| h == "age").unwrap();
        assert_eq!(v["sheets"][0]["rows"][0][name_i], "Ann");
        assert_eq!(v["sheets"][0]["rows"][0][age_i], "30");

        let body = br#"{"path":"data.csv","headers":["name","age"],"rows":[["Ann","31"],["Bob","25"]]}"#;
        let (st, v) = parse_resp(&route_api(&state, "POST", "/api/save", "", body));
        assert_eq!(st, 200);
        assert_eq!(v["ok"], true);
        let saved = std::fs::read_to_string(&csv).unwrap();
        assert_eq!(saved, "name,age\nAnn,31\nBob,25\n");

        // Without --allow-write the same save is refused.
        let mut ro = test_state(dir.path());
        ro.allow_write = false;
        let (st, v) = parse_resp(&route_api(&ro, "POST", "/api/save", "", body));
        assert_eq!(st, 403);
        assert_eq!(v["error"], "write_disabled");
    }

    #[test]
    fn lists_only_supported_formats_and_opens_json() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("notes.txt"), "a,b\n1,2\n").unwrap();
        std::fs::write(dir.path().join("rows.jsonl"), "{\"a\":1}\n").unwrap();
        std::fs::write(dir.path().join("data.json"), r#"{"name":"Ann","age":30}"#).unwrap();
        std::fs::write(dir.path().join("UPPER.TSV"), "a\tb\n1\t2\n").unwrap();
        let state = test_state(dir.path());
        let (st, v) = parse_resp(&route_api(&state, "GET", "/api/files", "", b""));
        assert_eq!(st, 200);
        let names: Vec<&str> = v["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, vec!["data.json", "UPPER.TSV"]);
        let (st, v) = parse_resp(&route_api(&state, "GET", "/api/sheet", "path=data.json", b""));
        assert_eq!(st, 200);
        let headers = v["sheets"][0]["headers"].as_array().unwrap();
        let name_i = headers.iter().position(|h| h == "name").unwrap();
        let age_i = headers.iter().position(|h| h == "age").unwrap();
        assert_eq!(v["sheets"][0]["rows"][0][name_i], "Ann");
        assert_eq!(v["sheets"][0]["rows"][0][age_i], "30");
        let (st, _) = parse_resp(&route_api(&state, "GET", "/api/sheet", "path=notes.txt", b""));
        // .txt is not listed; loading it directly still fails as unsupported.
        assert!(st == 404 || st == 422);
    }

    #[test]
    fn rejects_traversal_and_read_only_save() {
        let dir = tempfile::tempdir().unwrap();
        let state = test_state(dir.path());
        let (st, _) = parse_resp(&route_api(&state, "GET", "/api/sheet", "path=../secret.csv", b""));
        assert_eq!(st, 404);
        let txt = dir.path().join("notes.txt");
        std::fs::write(&txt, "a,b\n1,2\n").unwrap();
        let body = br#"{"path":"notes.txt","headers":["a"],"rows":[]}"#;
        let (st, v) = parse_resp(&route_api(&state, "POST", "/api/save", "", body));
        assert_eq!(st, 400);
        assert_eq!(v["error"], "read_only");
    }

    #[test]
    fn creates_and_round_trips_csv_xlsx_xls() {
        let dir = tempfile::tempdir().unwrap();
        let state = test_state(dir.path());
        for fmt in ["csv", "xlsx", "xls"] {
            let body = format!(r#"{{"name":"book_{}","format":"{}"}}"#, fmt, fmt).into_bytes();
            let (st, v) = parse_resp(&route_api(&state, "POST", "/api/new", "", &body));
            assert_eq!(st, 200, "create {}: {:?}", fmt, v);
            let path = v["path"].as_str().unwrap().to_string();
            assert!(path.ends_with(&format!(".{}", fmt)));
            let (st, v) = parse_resp(&route_api(
                &state,
                "GET",
                "/api/sheet",
                &format!("path={}", path),
                b"",
            ));
            assert_eq!(st, 200, "load created {}: {:?}", fmt, v);
            assert_eq!(v["sheets"][0]["headers"][0], "Column 1");
            // Edit and save back in the same format.
            let save = format!(
                r#"{{"path":"{}","sheets":[{{"name":"Data","headers":["name","age"],"rows":[["Ann","30"],["Bob","25.5"]]}}]}}"#,
                path
            );
            let (st, v) = parse_resp(&route_api(&state, "POST", "/api/save", "", save.as_bytes()));
            assert_eq!(st, 200, "save {}: {:?}", fmt, v);
            let (st, v) = parse_resp(&route_api(
                &state,
                "GET",
                "/api/sheet",
                &format!("path={}", path),
                b"",
            ));
            assert_eq!(st, 200, "reload {}: {:?}", fmt, v);
            if fmt == "xlsx" || fmt == "xls" {
                assert_eq!(v["sheets"][0]["name"], "Data");
            }
            assert_eq!(v["sheets"][0]["headers"][1], "age");
            assert_eq!(v["sheets"][0]["rows"][1][1], "25.5");
        }
        // Duplicate name is refused.
        let body = br#"{"name":"book_csv","format":"csv"}"#;
        let (st, v) = parse_resp(&route_api(&state, "POST", "/api/new", "", body));
        assert_eq!(st, 409);
        assert_eq!(v["error"], "exists");
        // Creating without --allow-write is refused.
        let mut ro = test_state(dir.path());
        ro.allow_write = false;
        let (st, v) = parse_resp(&route_api(&ro, "POST", "/api/new", "", body));
        assert_eq!(st, 403);
        assert_eq!(v["error"], "write_disabled");
    }

    #[test]
    fn static_page_is_served() {
        let dir = tempfile::tempdir().unwrap();
        let state = test_state(dir.path());
        let page = serve_static(&state, "/", false);
        let text = String::from_utf8_lossy(&page);
        assert!(text.starts_with("HTTP/1.1 200 OK"));
        assert!(text.contains("ntc nsheet"));
    }
}
