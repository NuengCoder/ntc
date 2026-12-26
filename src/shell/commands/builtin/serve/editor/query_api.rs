//! Command execution and `:run` / `:!` endpoints for the web editor.
//!
//! Commands execute in the workspace root (or a confined subdirectory) and
//! are rejected on non-loopback binds. `:run` resolves the active file
//! through the same `nerun.toml` configuration the TUI editor uses.

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

use super::fs_api;
use super::state::{ApiError, ApiResult, EditorServer};

fn run_shell(command: &str, cwd: &Path) -> Result<(String, i32), ApiError> {
    #[cfg(windows)]
    let output = Command::new("cmd").args(["/C", command]).current_dir(cwd).output();
    #[cfg(not(windows))]
    let output = Command::new("sh").args(["-c", command]).current_dir(cwd).output();
    let output = output.map_err(|e| ApiError::internal(format!("spawn failed: {}", e)))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    Ok((text, output.status.code().unwrap_or(-1)))
}

fn parse_body(body: &[u8]) -> Result<Value, ApiError> {
    serde_json::from_slice(body).map_err(|_| ApiError::bad_request("invalid json"))
}

pub fn exec(server: &EditorServer, body: &[u8]) -> ApiResult {
    server.require_local()?;
    let value = parse_body(body)?;
    let command = value
        .get("command")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiError::bad_request("missing command"))?;
    let cwd = match value.get("cwd").and_then(Value::as_str) {
        Some(cwd) if !cwd.trim().is_empty() => {
            let full = fs_api::resolve_existing(server, cwd)?;
            if !full.is_dir() {
                return Err(ApiError::bad_request("cwd is not a directory"));
            }
            full
        }
        _ => server.root(),
    };
    let (output, code) = run_shell(command, &cwd)?;
    Ok(json!({ "output": output, "code": code }))
}

pub fn run(server: &EditorServer, body: &[u8]) -> ApiResult {
    server.require_local()?;
    let value = parse_body(body)?;
    let file = value
        .get("file")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiError::bad_request("missing file"))?;
    let full = fs_api::resolve_existing(server, file)?;
    if !full.is_file() {
        return Err(ApiError::bad_request("not a file"));
    }
    use crate::shell::commands::builtin::ne::editor::nerun::NeRunConfig;
    let cfg = NeRunConfig::load();
    let resolved = cfg.resolve_for(&full);
    let (name, command, cwd) = if let Some(r) = resolved {
        (r.name, r.command, r.cwd)
    } else if let Some(fallback) = &cfg.fallback {
        let command = crate::shell::commands::builtin::ne::editor::nerun::expand_placeholders(
            &fallback.command,
            &full,
        );
        let cwd = full
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| server.root());
        ("fallback".to_string(), command, cwd)
    } else {
        return Err(ApiError::bad_request(
            "No nerun runner matches this file extension",
        ));
    };
    let (output, code) = run_shell(&command, &cwd)?;
    Ok(json!({
        "name": name,
        "command": command,
        "cwd": cwd.to_string_lossy(),
        "output": output,
        "code": code,
    }))
}
