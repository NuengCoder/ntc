//! Theme JSON for the web editor.
//!
//! The workbench maps the active ntc theme's colors onto CSS variables and a
//! matching Monaco theme client-side. Switching themes through `POST
//! /api/theme` calls the same `ThemeManager::set_theme` the TUI `:theme`
//! command uses.

use serde_json::{json, Value};

use super::state::{ApiError, ApiResult};
use crate::utils::theme::ThemeManager;

pub fn theme_payload() -> Value {
    let (name, theme_value) = {
        let guard = ThemeManager::current();
        let name = guard.name.clone();
        let value = serde_json::to_value(&*guard).unwrap_or(Value::Null);
        (name, value)
    };
    json!({
        "name": name,
        "theme": theme_value,
        "themes": ThemeManager::list_themes(),
    })
}

pub fn get() -> ApiResult {
    Ok(theme_payload())
}

pub fn set(body: &[u8]) -> ApiResult {
    let value: Value = serde_json::from_slice(body)
        .map_err(|_| ApiError::bad_request("invalid json"))?;
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiError::bad_request("missing theme name"))?;
    if ThemeManager::set_theme(name) {
        Ok(theme_payload())
    } else {
        Err(ApiError::not_found(format!("unknown theme: {}", name)))
    }
}
