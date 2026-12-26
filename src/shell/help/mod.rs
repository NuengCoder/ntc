//! Help rendering: the compact `help`, the full reference, per-topic sections
//! and Cisco-style contextual help.
//!
//! Command-specific help text lives in each command module
//! (`commands::builtin::<cmd>::help`); the registry in
//! [`crate::shell::commands::builtin`] decides topic lookup and order.

use std::cell::RefCell;

thread_local! {
    /// Test-only sink. When set, help output is captured instead of printed.
    static HELP_SINK: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub(crate) fn write_help_line(args: std::fmt::Arguments<'_>) {
    HELP_SINK.with(|sink| {
        if let Some(out) = sink.borrow_mut().as_mut() {
            use std::fmt::Write;
            let _ = out.write_fmt(args);
            out.push('\n');
        } else {
            println!("{}", args);
        }
    });
}

/// Serializes help captures. The language pack is process-wide, so captures
/// (and tests that install another pack on purpose) must not overlap.
#[cfg(test)]
static CAPTURE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
fn lock_help_captures() -> std::sync::MutexGuard<'static, ()> {
    CAPTURE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Render help through the same code path as the shell, keeping the bytes in
/// a `String`. Used by the golden tests in [`tests`].
///
/// Help text comes from the process-wide language pack, and the goldens are
/// English text. A capture pins the built-in English pack and puts the
/// previous pack back afterwards, so a test that switched language earlier in
/// the run cannot change what a golden test renders.
#[cfg(test)]
fn capture_help<T>(f: impl FnOnce() -> T) -> (T, String) {
    let _guard = lock_help_captures();
    capture_help_pinned(f)
}

/// Capture with an explicitly chosen language pack, restoring whatever pack
/// was active before (and the terminal state) afterwards.
#[cfg(test)]
fn capture_help_with_pack<T>(
    map: std::collections::HashMap<String, String>,
    f: impl FnOnce() -> T,
) -> (T, String) {
    let _guard = lock_help_captures();
    let previous = crate::utils::config::lang::snapshot();
    // The first styled row initializes global Config, which loads the
    // configured language pack. Do that before installing the capture pack.
    let _ = crate::utils::config::Config::global_get_color_enabled();
    crate::utils::config::lang::set_map(map);
    let captured = capture_help_current(f);
    crate::utils::config::lang::set_map(previous);
    captured
}

/// Pin the built-in English pack for a capture; the caller holds the lock.
#[cfg(test)]
fn capture_help_pinned<T>(f: impl FnOnce() -> T) -> (T, String) {
    let previous = crate::utils::config::lang::snapshot();
    let _ = crate::utils::config::Config::global_get_color_enabled();
    crate::utils::config::lang::set_map(crate::utils::config::lang::en::build_map());
    let captured = capture_help_current(f);
    crate::utils::config::lang::set_map(previous);
    captured
}

/// Capture the currently installed language pack and restore terminal state.
#[cfg(test)]
fn capture_help_current<T>(f: impl FnOnce() -> T) -> (T, String) {
    let previous_ascii = crate::utils::terminal::is_ascii_mode();
    let previous_modern = crate::utils::terminal::is_ui_modern();
    // Goldens pin the full box-drawing (modern) UI: another test loading
    // config in a non-TTY test process can toggle the auto ASCII fallback
    // globally, and `ui normal` (the default) is simple ASCII.
    crate::utils::terminal::set_ascii_mode(false);
    crate::utils::terminal::set_ui_modern(true);
    HELP_SINK.with(|sink| *sink.borrow_mut() = Some(String::new()));
    let result = f();
    let out = HELP_SINK.with(|sink| sink.borrow_mut().take().unwrap_or_default());
    crate::utils::terminal::set_ascii_mode(previous_ascii);
    crate::utils::terminal::set_ui_modern(previous_modern);
    (result, out)
}

macro_rules! outln {
    () => {
        $crate::shell::help::write_help_line(format_args!(""))
    };
    ($($arg:tt)*) => {
        $crate::shell::help::write_help_line(format_args!($($arg)*))
    };
}

pub(crate) use outln;

pub(crate) mod format;

mod category;
mod compact;
mod contextual;

#[cfg(test)]
mod tests;

pub(crate) use self::category::print_category_help;
pub(crate) use self::compact::{print_compact_help, print_interactive_help};
pub(crate) use self::contextual::{print_contextual_help, strip_help_suffix};
pub(crate) use crate::shell::commands::builtin::deadlock::help::print_deadlock_help_section;
pub(crate) use crate::shell::commands::builtin::ndb::help::print_ndb_help_section;
pub(crate) use crate::shell::commands::builtin::tp::help::print_tp_help_section;

/// Print a single help section for `help <topic>` / `<cmd> -h`.
/// Returns false when the topic is unknown.
pub(crate) fn print_topic_help(topic: &str) -> bool {
    let Some(section) = crate::shell::commands::core::help::find_topic(topic) else {
        return false;
    };
    (section.render)();
    true
}

/// Print the generic "run this" row used by contextual help.
pub(crate) fn print_cr() {
    outln!("{}", crate::t!("help.context.cr"));
}
