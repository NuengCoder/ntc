// src/shell/mod.rs
// ntc shell module — split from the original single-file shell.rs

pub(crate) mod alias;
pub(crate) mod commands;
pub(crate) mod embed;
pub(crate) mod entry;
pub(crate) mod expand;
pub(crate) mod ext_complete;
pub(crate) mod help;
pub(crate) mod helpers;
mod hinter;
pub(crate) mod idle;
pub(crate) mod pipeline;
pub(crate) mod prompt_highlight;
pub(crate) mod stdin;
pub(crate) mod update_check;
pub(crate) mod venv;

// Re-exports for external callers (lib.rs / main.rs)
pub use entry::run_shell;
pub use entry::run_shell_with_nav;
pub(crate) use helpers::show_nav_view;
pub use venv::detect_active_venv;
