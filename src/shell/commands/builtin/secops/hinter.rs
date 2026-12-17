//! Completion and ghost hints for the `secops>` prompt.
//!
//! The `secops` shell is its own line editor, so it needs its own helper:
//! `firew<TAB>` finishes the command, `firewall <TAB>` lists the firewall
//! verbs, `firewall policy <TAB>` offers `allow`/`block`, and so on. The slot
//! table below is the single source of truth; the ntc prompt's static
//! `CompletionSpec` mirrors its first two levels for `secops <sub> …`.

use rustyline::completion::{Completer, Pair};
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::validate::Validator;
use rustyline::{Cmd, ConditionalEventHandler, Context, Event, EventContext, RepeatCount};
use std::borrow::Cow;
use std::sync::{Arc, Mutex};

/// Commands the `secops>` prompt understands.
const COMMANDS: &[&str] = &[
    "overview",
    "status",
    "firewall",
    "fw",
    "hardening",
    "seos",
    "ports",
    "users",
    "scan",
    "audit",
    "report",
    "clear",
    "help",
    "exit",
];

/// Firewall verbs (`firewall <TAB>`).
const FIREWALL_VERBS: &[&str] = &[
    "status", "rules", "on", "off", "enable", "disable", "policy", "add", "remove", "block",
    "unblock", "program", "log", "profile", "reset", "export", "import",
];

/// Options accepted after `firewall add`.
const ADD_FLAGS: &[&str] = &[
    "--name", "--remote", "--program", "--dir", "--profile", "--desc",
];

const PROTOCOLS: &[&str] = &["tcp", "udp", "any"];
const ACTIONS: &[&str] = &["allow", "block"];
const DIRECTIONS: &[&str] = &["in", "out"];
const PROFILES: &[&str] = &["domain", "private", "public"];
const REPORT_FORMATS: &[&str] = &["markdown", "json", "csv", "both", "all"];

/// Every candidate for `line` up to `pos`, prefix-filtered by the word being
/// typed. Empty when the slot takes free text (a host, a port, a path).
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
    let Some(first) = words.first().map(|w| w.to_lowercase()) else {
        return COMMANDS.to_vec();
    };
    match first.as_str() {
        "firewall" | "fw" => firewall_slot(&words[1..]),
        "report" | "export" => REPORT_FORMATS.to_vec(),
        "scan" => vec!["--top"],
        "audit" | "logs" | "log" => Vec::new(),
        _ => Vec::new(),
    }
}

/// Slot table below `firewall`.
fn firewall_slot(rest: &[&str]) -> Vec<&'static str> {
    let Some(sub) = rest.first().map(|w| w.to_lowercase()) else {
        return FIREWALL_VERBS.to_vec();
    };
    let args: Vec<String> = rest[1..].iter().map(|w| w.to_lowercase()).collect();
    match sub.as_str() {
        // `firewall policy <allow|block>`
        "policy" if args.is_empty() => ACTIONS.to_vec(),
        // `firewall add <port> [proto] [action] [in|out] [flags]`
        "add" => match args.len() {
            0 => Vec::new(),                       // the port
            1 => with_flags(PROTOCOLS),            // proto
            2 => with_flags(ACTIONS),              // action
            3 => with_flags(DIRECTIONS),           // direction
            _ => ADD_FLAGS.to_vec(),
        },
        // `firewall remove <port> [proto]`
        "remove" | "rm" | "delete" if args.len() == 1 => PROTOCOLS.to_vec(),
        // `firewall log <on|off>`
        "log" if args.is_empty() => vec!["on", "off"],
        // `firewall profile <name> <on|off>`
        "profile" if args.is_empty() => PROFILES.to_vec(),
        "profile" if args.len() == 1 => vec!["on", "off"],
        // `firewall block <ip> [in|out]`, `firewall program <path> [allow|block]`
        "block" if args.len() == 1 => DIRECTIONS.to_vec(),
        "program" if args.len() == 1 => ACTIONS.to_vec(),
        _ => Vec::new(),
    }
}

