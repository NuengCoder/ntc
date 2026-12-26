//! Per-server editor session persistence.
//!
//! Stores open tabs, active path and cursors under
//! `{config_dir}/ntc/serve/editor/session.json`. The browser writes it after
//! debounced edits and reads it on startup to restore tabs after a reload or
//! crash recovery.

use std::fs;
use std::path::PathBuf;

use serde_json::{json, Value};

use super::state::{ApiError, ApiResult};

const MAX_SESSION_BYTES: usize = 2 * 1024 * 1024;

pub fn session_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ntc")
        .join("serve")
        .join("editor")
        .join("session.json")
}

pub fn get() -> ApiResult {
    let path = session_path();
    match fs::read(&path) {
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
            Ok(v @ Value::Object(_)) => Ok(v),
            _ => Ok(json!({})),
        },
        Err(_) => Ok(json!({})),
    }
}

pub fn save(body: &[u8]) -> ApiResult {
    if body.len() > MAX_SESSION_BYTES {
        return Err(ApiError::new(413, "session data too large"));
    }
    let value: Value =
        serde_json::from_slice(body).map_err(|_| ApiError::bad_request("invalid json"))?;
    if !value.is_object() {
        return Err(ApiError::bad_request("session must be a JSON object"));
    }
    let path = session_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| ApiError::internal(format!("session dir: {}", e)))?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, body).map_err(|e| ApiError::internal(format!("session write: {}", e)))?;
    if fs::rename(&tmp, &path).is_err() {
        let _ = fs::remove_file(&path);
        fs::rename(&tmp, &path)
            .map_err(|e| ApiError::internal(format!("session replace: {}", e)))?;
    }
    Ok(json!({ "ok": true }))
}
