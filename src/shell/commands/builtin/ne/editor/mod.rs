// ── submodules ──────────────────────────────────────────────────────────────

mod commands;
pub(crate) mod complete;
mod core;
mod edit;
mod editor_config;
pub(crate) use editor_config::EditorConfig;
mod helpers;
pub(crate) mod hinter;
mod modes;
mod mouse;
pub(crate) mod nerun;
mod recovery;
mod render;
mod run;
mod template;
pub(crate) mod terminal;
mod types;
mod unicode;

// ── re-exports for sibling modules ──────────────────────────────────────────

pub use types::set_goto_pattern;
pub(crate) use types::take_goto_pattern;
pub(crate) use types::{
    CreateKind, CursorPos, Editor, EditorEncoding, Focus, LayoutSig, Mode, NfeBox, NfeBoxKind,
    NfeConfirm, Snapshot, Tab, ALL_ENCODINGS, DEFAULT_SIDEBAR_WIDTH, GOTO_HIGHLIGHT, GOTO_LINE,
};

pub(crate) use unicode::{
    auto_pair, byte_to_col, char_col_width, ci_find, display_cells, display_col,
    display_col_to_byte, is_ctrl_char, next_char_byte, next_word_byte, prev_char_byte,
    prev_word_byte,
};

pub(crate) use core::save_lines_to;
pub(crate) use helpers::{gutter_width, prompt_yes_no, sel_range, set_status_bar};

// ── public API ──────────────────────────────────────────────────────────────

pub use template::{
    edit_file, edit_file_with_session, init_file, init_super_file, refresh_welcome_file,
    welcome_file_path,
};
#[allow(unused_imports)] // retained public re-exports
pub use template::{
    generate_super_template, generate_template, generate_welcome_content, is_stale_welcome,
    WELCOME_VERSION,
};
