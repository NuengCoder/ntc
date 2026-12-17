//! Completion and ghost hints for the `deadlock>` prompt.
//!
//! Mirrors the `secops>` and ntc prompt helpers: the next candidate is shown
//! as ghost text, `Tab` / `Shift-Tab` cycle through the candidates in place
//! without touching the buffer, and `Right` / `End` / `Ctrl+E` accept the
//! ghost.

use rustyline::completion::{Completer, Pair};
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Cmd, ConditionalEventHandler, Context, Event, EventContext, RepeatCount};
use std::borrow::Cow;
use std::sync::{Arc, Mutex};

/// Commands the `deadlock>` prompt understands.
const COMMANDS: &[&str] = &[
    "ls",
    "clear",
    "add",
    "rmpw",
    "master-pass",
    "forget",
    "destroy",
    "help",
    "exit",
];

/// Every candidate for `line` up to `pos`, prefix-filtered by the word being
/// typed. Empty when the slot takes free text (an entry name or password).
pub(super) fn candidates(line: &str, pos: usize) -> Vec<String> {
    let head = &line[..pos.min(line.len())];
    let typing = !head.is_empty() && !head.ends_with(char::is_whitespace);
    let mut words: Vec<&str> = head.split_whitespace().collect();
    let partial = if typing {
        words.pop().unwrap_or("").to_string()
    } else {
        String::new()
    };

    let slot = slot_words(&words);
    let needle = partial.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    for word in slot {
        if needle.is_empty() || word.to_lowercase().starts_with(&needle) {
            let word = word.to_string();
            if !out.contains(&word) {
                out.push(word);
            }
        }
    }
    out
}

/// The words that may follow `words` (the completed tokens).
fn slot_words(words: &[&str]) -> Vec<&'static str> {
    if words.is_empty() {
        COMMANDS.to_vec()
    } else {
        Vec::new()
    }
}

/// Tab-cycle cursor: remembers the line the ghost was computed for and which
/// candidate index is currently shown. Shared between the hinter (which reads
/// it) and the Tab key handler (which advances it).
#[derive(Debug, Default)]
pub(super) struct CycleState {
    line: String,
    pos: usize,
    index: isize,
}

/// rustyline helper: ghost hint plus Tab cycling for `deadlock>`.
pub(super) struct DeadlockHelper {
    cycle: Arc<Mutex<CycleState>>,
}

impl DeadlockHelper {
    pub(super) fn new() -> Self {
        DeadlockHelper {
            cycle: Arc::new(Mutex::new(CycleState::default())),
        }
    }

    /// Handle for the Tab key handlers so they can advance the same cycle state.
    pub(super) fn tab_handler(&self, delta: isize) -> DeadlockTabCycleHandler {
        DeadlockTabCycleHandler {
            cycle: Arc::clone(&self.cycle),
            delta,
        }
    }
}

impl Hinter for DeadlockHelper {
    type Hint = String;

