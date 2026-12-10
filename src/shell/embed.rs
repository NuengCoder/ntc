// src/shell/embed.rs
//! Embedder protocol for scripted shells.
//!
//! A scripted `ntc` (piped stdin) executes one line after another and prints
//! whatever the commands print. That is enough for `printf 'a\nb' | ntc`, but
//! a wrapper that wants to drive the shell — the `serve tutorial` lab is the
//! first one — needs to know where one command's output ends and what the
//! shell looks like afterwards.
//!
//! Setting `NTC_EMBED_MARKER` to a token turns that into a protocol: after
//! every executed line the shell prints one line
//!
//! ```text
//! <token> {"cwd":"…","ok":true,"tutorial":{"lesson":"cd","step":1,…}}
//! ```
//!
//! so the wrapper can read up to the marker, split the command's own output
//! from the status, and follow the working folder and the lesson step without
//! re-implementing any of the shell's rules. The token is chosen by the
//! wrapper (a per-session random string), which keeps it out of ordinary
//! output; the protocol is off unless the variable is set, so a normal
//! `printf | ntc` run is byte-for-byte what it always was.

use crate::navigator::Navigator;
use serde_json::{json, Value};

/// Environment variable that switches the protocol on.
pub(crate) const MARKER_ENV: &str = "NTC_EMBED_MARKER";

/// The configured token, if any.
pub(crate) fn marker_token() -> Option<String> {
    std::env::var(MARKER_ENV)
        .ok()
        .map(|token| token.trim().to_string())
        .filter(|token| !token.is_empty())
}

/// One status line for the wrapper: where the shell is, whether the line
/// failed, and — in tutorial mode — the lesson and step it now stands on.
pub(crate) fn status_line(nav: &Navigator, ok: bool) -> Option<String> {
    let token = marker_token()?;
    Some(format!("{} {}", token, status_json(nav, ok)))
}

fn status_json(nav: &Navigator, ok: bool) -> Value {
    let tutorial = crate::shell::commands::builtin::tutorial::tutorial::progress()
        .map(|progress| {
            json!({
                "lesson": progress.lesson,
                "step": progress.step,
                "steps": progress.steps,
                "done": progress.done,
            })
        })
        .unwrap_or(Value::Null);
    json!({
        "cwd": nav.current_path().display().to_string(),
        "ok": ok,
        "tutorial": tutorial,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_protocol_is_off_without_the_variable() {
        // The test process has no marker set; a normal scripted run must not
        // gain a single extra line.
        if std::env::var(MARKER_ENV).is_err() {
            let nav = Navigator::new().unwrap();
            assert!(status_line(&nav, true).is_none());
        }
    }

    #[test]
    fn a_status_line_carries_the_shell_state() {
        let nav = Navigator::new().unwrap();
        let value = status_json(&nav, false);
        assert!(value["cwd"].as_str().is_some_and(|cwd| !cwd.is_empty()));
        assert_eq!(value["ok"], serde_json::json!(false));
        // No lesson is open in a plain shell, so the field is null, never absent.
        assert!(value.get("tutorial").is_some());
    }
}
