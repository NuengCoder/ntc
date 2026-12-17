// src/utils/mod.rs
// ntc utility modules — all core library modules that were previously top-level .rs files

pub mod ansi_text;
pub(crate) mod atomic_write;
pub mod backup;
pub mod backup_diff;
pub mod backup_manifest;
#[cfg(not(target_os = "android"))]
pub mod clipboard_image;
pub mod config;
pub mod explorer;
pub mod filetype;
pub mod frame_log;
pub mod fuzzy;
pub mod git;
pub(crate) mod gpu;
pub mod interactive;
pub mod navigator;
pub mod os_env;
pub mod output;
pub mod paths;
pub(crate) mod pattern;
pub mod performance;
pub mod qsc;
pub mod search;
pub mod serve_info;
pub mod session;
pub mod syntax;
pub mod teleport;
pub mod terminal;
#[cfg(test)]
pub mod test_support;
pub mod theme;
pub mod watcher;
pub(crate) mod wifi;