    fn hint(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> Option<String> {
        if !crate::config::Config::global_get_autosuggest_enabled() {
            return None;
        }
        if pos != line.len() {
            return None;
        }
        let typed = &line[..pos];
        if typed.is_empty() {
            return None;
        }
        let cands = candidates(typed, pos);
        if cands.is_empty() {
            return None;
        }

        // Show the currently-cycled candidate as ghost text. Typing resets to
        // the first candidate; Tab advances (see DeadlockTabCycleHandler).
        let pick: String = {
            let mut cyc = self.cycle.lock().ok()?;
            if cyc.line != typed || cyc.pos != pos {
                cyc.line = typed.to_string();
                cyc.pos = pos;
                cyc.index = 0;
            }
            let index = cyc.index.rem_euclid(cands.len() as isize);
            cands[index as usize].clone()
        };

        // The ghost is the remainder after the word already typed.
        let frag: &str = if typed.ends_with(' ') || typed.ends_with('\t') {
            ""
        } else {
            typed.split_whitespace().last().unwrap_or("")
        };
        match pick.get(frag.len()..) {
            Some(rest) if !rest.is_empty() => Some(rest.to_string()),
            _ => None,
        }
    }
}

/// Tab / Shift-Tab handler: advances the ghost-text cycle index and repaints
/// the line so the hinter shows the next candidate. Never modifies the buffer.
pub(super) struct DeadlockTabCycleHandler {
    cycle: Arc<Mutex<CycleState>>,
    delta: isize,
}

impl ConditionalEventHandler for DeadlockTabCycleHandler {
    fn handle(
        &self,
        _evt: &Event,
        _n: RepeatCount,
        _positive: bool,
        ctx: &EventContext,
    ) -> Option<Cmd> {
        let line = ctx.line();
        let pos = ctx.pos();
        if line.is_empty() {
            return Some(Cmd::Noop);
        }
        if let Ok(mut c) = self.cycle.lock() {
            if c.line != line || c.pos != pos {
                c.line = line.to_string();
                c.pos = pos;
                c.index = 0;
            } else {
                c.index = c.index.wrapping_add(self.delta);
            }
        }
        Some(Cmd::Repaint)
    }
}

/// End / Ctrl+E: accept the ghost hint when one is showing at the caret.
pub(super) struct AcceptHintOrEnd;

impl ConditionalEventHandler for AcceptHintOrEnd {
    fn handle(
        &self,
        _evt: &Event,
        _n: RepeatCount,
        _positive: bool,
        ctx: &EventContext,
    ) -> Option<Cmd> {
        if ctx.line().is_empty() {
            return None;
        }
        if ctx.has_hint() && ctx.pos() == ctx.line().len() {
            Some(Cmd::CompleteHint)
        } else {
            None
        }
    }
}

impl Completer for DeadlockHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        _line: &str,
        _pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        // Completion is driven entirely by the hinter + Tab cycle handlers,
        // like the ntc and secops prompts: Tab never inserts text by itself.
        Ok((0, vec![]))
    }
}

impl Highlighter for DeadlockHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        Cow::Borrowed(line)
    }
}

impl Validator for DeadlockHelper {}
impl rustyline::Helper for DeadlockHelper {}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(line: &str) -> Vec<String> {
        candidates(line, line.len())
    }

    #[test]
    fn the_first_word_lists_the_commands() {
        let all = slot("");
        assert!(all.contains(&"add".to_string()), "{all:?}");
        assert!(all.contains(&"rmpw".to_string()), "{all:?}");
        assert_eq!(slot("rmp"), vec!["rmpw".to_string()]);
        assert_eq!(slot("MASTER"), vec!["master-pass".to_string()]);
    }

    #[test]
    fn entry_names_and_passwords_are_free_text() {
        assert!(slot("rmpw ").is_empty());
        assert!(slot("add ").is_empty());
        assert!(slot("add prod ").is_empty());
    }

    #[test]
    fn the_hint_is_the_rest_of_the_first_candidate() {
        let helper = DeadlockHelper::new();
        let history = rustyline::history::MemHistory::new();
        let ctx = Context::new(&history);
        assert_eq!(helper.hint("rmp", 3, &ctx).as_deref(), Some("w"));
        assert_eq!(helper.hint("", 0, &ctx), None);
        assert_eq!(helper.hint("add", 3, &ctx), None);
        assert_eq!(helper.hint("add prod ", 9, &ctx), None);
    }

    #[test]
    fn cycling_walks_the_candidates_and_wraps() {
        let helper = DeadlockHelper::new();
        let history = rustyline::history::MemHistory::new();
        let ctx = Context::new(&history);
        // First hint seeds the cycle state on candidate 0.
        assert_eq!(helper.hint("m", 1, &ctx).as_deref(), Some("aster-pass"));
        // The command list has no shared prefixes, so wrapping stays on the
        // same candidate; editing the line reseeds the cycle state.
        {
            let mut cyc = helper.cycle.lock().unwrap();
            cyc.index = 7;
        }
        assert_eq!(helper.hint("m", 1, &ctx).as_deref(), Some("aster-pass"));
        assert_eq!(helper.hint("d", 1, &ctx).as_deref(), Some("estroy"));
    }
}
