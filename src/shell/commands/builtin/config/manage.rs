//! `config` management subcommands: backup, editor, reset, restore, open, show.

use crate::config::Config;
use crate::navigator::Navigator;
use crate::output::{print_error, print_success};
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
use std::path::PathBuf;

use crate::shell::commands::builtin::ne::editor::EditorConfig;
use super::super::{opencg, resetcg, restorecg, showcg};

fn config_dir() -> PathBuf {
    Config::global_config_path()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| dirs::config_dir().map(|d| d.join("ntc")).unwrap_or_else(|| PathBuf::from(".")))
}

fn config_file() -> PathBuf {
    Config::global_config_path().unwrap_or_else(|| config_dir().join("config.toml"))
}

/// `config backup [-f|--force]` — copy the live `config.toml` to
/// `config.toml.bak` (or `config_N.toml.bak` when it already exists and
/// `--force` was not given).
pub(super) fn config_backup(args: &str) -> Result<bool> {
    let mut force = false;
    for tok in args.split_whitespace() {
        match tok {
            "-f" | "--force" => force = true,
            other => {
                print_error(&t!("cmd.config.backup.usage"));
                let _ = other;
                return Ok(false);
            }
        }
    }
    let src = config_file();
    if !src.is_file() {
        print_error(&t!("cmd.config.backup.missing", src.display()));
        return Ok(false);
    }
    let dir = config_dir();
    let mut target = dir.join("config.toml.bak");
    if !force && target.exists() {
        let mut n = 1usize;
        loop {
            let candidate = dir.join(format!("config_{}.toml.bak", n));
            if !candidate.exists() {
                target = candidate;
                break;
            }
            n += 1;
        }
    }
    match std::fs::copy(&src, &target) {
        Ok(_) => {
            print_success(&t!("cmd.config.backup.created", target.display()));
        }
        Err(e) => print_error(&t!("cmd.config.backup.failed", e)),
    }
    Ok(false)
}

const EDITOR_BOOL_KEYS: &[&str] = &["auto_save", "syntax_enabled", "color_enabled", "mouse_enabled"];
const EDITOR_NUM_KEYS: &[(&str, usize, usize)] = &[
    ("tabs_other", 1, 16),
    ("cursor_blink_rate_ms", 0, 10_000),
    ("undo_depth", 1, 10_000),
    ("max_buffers", 1, 1_000),
    ("max_tabs", 1, 1_000),
    ("max_run_lines", 1, 10_000_000),
    ("pre_tokenize_lines", 0, 10_000),
    ("poll_rate_ms", 1, 1_000),
    ("session_auto_save_secs", 0, 86_400),
    ("session_max_age_hours", 1, 8_760),
];

fn editor_on_off(v: bool) -> &'static str {
    if v {
        "on"
    } else {
        "off"
    }
}

fn editor_get(cfg: &EditorConfig, key: &str) -> Option<String> {
    let k = key.trim().to_ascii_lowercase();
    Some(match k.as_str() {
        "auto_save" => editor_on_off(cfg.auto_save).to_string(),
        "syntax_enabled" => editor_on_off(cfg.syntax_enabled).to_string(),
        "color_enabled" => editor_on_off(cfg.color_enabled).to_string(),
        "mouse_enabled" => editor_on_off(cfg.mouse_enabled).to_string(),
        "tabs_other" => cfg.tabs_other.to_string(),
        "cursor_blink_rate_ms" => cfg.cursor_blink_rate_ms.to_string(),
        "undo_depth" => cfg.undo_depth.to_string(),
        "max_buffers" => cfg.max_buffers.to_string(),
        "max_tabs" => cfg.max_tabs.to_string(),
        "max_run_lines" => cfg.max_run_lines.to_string(),
        "pre_tokenize_lines" => cfg.pre_tokenize_lines.to_string(),
        "poll_rate_ms" => cfg.poll_rate_ms.to_string(),
        "session_auto_save_secs" => cfg.session_auto_save_secs.to_string(),
        "session_max_age_hours" => cfg.session_max_age_hours.to_string(),
        "sidebar_width_pct" => cfg
            .sidebar_width_pct
            .map(|v| v.to_string())
            .unwrap_or_else(|| "off".to_string()),
        other => {
            if let Some(ext) = other.strip_prefix("tabs.") {
                if ext.is_empty() {
                    return None;
                }
                cfg.tabs
                    .get(ext)
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| t!("cmd.config.editor.unset"))
            } else {
                return None;
            }
        }
    })
}

