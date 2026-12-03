//! Global theme manager singleton.
//! Handles theme loading, switching, CRUD, import/export, and default
//! theme installation. Accessed via `ThemeManager::current()` and
//! `ThemeManager::set_theme()`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::RwLock;

use super::{Theme, ThemeColor, THEME_CHANGED};

pub struct ThemeManager {
    current_theme: RwLock<Theme>,
    available_themes: RwLock<HashMap<String, Theme>>,
    /// Whether `available_themes` holds the whole theme directory. Startup
    /// needs only the saved theme, so the rest is read on first use.
    themes_loaded: std::sync::atomic::AtomicBool,
}

impl ThemeManager {
    fn config_path() -> Option<PathBuf> {
        Some(
            crate::utils::paths::config_home()
                .join("ntc")
                .join("theme.toml"),
        )
    }

    pub fn themes_dir() -> Option<PathBuf> {
        Some(
            crate::utils::paths::config_home()
                .join("ntc")
                .join("themes"),
        )
    }

    fn load_themes() -> HashMap<String, Theme> {
        let mut themes = HashMap::new();
        themes.insert("default".to_string(), Theme::default_theme());

        if let Some(themes_dir) = Self::themes_dir() {
            if let Ok(entries) = fs::read_dir(themes_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        if ext == "ntc_theme" || ext == "toml" {
                            if let Some(theme) = Self::load_theme_file(&path) {
                                themes.insert(theme.name.clone(), theme);
                            }
                        }
                    }
                }
            }
        }
        themes
    }

    /// Parse one theme file. Returns `None` when the file is unreadable or
    /// invalid, and for the retired `light` theme.
    fn load_theme_file(path: &std::path::Path) -> Option<Theme> {
        let content = fs::read_to_string(path).ok()?;
        let doc = content.parse::<toml::Value>().ok()?;
        let defines_text_field = doc
            .get("editor")
            .and_then(|editor| editor.get("text_field_bg"))
            .is_some();
        let mut theme: Theme = Theme::deserialize(doc).ok()?;
        if !defines_text_field {
            theme.editor.text_field_bg = ThemeColor::input_bg_from(&theme.editor.editor_bg);
        }
        if theme.name == "light" {
            return None;
        }
        Some(theme)
    }

    /// Load the saved theme without scanning the whole theme directory.
    fn load_current() -> Theme {
        let Some(path) = Self::config_path() else {
            return Theme::default_theme();
        };
        let Ok(content) = fs::read_to_string(&path) else {
            return Theme::default_theme();
        };
        let Ok(cfg) = toml::from_str::<ThemeConfig>(&content) else {
            return Theme::default_theme();
        };
        if cfg.current_theme == "default" {
            return Theme::default_theme();
        }
        let Some(dir) = Self::themes_dir() else {
            return Theme::default_theme();
        };
        let theme = Self::load_theme_file(&dir.join(format!("{}.ntc_theme", cfg.current_theme)))
            .or_else(|| Self::load_theme_file(&dir.join(format!("{}.toml", cfg.current_theme))));
        match theme {
            Some(theme) if theme.name == cfg.current_theme => theme,
            _ => Theme::default_theme(),
        }
    }

    fn save_current(theme_name: &str) {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let cfg = ThemeConfig {
                current_theme: theme_name.to_string(),
            };
            if let Ok(content) = toml::to_string_pretty(&cfg) {
                let _ = fs::write(&path, content);
            }
        }
    }

    pub fn global() -> &'static ThemeManager {
        static INSTANCE: std::sync::LazyLock<ThemeManager> = std::sync::LazyLock::new(|| {
            // Startup parses only the saved theme. The full directory is
            // read on demand: with 50+ theme files, opening all of them
            // on a slow disk is a visible delay before the first prompt.
            let current = ThemeManager::load_current();
            let mut available = HashMap::new();
            available.insert("default".to_string(), Theme::default_theme());
            if current.name != "default" {
                available.insert(current.name.clone(), current.clone());
            }
            ThemeManager {
                current_theme: RwLock::new(current),
                available_themes: RwLock::new(available),
                themes_loaded: std::sync::atomic::AtomicBool::new(false),
            }
        });
        &INSTANCE
    }

    /// Replace the global ThemeManager's state with a custom instance.
    /// Useful for testing or startup customization.
    pub fn set_global(tm: ThemeManager) {
        let g = Self::global();
        let current = tm.current_theme.into_inner().unwrap();
        let available = tm.available_themes.into_inner().unwrap();
        *g.current_theme.write().unwrap() = current;
        *g.available_themes.write().unwrap() = available;
        g.themes_loaded.store(true, Ordering::Release);
    }

    /// Temporarily inject a custom ThemeManager, run `f`, then restore the
    /// original. Returns the result of `f`.
    pub fn with_test_theme<R>(tm: ThemeManager, f: impl FnOnce() -> R) -> R {
        let g = Self::global();
        let mut cur = g.current_theme.write().unwrap();
        let mut av = g.available_themes.write().unwrap();
        let old_cur = std::mem::replace(&mut *cur, tm.current_theme.into_inner().unwrap());
        let old_av = std::mem::replace(&mut *av, tm.available_themes.into_inner().unwrap());
        let old_loaded = g
            .themes_loaded
            .swap(tm.themes_loaded.into_inner(), Ordering::AcqRel);
        drop((cur, av));
        let result = f();
        let mut cur = g.current_theme.write().unwrap();
        let mut av = g.available_themes.write().unwrap();
        *cur = old_cur;
        *av = old_av;
        g.themes_loaded.store(old_loaded, Ordering::Release);
        result
    }

    /// Read the whole theme directory on first use.
    fn ensure_themes_loaded(&self) {
        if self.themes_loaded.load(Ordering::Acquire) {
            return;
        }
        let mut themes = self
            .available_themes
            .write()
            .unwrap_or_else(|e| e.into_inner());
        if self.themes_loaded.load(Ordering::Acquire) {
            return;
        }
        *themes = Self::load_themes();
        self.themes_loaded.store(true, Ordering::Release);
    }

    pub fn current() -> std::sync::RwLockReadGuard<'static, Theme> {
        Self::global()
            .current_theme
            .read()
            .unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_theme(name: &str) -> bool {
        Self::global().ensure_themes_loaded();
        let themes = Self::global()
            .available_themes
            .read()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(theme) = themes.get(name) {
            let mut current = Self::global()
                .current_theme
                .write()
                .unwrap_or_else(|e| e.into_inner());
            *current = theme.clone();
            Self::save_current(name);
            THEME_CHANGED.store(true, Ordering::Release);
            // Must run on every OS (including Android/Termux) so the
            // `colored` crate paths (welcome, Path:, gosc panels) stay
            // in sync with `setc`. The raw-ANSI tree path uses
            // `ansi_enabled()` and does not depend on this, but keeping
            // both in sync avoids half-colored output.
            {
                let enabled = crate::config::Config::global_get_color_enabled()
                    && crate::utils::terminal::detect().color;
                colored::control::set_override(enabled);
            }
            true
        } else {
            false
        }
    }

    pub fn list_themes() -> Vec<String> {
        Self::global().ensure_themes_loaded();
        let themes = Self::global()
            .available_themes
            .read()
            .unwrap_or_else(|e| e.into_inner());
        let mut names: Vec<String> = themes.keys().cloned().collect();
        names.sort();
        names
    }

    pub fn ensure_default_themes() {
        let themes_dir = match Self::themes_dir() {
            Some(d) => d,
            None => return,
        };

        if !themes_dir.exists() {
            let _ = fs::create_dir_all(&themes_dir);
        }

        let mut changed = false;
        // Light themes are no longer bundled; remove the file older releases wrote.
        changed |= fs::remove_file(themes_dir.join("light.ntc_theme")).is_ok();

        // Only write files that don't already exist on disk.
        // Previously this checked list_themes() which always returned
        // ["default", "light"] from the hardcoded map — causing writes every startup.
        let default_path = themes_dir.join("default.ntc_theme");
        if !default_path.exists() {
            changed |= fs::write(&default_path, Self::get_default_theme_content()).is_ok();
        }

        let example_path = themes_dir.join("example.ntc_theme");
        if !example_path.exists() {
            changed |= fs::write(&example_path, Self::get_example_theme_template()).is_ok();
        }

        // Parsing every theme file dominated startup, and the common case is
        // that nothing changed. The manager is lazy, so an unchanged directory
        // is simply parsed on first use instead of being parsed here as well.
        if changed {
            Self::reload_themes();
        }
    }

    fn get_default_theme_content() -> String {
        r#"# ntc Default Theme
# File extension: .ntc.theme
name = "default"
author = "NuengCoder"
description = "Default ntc theme (VS Code Dark+ inspired)"

[syntax]
keyword = "bright_cyan"
string = "bright_green"
comment = "bright_black"
number = "bright_green"
type = "cyan"
builtin = "bright_red"
function = "bright_yellow"
operator = "yellow"
punctuation = "yellow"
attribute = "bright_cyan"
macro_token = "bright_magenta"
regex = "bright_red"
tag = "bright_cyan"
constant = "cyan"
normal = "bright_white"
muted = "bright_black"
table_header = "cyan"
table_border = "cyan"
line_number = "yellow"

[shell]
prompt_bracket = "bright_cyan"
prompt_path = "cyan"
prompt_watcher = "yellow"
prompt_arrow = "green"
ntc_command = "yellow"
txtf_file = "bright_green"
ral_name = "bright_magenta"
ral_command = "yellow"
ntc_sub_command = "bright_cyan"
sub_sub_command = "bright_blue"
flag1 = "yellow"
flag2 = "bright_yellow"
tp_name = "bright_blue"
tp_path = "cyan"
ral_ls_alias = "cyan"
tp_ls_tp_name = "cyan"
success = "green"
error = "red"
warning = "yellow"
info = "cyan"
muted = "bright_black"
table_header = "cyan"
table_border = "cyan"
line_number = "yellow"
tree_branch = { r = 30, g = 220, b = 220 }
tree_dir = "bright_magenta"
tree_file = "yellow"
tree_ignored = "bright_black"
tree_size = "yellow"
command_output = "yellow"
separator = "cyan"
help_header = "cyan"
help_section = "cyan"
help_example = "green"
teleport_name = "bright_blue"
alias_name = "blue"
alias_command = "bright_black"
git_branch = "bright_cyan"
git_added = "green"
git_modified = "yellow"
git_deleted = "red"
git_untracked = "bright_black"
git_conflict = "bright_red"

[editor]
editor_bg = { r = 46, g = 44, b = 51 }
gutter_bg = { r = 38, g = 36, b = 44 }
status_bg = { r = 130, g = 100, b = 210 }
hint_bg = { r = 28, g = 26, b = 34 }
text_field_bg = { r = 60, g = 60, b = 60 }
sidebar_bg = { r = 21, g = 19, b = 26 }
sidebar_selected_bg = { r = 50, g = 45, b = 65 }
run_panel_bg = { r = 26, g = 24, b = 32 }
gutter_text = { r = 100, g = 95, b = 118 }
status_text = "white"
status_modified = "yellow"
hint_text = { r = 140, g = 222, b = 255 }
cursor_bg = "white"
cursor_text = "black"
extra_cursor_bg = { r = 255, g = 140, b = 154 }
selection_bg = { r = 58, g = 50, b = 85 }
search_match_bg = { r = 48, g = 43, b = 63 }
search_current_bg = { r = 130, g = 100, b = 210 }
border = { r = 50, g = 46, b = 62 }
scrollbar = { r = 38, g = 35, b = 48 }
scrollbar_thumb = { r = 130, g = 100, b = 210 }
indent_guide = { r = 45, g = 41, b = 56 }
sidebar_dir = { r = 134, g = 215, b = 235 }
sidebar_file = { r = 200, g = 200, b = 215 }
sidebar_current = { r = 255, g = 208, b = 145 }
sidebar_selected = "white"
run_header_fg = { r = 95, g = 145, b = 205 }
run_header_unfocused_fg = { r = 45, g = 85, b = 120 }
run_output_fg = { r = 185, g = 198, b = 212 }
"#
        .to_string()
    }

    pub fn get_example_theme_template() -> String {
        r#"# ntc Theme Template
name = "mytheme"
author = "Your Name"
description = "My custom theme"

[syntax]
keyword = "magenta"
string = "green"
comment = "bright_black"
number = "yellow"
type = "cyan"
builtin = "red"
function = "bright_blue"
operator = "white"
punctuation = "bright_black"
attribute = "bright_magenta"
macro_token = "bright_magenta"
regex = "bright_yellow"
tag = "bright_cyan"
constant = "yellow"
normal = "white"
muted = "bright_black"
table_header = "cyan"
table_border = "cyan"
line_number = "yellow"

[shell]
prompt_bracket = "cyan"
prompt_path = "blue"
prompt_watcher = "yellow"
prompt_arrow = "green"
ntc_command = "yellow"
txtf_file = "bright_green"
ral_name = "bright_magenta"
ral_command = "yellow"
ntc_sub_command = "bright_cyan"
sub_sub_command = "bright_blue"
flag1 = "yellow"
flag2 = "bright_yellow"
tp_name = "bright_blue"
tp_path = "cyan"
ral_ls_alias = "cyan"
tp_ls_tp_name = "cyan"
success = "green"
error = "red"
warning = "yellow"
info = "cyan"
muted = "bright_black"
table_header = "cyan"
table_border = "cyan"
line_number = "yellow"
tree_branch = "green"
tree_dir = "blue"
tree_file = "white"
tree_ignored = "bright_black"
tree_size = "yellow"
command_output = "white"
separator = "cyan"
help_header = "cyan"
help_section = "cyan"
help_example = "green"
teleport_name = "bright_blue"
alias_name = "blue"
alias_command = "bright_black"
git_branch = "bright_cyan"
git_added = "green"
git_modified = "yellow"
git_deleted = "red"
git_untracked = "bright_black"
git_conflict = "bright_red"

[editor]
editor_bg = { r = 46, g = 46, b = 54 }
gutter_bg = { r = 36, g = 36, b = 44 }
status_bg = { r = 162, g = 119, b = 255 }
hint_bg = { r = 21, g = 21, b = 29 }
text_field_bg = { r = 60, g = 60, b = 60 }
sidebar_bg = { r = 13, g = 13, b = 21 }
sidebar_selected_bg = { r = 44, g = 44, b = 58 }
run_panel_bg = { r = 22, g = 22, b = 30 }
gutter_text = { r = 108, g = 108, b = 128 }
status_text = "white"
status_modified = "yellow"
hint_text = { r = 130, g = 226, b = 255 }
cursor_bg = "white"
cursor_text = "black"
extra_cursor_bg = { r = 255, g = 140, b = 154 }
selection_bg = { r = 54, g = 51, b = 84 }
search_match_bg = { r = 44, g = 44, b = 58 }
search_current_bg = { r = 162, g = 119, b = 255 }
border = { r = 61, g = 61, b = 77 }
scrollbar = { r = 61, g = 61, b = 77 }
scrollbar_thumb = { r = 162, g = 119, b = 255 }
indent_guide = { r = 50, g = 50, b = 65 }
sidebar_dir = { r = 120, g = 220, b = 232 }
sidebar_file = { r = 200, g = 200, b = 208 }
sidebar_current = { r = 255, g = 202, b = 133 }
sidebar_selected = "white"
run_header_fg = { r = 70, g = 130, b = 180 }
run_header_unfocused_fg = { r = 45, g = 85, b = 120 }
run_output_fg = { r = 180, g = 200, b = 210 }
"#
        .to_string()
    }

    /// Add theme fields that are absent from `content` without touching any
    /// existing value. Comments and unknown keys are preserved; only complete
    /// `key = value` lines are appended to their section.
    pub fn merge_missing_theme_fields(
        content: &str,
        theme_name: &str,
    ) -> Result<(String, Vec<String>), String> {
        let existing: toml::Value = toml::from_str(content).map_err(|e| e.to_string())?;
        let existing_table = existing
            .as_table()
            .ok_or_else(|| "theme file must contain a table".to_string())?;
        let template: toml::Value =
            toml::from_str(&Self::get_example_theme_template()).map_err(|e| e.to_string())?;
        let template_table = template
            .as_table()
            .ok_or_else(|| "theme template is not a table".to_string())?;

        let mut added = Vec::new();
        let mut top_level = Vec::new();
        for key in ["name", "author", "description"] {
            if existing_table.contains_key(key) {
                continue;
            }
            let value = if key == "name" {
                toml::Value::String(theme_name.to_string())
            } else {
                match template_table.get(key) {
                    Some(value) => value.clone(),
                    None => continue,
                }
            };
            top_level.push(format!("{} = {}", key, value));
            added.push(key.to_string());
        }

        let mut section_additions: Vec<(&str, Vec<String>)> = Vec::new();
        for section in ["syntax", "shell", "editor"] {
            let Some(template_section) = template_table.get(section).and_then(|v| v.as_table())
            else {
                continue;
            };
            let existing_section = existing_table.get(section).and_then(|v| v.as_table());
            let mut lines = Vec::new();
            for (key, value) in template_section {
                if existing_section.is_some_and(|table| table.contains_key(key)) {
                    continue;
                }
                lines.push(format!("{} = {}", key, value));
                added.push(format!("{}.{}", section, key));
            }
            if !lines.is_empty() {
                section_additions.push((section, lines));
            }
        }

        if added.is_empty() {
            return Ok((content.to_string(), added));
        }
        let newline = if content.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let mut lines: Vec<String> = content.lines().map(str::to_string).collect();

        if !top_level.is_empty() {
            let first_section = lines
                .iter()
                .position(|line| section_name(line).is_some())
                .unwrap_or(lines.len());
            lines.splice(first_section..first_section, top_level);
        }

        for (section, missing) in section_additions {
            if let Some(start) = lines
                .iter()
                .position(|line| section_name(line) == Some(section))
            {
                let end = lines
                    .iter()
                    .enumerate()
                    .skip(start + 1)
                    .find(|(_, line)| section_name(line).is_some())
                    .map(|(idx, _)| idx)
                    .unwrap_or(lines.len());
                let mut insert_at = end;
                while insert_at > start + 1 && lines[insert_at - 1].trim().is_empty() {
                    insert_at -= 1;
                }
                lines.splice(insert_at..insert_at, missing);
            } else {
                if lines.last().is_some_and(|line| !line.trim().is_empty()) {
                    lines.push(String::new());
                }
                lines.push(format!("[{}]", section));
                lines.extend(missing);
            }
        }

        let mut merged = lines.join(newline);
        merged.push_str(newline);
        toml::from_str::<Theme>(&merged).map_err(|e| e.to_string())?;
        Ok((merged, added))
    }

    /// Fill in fields added by newer ntc releases for one theme file.
    /// Existing values and comments are left untouched.
    pub fn update_theme(name: &str) -> Result<usize, String> {
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        {
            return Err(
                "Theme name can only contain letters, numbers, underscores, and hyphens"
                    .to_string(),
            );
        }
        let themes_dir = Self::themes_dir().ok_or("Failed to get themes directory")?;
        let path = themes_dir.join(format!("{}.ntc_theme", name));
        if !path.exists() {
            return Err(format!("Theme '{}' has no theme file to update", name));
        }
        let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let (merged, added) = Self::merge_missing_theme_fields(&content, name)?;
        if !added.is_empty() {
            fs::write(&path, &merged).map_err(|e| e.to_string())?;
            Self::reload_themes();
        }
        Ok(added.len())
    }

    pub fn create_theme(name: &str) -> Result<(), String> {
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        {
            return Err(
                "Theme name can only contain letters, numbers, underscores, and hyphens"
                    .to_string(),
            );
        }
        let themes_dir = Self::themes_dir().ok_or("Failed to get themes directory")?;
        fs::create_dir_all(&themes_dir).map_err(|e| e.to_string())?;
        let theme_path = themes_dir.join(format!("{}.ntc_theme", name));
        if theme_path.exists() {
            return Err(format!("Theme '{}' already exists", name));
        }
        let mut content = Self::get_example_theme_template();
        content = content.replace("name = \"mytheme\"", &format!("name = \"{}\"", name));
        fs::write(&theme_path, content).map_err(|e| e.to_string())?;
        let _ = crate::shell::commands::builtin::ne::editor::edit_file(&theme_path);
        Self::reload_themes();
        Ok(())
    }

    pub fn rename_theme(old_name: &str, new_name: &str) -> Result<(), String> {
        if !Self::theme_exists(old_name) {
            return Err(format!("Theme '{}' not found", old_name));
        }
        if Self::theme_exists(new_name) {
            return Err(format!("Theme '{}' already exists", new_name));
        }
        let themes_dir = Self::themes_dir().ok_or("Failed to get themes directory")?;
        let old_path = themes_dir.join(format!("{}.ntc_theme", old_name));
        let new_path = themes_dir.join(format!("{}.ntc_theme", new_name));
        fs::rename(&old_path, &new_path).map_err(|e| e.to_string())?;
        let current = Self::current();
        if current.name == old_name {
            drop(current);
            Self::set_theme(new_name);
        }
        Self::reload_themes();
        Ok(())
    }

    pub fn remove_theme(name: &str) -> Result<(), String> {
        if name == "default" {
            return Err("Cannot remove the built-in theme 'default'".to_string());
        }
        if !Self::theme_exists(name) {
            return Err(format!("Theme '{}' not found", name));
        }
        let current = Self::current();
        if current.name == name {
            return Err(format!(
                "Cannot remove the current theme '{}'; switch to another theme first",
                name
            ));
        }
        drop(current);
        let themes_dir = Self::themes_dir().ok_or("Failed to get themes directory")?;
        let theme_path = themes_dir.join(format!("{}.ntc_theme", name));
        fs::remove_file(theme_path).map_err(|e| e.to_string())?;
        Self::reload_themes();
        Ok(())
    }

    pub fn get_theme_info(name: &str) -> Option<Theme> {
        Self::global().ensure_themes_loaded();
        let themes = Self::global().available_themes.read().ok()?;
        themes.get(name).cloned()
    }

    pub fn theme_exists(name: &str) -> bool {
        Self::global().ensure_themes_loaded();
        let themes = Self::global().available_themes.read().ok();
        themes.is_some_and(|t| t.contains_key(name))
    }

    pub fn export_theme(name: &str, output_path: &std::path::Path) -> Result<(), String> {
        let theme = Self::get_theme_info(name).ok_or(format!("Theme '{}' not found", name))?;
        let content = toml::to_string_pretty(&theme).map_err(|e| e.to_string())?;
        fs::write(output_path, content).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn import_theme(path: &std::path::Path) -> Result<(), String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let theme: Theme = toml::from_str(&content).map_err(|e| e.to_string())?;
        let themes_dir = Self::themes_dir().ok_or("Failed to get themes directory")?;
        fs::create_dir_all(&themes_dir).map_err(|e| e.to_string())?;
        let dest = themes_dir.join(format!("{}.ntc_theme", theme.name));
        fs::write(&dest, content).map_err(|e| e.to_string())?;
        Self::reload_themes();
        Ok(())
    }

    pub fn reload_themes() {
        let current_name = Self::current().name.clone();
        let mut themes = Self::global()
            .available_themes
            .write()
            .unwrap_or_else(|e| e.into_inner());
        *themes = Self::load_themes();
        Self::global().themes_loaded.store(true, Ordering::Release);
        // Re-read the active theme too, so edits to the theme file currently
        // in use take effect on the next frame instead of only after restart.
        if let Some(theme) = themes.get(&current_name).cloned() {
            drop(themes);
            let mut current = Self::global()
                .current_theme
                .write()
                .unwrap_or_else(|e| e.into_inner());
            *current = theme;
        }
    }

    pub fn install_theme(path: &std::path::Path) -> Result<(), String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let theme: Theme = toml::from_str(&content).map_err(|e| e.to_string())?;
        let themes_dir = Self::themes_dir().ok_or("Failed to get themes directory")?;
        fs::create_dir_all(&themes_dir).map_err(|e| e.to_string())?;
        let dest = themes_dir.join(format!("{}.ntc_theme", theme.name));
        fs::write(&dest, content).map_err(|e| e.to_string())?;
        Self::reload_themes();
        Ok(())
    }

    pub fn take_theme_changed() -> bool {
        THEME_CHANGED.swap(false, Ordering::Acquire)
    }
}