/// Values plus the `--flag` names `firewall add` accepts.
fn with_flags(values: &[&'static str]) -> Vec<&'static str> {
    let mut out = values.to_vec();
    out.extend(ADD_FLAGS.iter().copied());
    out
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

/// rustyline helper: ghost hint plus Tab cycling for `secops>`.
///
/// Mirrors the ntc prompt's hinter: the next candidate is shown as ghost
/// text, `Tab` / `Shift-Tab` cycle through the candidates in place without
/// touching the buffer, and `Right` / `End` / `Ctrl+E` accept the ghost.
pub(super) struct SecopsHelper {
    cycle: Arc<Mutex<CycleState>>,
}

impl SecopsHelper {
    pub(super) fn new() -> Self {
        SecopsHelper {
            cycle: Arc::new(Mutex::new(CycleState::default())),
        }
    }

    /// Handle for the Tab key handlers so they can advance the same cycle state.
    pub(super) fn tab_handler(&self, delta: isize) -> SecopsTabCycleHandler {
        SecopsTabCycleHandler {
            cycle: Arc::clone(&self.cycle),
            delta,
        }
    }
}

impl Hinter for SecopsHelper {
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
        // the first candidate; Tab advances (see SecopsTabCycleHandler).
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
/// the line so the hinter shows the next candidate. Never modifies the buffer
/// itself, so Tab stays on the same line; Right / End / Ctrl+E accept the ghost.
pub(super) struct SecopsTabCycleHandler {
    cycle: Arc<Mutex<CycleState>>,
    delta: isize,
}

impl ConditionalEventHandler for SecopsTabCycleHandler {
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
/// Mirrors rustyline's own Right-arrow rule (`has_hint() && cursor at end`);
/// returning `None` keeps the default key behaviour (both move the caret to
/// the end of the line) when there is nothing to complete.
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

impl Completer for SecopsHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        _line: &str,
        _pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        // Completion is driven entirely by the hinter + Tab cycle handlers,
        // like the ntc prompt: Tab never inserts text by itself.
        Ok((0, vec![]))
    }
}

impl Highlighter for SecopsHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        Cow::Borrowed(line)
    }
}

impl Validator for SecopsHelper {}
impl rustyline::Helper for SecopsHelper {}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(line: &str) -> Vec<String> {
        candidates(line, line.len())
    }

    #[test]
    fn the_first_word_lists_the_commands() {
        let all = slot("");
        assert!(all.contains(&"firewall".to_string()), "{all:?}");
        assert!(all.contains(&"report".to_string()), "{all:?}");
        // A prefix narrows the list, case-insensitively.
        assert_eq!(slot("firew"), vec!["firewall".to_string()]);
        assert_eq!(slot("FW"), vec!["fw".to_string()]);
    }

    #[test]
    fn firewall_verbs_and_their_values_are_offered() {
        let verbs = slot("firewall ");
        assert!(verbs.contains(&"policy".to_string()));
        assert!(verbs.contains(&"enable".to_string()), "{verbs:?}");
        assert!(verbs.contains(&"disable".to_string()), "{verbs:?}");
        assert_eq!(slot("firewall policy "), vec!["allow", "block"]);
        assert_eq!(slot("firewall log "), vec!["on", "off"]);
        assert_eq!(
            slot("firewall profile "),
            vec!["domain", "private", "public"]
        );
        assert_eq!(slot("firewall profile domain "), vec!["on", "off"]);
        assert_eq!(slot("firewall block 10.0.0.5 "), vec!["in", "out"]);
        assert_eq!(slot("firewall program C:\\x.exe "), vec!["allow", "block"]);
    }

    #[test]
    fn add_walks_port_protocol_action_direction() {
        // The port itself is free text.
        assert!(slot("firewall add ").is_empty());
        let proto = slot("firewall add 8080 ");
        assert!(proto.contains(&"tcp".to_string()), "{proto:?}");
        assert!(proto.contains(&"--remote".to_string()), "{proto:?}");
        let action = slot("firewall add 8080 tcp ");
        assert!(action.contains(&"allow".to_string()), "{action:?}");
        assert_eq!(slot("firewall add 8080 tcp allow "), {
            let mut expected = DIRECTIONS.to_vec();
            expected.extend(ADD_FLAGS.iter().copied());
            expected
        });
    }

    #[test]
    fn report_scan_and_free_text_slots() {
        assert_eq!(slot("report "), REPORT_FORMATS.to_vec());
        assert_eq!(slot("report js"), vec!["json".to_string()]);
        assert_eq!(slot("scan "), vec!["--top".to_string()]);
        // The host is free text; the flag is still offered after it.
        assert_eq!(slot("scan 10.0.0.1 "), vec!["--top".to_string()]);
        assert!(slot("audit ").is_empty());
    }

    #[test]
    fn the_hint_is_the_rest_of_the_first_candidate() {
        let helper = SecopsHelper::new();
        let history = rustyline::history::MemHistory::new();
        let ctx = Context::new(&history);
        assert_eq!(
            helper.hint("firew", 5, &ctx).as_deref(),
            Some("all"),
            "ghost the rest of 'firewall'"
        );
        // Nothing to ghost on an empty prompt, like the ntc prompt.
        assert_eq!(helper.hint("", 0, &ctx), None);
        // Nothing to add once the word is complete.
        assert_eq!(helper.hint("firewall", 8, &ctx), None);
        // After a trailing space the next slot's first candidate is ghosted.
        assert_eq!(
            helper.hint("firewall ", 9, &ctx).as_deref(),
            Some("status")
        );
    }

    #[test]
    fn cycling_walks_the_candidates_and_wraps() {
        let helper = SecopsHelper::new();
        let history = rustyline::history::MemHistory::new();
        let ctx = Context::new(&history);
        let line = "firewall ";
        // First hint seeds the cycle state on candidate 0.
        assert_eq!(helper.hint(line, line.len(), &ctx).as_deref(), Some("status"));
        // Tab advances the shared cycle index; hint then shows the next verb.
        {
            let mut cyc = helper.cycle.lock().unwrap();
            cyc.index = 1;
        }
        assert_eq!(helper.hint(line, line.len(), &ctx).as_deref(), Some("rules"));
        // Shift-Tab steps back.
        {
            let mut cyc = helper.cycle.lock().unwrap();
            cyc.index = cyc.index.wrapping_add(-1);
        }
        assert_eq!(helper.hint(line, line.len(), &ctx).as_deref(), Some("status"));
        // Stepping back past the first candidate wraps to the last one.
        {
            let mut cyc = helper.cycle.lock().unwrap();
            cyc.index = -1;
        }
        assert_eq!(
            helper.hint(line, line.len(), &ctx).as_deref(),
            Some(FIREWALL_VERBS[FIREWALL_VERBS.len() - 1])
        );
        // Editing the line resets the cycle to the first candidate.
        assert_eq!(helper.hint("firewall p", 10, &ctx).as_deref(), Some("olicy"));
    }
}