fn parse_on_off(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "1" | "yes" => Some(true),
        "off" | "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

fn editor_set(cfg: &mut EditorConfig, key: &str, value: &str) -> Result<(), String> {
    let k = key.trim().to_ascii_lowercase();
    if EDITOR_BOOL_KEYS.contains(&k.as_str()) {
        let Some(v) = parse_on_off(value) else {
            return Err(t!("cmd.config.editor.invalid_value", key, value));
        };
        match k.as_str() {
            "auto_save" => cfg.auto_save = v,
            "syntax_enabled" => cfg.syntax_enabled = v,
            "color_enabled" => cfg.color_enabled = v,
            "mouse_enabled" => cfg.mouse_enabled = v,
            _ => {}
        }
        return Ok(());
    }
    if let Some(&(_, lo, hi)) = EDITOR_NUM_KEYS.iter().find(|(name, _, _)| *name == k) {
        let Ok(n) = value.trim().parse::<usize>() else {
            return Err(t!("cmd.config.editor.invalid_value", key, value));
        };
        if n < lo || n > hi {
            return Err(t!("cmd.config.editor.out_of_range", key, lo, hi));
        }
        match k.as_str() {
            "tabs_other" => cfg.tabs_other = n,
            "cursor_blink_rate_ms" => cfg.cursor_blink_rate_ms = n as u64,
            "undo_depth" => cfg.undo_depth = n,
            "max_buffers" => cfg.max_buffers = n,
            "max_tabs" => cfg.max_tabs = n,
            "max_run_lines" => cfg.max_run_lines = n,
            "pre_tokenize_lines" => cfg.pre_tokenize_lines = n,
            "poll_rate_ms" => cfg.poll_rate_ms = n as u64,
            "session_auto_save_secs" => cfg.session_auto_save_secs = n as u64,
            "session_max_age_hours" => cfg.session_max_age_hours = n as u64,
            _ => {}
        }
        return Ok(());
    }
    if k == "sidebar_width_pct" {
        let low = value.trim().to_ascii_lowercase();
        if matches!(low.as_str(), "off" | "none" | "0") {
            cfg.sidebar_width_pct = None;
            return Ok(());
        }
        let Ok(n) = value.trim().parse::<u8>() else {
            return Err(t!("cmd.config.editor.invalid_value", key, value));
        };
        if !(1..=100).contains(&n) {
            return Err(t!("cmd.config.editor.out_of_range", key, 1, 100));
        }
        cfg.sidebar_width_pct = Some(n);
        return Ok(());
    }
    if let Some(ext) = k.strip_prefix("tabs.") {
        if ext.is_empty() {
            return Err(t!("cmd.config.editor.unknown_key", key));
        }
        let Ok(n) = value.trim().parse::<usize>() else {
            return Err(t!("cmd.config.editor.invalid_value", key, value));
        };
        if !(1..=16).contains(&n) {
            return Err(t!("cmd.config.editor.out_of_range", key, 1, 16));
        }
        cfg.tabs.insert(ext.to_string(), n);
        return Ok(());
    }
    Err(t!("cmd.config.editor.unknown_key", key))
}

fn editor_keys() -> Vec<String> {
    let mut keys: Vec<String> = EDITOR_BOOL_KEYS.iter().map(|s| s.to_string()).collect();
    keys.extend(EDITOR_NUM_KEYS.iter().map(|(n, _, _)| n.to_string()));
    keys.push("sidebar_width_pct".into());
    keys.push("tabs.<ext>".into());
    keys
}

/// `config editor [key [value]]` / `config editor reset`.
pub(super) fn config_editor(args: &str) -> Result<bool> {
    let args = args.trim();
    let mut cfg = EditorConfig::load();
    let path = EditorConfig::config_file_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "editor.toml".to_string());

    if args.is_empty() {
        println!("{}", t!("cmd.config.editor.title").cyan().bold());
        println!("  {}", t!("cmd.config.editor.usage"));
        println!("  {}", t!("cmd.config.editor.path", path));
        println!();
        println!("{}", t!("cmd.config.editor.current").yellow());
        for key in editor_keys() {
            if key == "tabs.<ext>" {
                let mut exts: Vec<(&String, &usize)> = cfg.tabs.iter().collect();
                exts.sort_by_key(|(k, _)| (*k).clone());
                if exts.is_empty() {
                    println!("  tabs.<ext> = {}", t!("cmd.config.editor.unset"));
                } else {
                    for (ext, w) in exts {
                        println!("  tabs.{} = {}", ext, w);
                    }
                }
            } else if let Some(v) = editor_get(&cfg, &key) {
                println!("  {} = {}", key, v);
            }
        }
        return Ok(false);
    }

    let mut parts = args.splitn(2, char::is_whitespace);
    let key = parts.next().unwrap_or("").trim();
    let value = parts.next().map(|s| s.trim()).filter(|s| !s.is_empty());

    if key.eq_ignore_ascii_case("reset") {
        let mut fresh = EditorConfig::default();
        fresh.color_enabled = Config::global_get_color_enabled();
        fresh.save();
        print_success(&t!("cmd.config.editor.reset_done"));
        return Ok(false);
    }

    match value {
        None => match editor_get(&cfg, key) {
            Some(v) => println!("{} = {}", key, v),
            None => print_error(&t!("cmd.config.editor.unknown_key", key)),
        },
        Some(v) => match editor_set(&mut cfg, key, v) {
            Ok(()) => {
                cfg.save();
                print_success(&t!(
                    "cmd.config.editor.saved",
                    key,
                    editor_get(&cfg, key).unwrap_or_else(|| v.to_string())
                ));
            }
            Err(e) => print_error(&e),
        },
    }
    Ok(false)
}

pub(super) fn config_reset(nav: &mut Navigator) -> Result<bool> {
    resetcg::cmd_resetcg("", nav)
}

pub(super) fn config_restore(nav: &mut Navigator) -> Result<bool> {
    restorecg::cmd_restorecg("", nav)
}

pub(super) fn config_open(nav: &mut Navigator) -> Result<bool> {
    opencg::cmd_opencg("", nav)
}

pub(super) fn config_show(nav: &mut Navigator) -> Result<bool> {
    showcg::cmd_showcg("", nav)
}