/// Fill editor fields added after a theme file was written. A missing
/// `text_field_bg` follows the theme's editor background instead of the
/// serde default, so older and custom themes don't keep a dark input box.
/// Fill the editor fields a theme file written by an older release leaves
/// out. Test-only: loading paths go through [`ThemeManager::load_theme_file`].
#[cfg(test)]
fn apply_missing_editor_defaults(content: &str, theme: &mut Theme) {
    let defines_text_field = toml::from_str::<toml::Value>(content)
        .ok()
        .and_then(|doc| {
            doc.get("editor")
                .and_then(|editor| editor.get("text_field_bg"))
                .map(|_| ())
        })
        .is_some();
    if !defines_text_field {
        theme.editor.text_field_bg = ThemeColor::input_bg_from(&theme.editor.editor_bg);
    }
}

/// Parse a bare `[section]` header. Inline comments are ignored.
fn section_name(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let without_comment = trimmed
        .split_once('#')
        .map_or(trimmed, |(head, _)| head.trim());
    without_comment
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

#[derive(Debug, Serialize, Deserialize)]
struct ThemeConfig {
    current_theme: String,
}

// ============================================================================
// Convenience macro for shell coloring
// ============================================================================

/// Apply shell theme color (unified raw-ANSI: identical on every OS,
/// plain when `setc OFF` / `NO_COLOR` / `TERM=dumb`).
/// Example: `ntc_shell_color!("hello", success)`
#[macro_export]
macro_rules! ntc_shell_color {
    ($str:expr, $field:ident) => {{
        let _theme = $crate::utils::theme::ThemeManager::current();
        let _c = _theme.shell.$field.clone();
        drop(_theme);
        _c.paint_ansi($str)
    }};
}

// Legacy themed! macro, kept for compatibility (now unified raw-ANSI).
#[macro_export]
macro_rules! themed {
    ($str:expr, $color:expr) => {{
        let _theme = $crate::utils::theme::ThemeManager::current();
        let _c = $color(&_theme.shell).clone();
        drop(_theme);
        _c.paint_ansi($str)
    }};
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::theme::ThemeColor;

    #[test]
    fn merge_adds_missing_fields_without_overriding_existing_ones() {
        let content = "# keep this comment\nname = \"mine\"\n\n[syntax]\nkeyword = \"red\"\n\n[shell]\nprompt_path = \"blue\"\n";
        let (merged, added) = ThemeManager::merge_missing_theme_fields(content, "mine").unwrap();

        assert!(merged.contains("# keep this comment"));
        assert!(merged.contains("keyword = \"red\""));
        assert!(merged.contains("prompt_path = \"blue\""));
        assert!(merged.contains("string = \"green\""));
        assert!(merged.contains("[editor]"));
        assert!(!merged.contains("keyword = \"magenta\""));
        assert!(added.iter().any(|key| key == "syntax.string"));
        assert!(added.iter().any(|key| key == "shell.prompt_bracket"));
        assert!(added.iter().any(|key| key == "shell.ral_ls_alias"));
        assert!(added.iter().any(|key| key == "shell.tp_ls_tp_name"));

        let theme: Theme = toml::from_str(&merged).unwrap();
        assert_eq!(theme.name, "mine");
        assert_eq!(theme.syntax.keyword, ThemeColor::Red);
        assert_eq!(theme.shell.prompt_path, ThemeColor::Blue);
        assert_eq!(theme.shell.ral_ls_alias, ThemeColor::Cyan);
        assert_eq!(theme.shell.tp_ls_tp_name, ThemeColor::Cyan);
    }

    #[test]
    fn merge_empty_theme_starts_with_the_requested_name() {
        let (merged, added) = ThemeManager::merge_missing_theme_fields("", "empty").unwrap();
        assert!(merged.starts_with("name = \"empty\""));
        assert!(added.iter().any(|key| key == "syntax.keyword"));
        let theme: Theme = toml::from_str(&merged).unwrap();
        assert_eq!(theme.name, "empty");
    }

    #[test]
    fn merge_leaves_a_complete_theme_byte_for_byte_unchanged() {
        let content = ThemeManager::get_example_theme_template();
        let (merged, added) =
            ThemeManager::merge_missing_theme_fields(&content, "mytheme").unwrap();
        assert!(added.is_empty());
        assert_eq!(merged, content);
    }

    #[test]
    fn missing_text_field_bg_follows_editor_bg() {
        let content = "name = \"old\"\n[editor]\neditor_bg = { r = 20, g = 21, b = 22 }\n";
        let mut theme: Theme = toml::from_str(content).unwrap();
        apply_missing_editor_defaults(content, &mut theme);
        assert_eq!(
            theme.editor.text_field_bg,
            ThemeColor::input_bg_from(&theme.editor.editor_bg)
        );
        assert_ne!(
            theme.editor.text_field_bg,
            ThemeColor::Rgb {
                r: 60,
                g: 60,
                b: 60
            }
        );
    }

    #[test]
    fn explicit_text_field_bg_is_not_replaced() {
        let content = "name = \"mine\"\n[editor]\neditor_bg = { r = 20, g = 21, b = 22 }\ntext_field_bg = { r = 1, g = 2, b = 3 }\n";
        let mut theme: Theme = toml::from_str(content).unwrap();
        apply_missing_editor_defaults(content, &mut theme);
        assert_eq!(
            theme.editor.text_field_bg,
            ThemeColor::Rgb { r: 1, g: 2, b: 3 }
        );
    }

    #[test]
    fn text_field_fallback_contrasts_with_editor_bg() {
        assert_eq!(
            ThemeColor::input_bg_from(&ThemeColor::Rgb {
                r: 20,
                g: 20,
                b: 20
            }),
            ThemeColor::Rgb {
                r: 56,
                g: 56,
                b: 56
            }
        );
        assert_eq!(
            ThemeColor::input_bg_from(&ThemeColor::Rgb {
                r: 240,
                g: 240,
                b: 240
            }),
            ThemeColor::Rgb {
                r: 216,
                g: 216,
                b: 216
            }
        );
    }
}
