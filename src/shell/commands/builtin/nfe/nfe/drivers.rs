//! Terminal image adapters, modelled on Yazi's `yazi-adapter`.
//!
//! Detection is a table of ordered *drivers* rather than an if-chain.
//! Each driver answers "do I match this environment?" with the evidence
//! that made it match, so the chosen backend is always explainable
//! (`nfe env` prints the table the same way `ya env` does).
//!
//! Precedence (first match wins):
//!
//! 1. `NFE_IMG` / `NFE_SIXEL` override
//! 2. [`DriverKind::Kgp`] — Kitty graphics (kitty, Ghostty, st-graphics)
//! 3. [`DriverKind::Iip`] — iTerm2 inline images (iTerm2, WezTerm,
//!    VSCode, Tabby, Warp). Yazi routes these here too: the OSC 1337
//!    payload is the protocol those terminals document.
//! 4. [`DriverKind::Sixel`] — trusted env markers, then a DA1 probe
//! 5. [`DriverKind::Cells`] — sextant/half-block text cells
//!
//! `Cells` always matches, so the table never runs dry.

use super::sixel::da1_advertises_sixel;

/// Minimal env snapshot for detection. Presence matters for the
/// `_SESSION` / `_WINDOW_ID` markers, hence the empty-string default:
/// an unset variable and an empty one both mean "absent".
pub type Env = std::collections::HashMap<String, String>;

/// Every variable the driver table reads. Adding one here is enough
/// for the matchers below.
pub const ENV_KEYS: &[&str] = &[
    "NFE_IMG",
    "NFE_SIXEL",
    "KITTY_WINDOW_ID",
    "WT_SESSION",
    "TERM",
    "TERM_PROGRAM",
    "TERM_PROGRAM_VERSION",
    "VTE_VERSION",
    "KONSOLE_VERSION",
    "XDG_SESSION_TYPE",
    "TMUX",
    "ZELLIJ",
];

pub fn snapshot_env() -> Env {
    let mut m = Env::new();
    for k in ENV_KEYS {
        m.insert((*k).to_string(), std::env::var(k).unwrap_or_default());
    }
    m
}

fn env_is(env: &Env, key: &str) -> bool {
    env.get(key).map(|v| !v.is_empty()).unwrap_or(false)
}

fn term_is(env: &Env, val: &str) -> bool {
    env.get("TERM").map(|v| v == val).unwrap_or(false)
}

fn term_starts(env: &Env, val: &str) -> bool {
    env.get("TERM")
        .map(|v| v.starts_with(val))
        .unwrap_or(false)
}

fn prog_is(env: &Env, vals: &[&str]) -> bool {
    env.get("TERM_PROGRAM")
        .map(|v| vals.iter().any(|x| v.eq_ignore_ascii_case(x)))
        .unwrap_or(false)
}

/// Pixel transport a driver delivers. `Sextant` is the universal
/// text-cell fallback (also used for the `Cells` driver).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Kitty graphics protocol (`ESC _ G ... ST`).
    Kitty,
    /// iTerm2 inline images (OSC 1337 `File=inline=1`).
    Iip,
    /// Sixel DCS graphics.
    Sixel,
    /// Sextant micro-blocks (universal fallback).
    Sextant,
}

impl Backend {
    /// Short name for the status line / viewer title.
    pub fn label(self) -> &'static str {
        match self {
            Backend::Kitty => "kitty",
            Backend::Iip => "iip",
            Backend::Sixel => "sixel",
            Backend::Sextant => "sextants",
        }
    }

    /// True when the backend paints real pixels (needs erase-on-change).
    pub fn is_pixels(self) -> bool {
        self != Backend::Sextant
    }
}

/// Driver identity, in precedence order. `label` is what the report
/// prints — the same tokens Yazi's `ya env` uses (`Kgp`, `Iip`,
/// `Sixel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverKind {
    /// Kitty graphics protocol, unicode placeholders / direct transmit.
    Kgp,
    /// iTerm2 inline images protocol (OSC 1337).
    Iip,
    /// Sixel DCS.
    Sixel,
    /// Text cells (sextant micro-blocks).
    Cells,
}

impl DriverKind {
    pub fn label(self) -> &'static str {
        match self {
            DriverKind::Kgp => "Kgp",
            DriverKind::Iip => "Iip",
            DriverKind::Sixel => "Sixel",
            DriverKind::Cells => "Cells",
        }
    }

    pub fn backend(self) -> Backend {
        match self {
            DriverKind::Kgp => Backend::Kitty,
            DriverKind::Iip => Backend::Iip,
            DriverKind::Sixel => Backend::Sixel,
            DriverKind::Cells => Backend::Sextant,
        }
    }
}

/// One entry in the driver table.
pub struct Driver {
    pub kind: DriverKind,
    /// Matcher: `None` = no match, `Some(evidence)` = matched via that
    /// env marker (the reason shown in the status line and report).
    matcher: fn(&Env, Option<bool>) -> Option<&'static str>,
}

/// Ordered driver table. First match wins; `Cells` closes the list.
pub static DRIVERS: &[Driver] = &[
    Driver {
        kind: DriverKind::Kgp,
        matcher: match_kgp,
    },
    Driver {
        kind: DriverKind::Iip,
        matcher: match_iip,
    },
    Driver {
        kind: DriverKind::Sixel,
        matcher: match_sixel,
    },
    Driver {
        kind: DriverKind::Cells,
        matcher: match_cells,
    },
];

/// Kitty family: the terminal speaks the Kitty graphics protocol
/// natively (kitty itself, Ghostty, st-graphics).
fn match_kgp(env: &Env, _da1: Option<bool>) -> Option<&'static str> {
    if env_is(env, "KITTY_WINDOW_ID") || term_is(env, "xterm-kitty") {
        return Some("kitty-env");
    }
    if term_is(env, "xterm-ghostty") || prog_is(env, &["ghostty"]) {
        return Some("ghostty-env");
    }
    if term_is(env, "st-256color") || term_starts(env, "st-graphics") {
        return Some("st-graphics");
    }
    None
}

/// iTerm2 inline images (OSC 1337 `File=inline=1`). All of these
/// terminals document that protocol; some also accept Kitty graphics,
/// but OSC 1337 is the one every one of them honours.
fn match_iip(env: &Env, _da1: Option<bool>) -> Option<&'static str> {
    if prog_is(env, &["iTerm.app", "iTerm2"]) {
        return Some("iip-iterm");
    }
    if prog_is(env, &["WezTerm", "wezterm"]) {
        return Some("iip-wezterm");
    }
    if prog_is(env, &["vscode"]) {
        return Some("iip-vscode");
    }
    if prog_is(env, &["Tabby", "WarpTerminal", "Warp"]) {
        return Some("iip-inline");
    }
    None
}

/// Sixel. Windows Terminal is trusted outright: its ConPTY drops the
/// ESC byte of a DA1 reply (microsoft/terminal#17813), so a negative
/// probe must not veto a known-capable terminal. Same for foot.
fn match_sixel(env: &Env, da1: Option<bool>) -> Option<&'static str> {
    if env_is(env, "WT_SESSION") {
        return Some("sixel-wt");
    }
    if term_starts(env, "foot") {
        return Some("sixel-foot");
    }
    if prog_is(env, &["BlackBox"]) {
        return Some("sixel-blackbox");
    }
    if term_is(env, "xterm-sixel") || term_starts(env, "xterm-sixel") {
        return Some("sixel-term");
    }
    // Ambiguous terminals (mintty, xterm, patched st/rxvt, tmux):
    // the probe decides.
    match da1 {
        Some(true) => Some("sixel-da1"),
        _ => None,
    }
}

/// Universal fallback — always matches.
fn match_cells(_env: &Env, _da1: Option<bool>) -> Option<&'static str> {
    Some("textcells")
}

/// A detection outcome: which driver won, its transport, and the
/// evidence that selected it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detection {
    pub kind: DriverKind,
    pub backend: Backend,
    pub reason: &'static str,
}

impl Detection {
    /// `Adapter Drivers.matches: Kgp` — the `ya env` line.
    pub fn report_matches(&self) -> String {
        format!("Adapter Drivers.matches: {}", self.kind.label())
    }
}

/// Run the driver table over an env snapshot plus an optional DA1
/// answer (`None` = not probed).
pub fn detect(env: &Env, da1: Option<bool>) -> Detection {
    if let Some((backend, reason)) = env_override(env) {
        let kind = match backend {
            Backend::Kitty => DriverKind::Kgp,
            Backend::Iip => DriverKind::Iip,
            Backend::Sixel => DriverKind::Sixel,
            Backend::Sextant => DriverKind::Cells,
        };
        return Detection {
            kind,
            backend,
            reason,
        };
    }
    for driver in DRIVERS {
        if let Some(reason) = (driver.matcher)(env, da1) {
            return Detection {
                kind: driver.kind,
                backend: driver.kind.backend(),
                reason,
            };
        }
    }
    // Unreachable: `Cells` matches unconditionally.
    Detection {
        kind: DriverKind::Cells,
        backend: Backend::Sextant,
        reason: "textcells",
    }
}

/// Backwards-compatible two-tuple view of [`detect`].
pub fn detect_backend(env: &Env, da1: Option<bool>) -> (Backend, &'static str) {
    let d = detect(env, da1);
    (d.backend, d.reason)
}

/// Manual override via `NFE_IMG`: `kitty` | `iip` | `sixel` | `cells`.
/// The legacy `NFE_SIXEL=0/1` still maps to cells/sixel.
fn env_override(env: &Env) -> Option<(Backend, &'static str)> {
    match env.get("NFE_IMG").map(|s| s.to_lowercase()).as_deref() {
        Some("kitty") | Some("kgp") => return Some((Backend::Kitty, "override")),
        Some("iip") | Some("iterm") => return Some((Backend::Iip, "override")),
        Some("sixel") => return Some((Backend::Sixel, "override")),
        Some("cells") | Some("sextant") | Some("text") => {
            return Some((Backend::Sextant, "override"))
        }
        _ => {}
    }
    match env.get("NFE_SIXEL").map(|s| s.as_str()) {
        Some("0") | Some("off") | Some("false") => return Some((Backend::Sextant, "override")),
        Some("1") | Some("on") | Some("true") => return Some((Backend::Sixel, "override")),
        _ => {}
    }
    None
}

/// True on a legacy Windows console: Windows with no WT_SESSION,
/// no Kitty markers, and no TERM/TERM_PROGRAM at all (double-clicked
/// conhost). No pixel protocol can ever work there; console fonts
/// also lack sextant glyphs, so Half blocks are the correct default.
pub fn is_legacy_console(env: &Env) -> bool {
    #[cfg(not(windows))]
    {
        let _ = env;
        false
    }
    #[cfg(windows)]
    {
        !env_is(env, "WT_SESSION")
            && !env_is(env, "KITTY_WINDOW_ID")
            && !prog_is(env, &["ghostty", "WezTerm", "iTerm.app", "vscode"])
            && env.get("TERM").map(|v| v.is_empty()).unwrap_or(true)
    }
}

/// Default text-cell density: legacy conhost gets Half blocks,
/// everything else gets Sextant micro-blocks.
pub fn default_image_mode(env: &Env) -> super::image::ImageMode {
    if is_legacy_console(env) {
        super::image::ImageMode::Half
    } else {
        super::image::ImageMode::Sextant
    }
}

/// True when the env (without any probe) leaves the backend genuinely
/// ambiguous: classic xterm-likes, screen/tmux, or unknown terms where
/// a DA1 answer for attribute 4 would change the outcome.
pub fn needs_probe(env: &Env) -> bool {
    if env_override(env).is_some() {
        return false;
    }
    // Known-negative terminals: no image protocols exist, probing
    // would only stall the UI for 300ms.
    if prog_is(env, &["vscode", "Apple_Terminal"]) {
        return false;
    }
    if env_is(env, "VTE_VERSION") || env_is(env, "KONSOLE_VERSION") {
        return false;
    }
    if let Some(term) = env.get("TERM") {
        if term == "linux" || term == "dumb" {
            return false;
        }
    }
    // Drivers that already decided without a probe.
    if detect(env, None).backend != Backend::Sextant {
        return false;
    }
    term_starts(env, "xterm") || term_starts(env, "screen") || term_starts(env, "tmux")
}

static BACKEND_PROBE: std::sync::OnceLock<Detection> = std::sync::OnceLock::new();

/// Ask the terminal (DA1, attribute 4 = sixel). `None` on timeout or
/// an unusable reply (no escape framing, no trailing `c`).
pub(super) fn da1_query(timeout_ms: u64) -> Option<bool> {
    let resp = super::sixel::csi_query(b"\x1b[c", 'c', timeout_ms);
    if resp.len() > 3 && resp.contains('\x1b') && resp.ends_with('c') {
        Some(da1_advertises_sixel(&resp))
    } else {
        None
    }
}

/// Detect once per process: override, driver table, then (only for
/// genuinely ambiguous terms) a single DA1 round-trip.
pub fn detect_cached() -> (Backend, &'static str) {
    let d = *BACKEND_PROBE.get_or_init(|| {
        let env = snapshot_env();
        if !needs_probe(&env) {
            return detect(&env, None);
        }
        detect(&env, da1_query(300))
    });
    (d.backend, d.reason)
}

/// Rich cached detection (driver id included) for reports.
pub fn detect_cached_detection() -> Detection {
    detect_cached();
    *BACKEND_PROBE.get().unwrap_or(&Detection {
        kind: DriverKind::Cells,
        backend: Backend::Sextant,
        reason: "textcells",
    })
}

/// `nfe env` output: the adapter table, exactly as Yazi's `ya env`
/// shows it, plus the facts the backend choice depends on.
pub fn report_lines() -> Vec<String> {
    let env = snapshot_env();
    let d = detect_cached_detection();
    let (cw, ch) = super::sixel::cell_pixel_size();
    let mut out = Vec::new();
    out.push(d.report_matches());
    out.push(format!("Adapter backend: {}", d.backend.label()));
    out.push(format!("Adapter reason: {}", d.reason));
    out.push(format!("Adapter cell-size: {}x{} px", cw, ch));
    out.push(format!(
        "Adapter probe-needed: {}",
        if needs_probe(&env) { "yes" } else { "no" }
    ));
    out.push(format!(
        "Adapter legacy-console: {}",
        if is_legacy_console(&env) { "yes" } else { "no" }
    ));
    for key in ["TERM", "TERM_PROGRAM", "TERM_PROGRAM_VERSION", "XDG_SESSION_TYPE"] {
        if let Some(v) = env.get(key).filter(|v| !v.is_empty()) {
            out.push(format!("Env {}: {}", key, v));
        }
    }
    if env_is(&env, "TMUX") {
        out.push("Env TMUX: set (passthrough must be enabled for pixels)".to_string());
    }
    if env_is(&env, "ZELLIJ") {
        out.push("Env ZELLIJ: set (Kitty-old/Sixel only)".to_string());
    }
    let (text, grids, listings) = super::preload::stats();
    out.push(format!(
        "Preload: {} text, {} grids, {} listings",
        text, grids, listings
    ));
    let (files, bytes) = super::cache::cache_size();
    out.push(format!("Thumb cache: {} files, {} KiB", files, bytes / 1024));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_of(pairs: &[(&str, &str)]) -> Env {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn kitty_family_resolves_to_kgp() {
        for env in [
            env_of(&[("KITTY_WINDOW_ID", "1")]),
            env_of(&[("TERM", "xterm-kitty")]),
            env_of(&[("TERM", "xterm-ghostty")]),
            env_of(&[("TERM_PROGRAM", "ghostty")]),
        ] {
            let d = detect(&env, None);
            assert_eq!(d.kind, DriverKind::Kgp);
            assert_eq!(d.backend, Backend::Kitty);
        }
    }

    #[test]
    fn inline_protocol_terminals_resolve_to_iip() {
        for prog in [
            "iTerm.app",
            "iTerm2",
            "WezTerm",
            "wezterm",
            "vscode",
            "Tabby",
            "WarpTerminal",
        ] {
            let d = detect(&env_of(&[("TERM_PROGRAM", prog)]), None);
            assert_eq!(d.kind, DriverKind::Iip, "{}", prog);
            assert_eq!(d.backend, Backend::Iip, "{}", prog);
        }
    }

    #[test]
    fn sixel_markers_and_probe() {
        let d = detect(&env_of(&[("WT_SESSION", "abc")]), None);
        assert_eq!((d.kind, d.reason), (DriverKind::Sixel, "sixel-wt"));
        let d = detect(&env_of(&[("TERM", "foot")]), None);
        assert_eq!((d.kind, d.reason), (DriverKind::Sixel, "sixel-foot"));
        // Ambiguous xterm: probe decides.
        let xterm = env_of(&[("TERM", "xterm-256color")]);
        assert!(needs_probe(&xterm));
        assert_eq!(detect(&xterm, Some(true)).kind, DriverKind::Sixel);
        assert_eq!(detect(&xterm, Some(false)).kind, DriverKind::Cells);
        assert_eq!(detect(&xterm, None).kind, DriverKind::Cells);
    }

    #[test]
    fn cells_is_the_universal_fallback() {
        let d = detect(&Env::new(), None);
        assert_eq!(d.kind, DriverKind::Cells);
        assert_eq!(d.backend, Backend::Sextant);
        assert_eq!(d.report_matches(), "Adapter Drivers.matches: Cells");
    }

    #[test]
    fn precedence_kgp_before_iip_before_sixel() {
        // A terminal advertising both Kitty and inline: Kgp wins.
        let d = detect(
            &env_of(&[("KITTY_WINDOW_ID", "1"), ("TERM_PROGRAM", "iTerm.app")]),
            None,
        );
        assert_eq!(d.kind, DriverKind::Kgp);
        // Inline before Sixel: iTerm2 has no sixel, but a probe must
        // not demote it if one leaked through.
        let d = detect(&env_of(&[("TERM_PROGRAM", "vscode")]), Some(true));
        assert_eq!(d.kind, DriverKind::Iip);
    }

    #[test]
    fn override_wins_and_names_itself() {
        let d = detect(&env_of(&[("NFE_IMG", "cells"), ("WT_SESSION", "x")]), None);
        assert_eq!((d.backend, d.reason), (Backend::Sextant, "override"));
        let d = detect(&env_of(&[("NFE_IMG", "iip")]), None);
        assert_eq!((d.kind, d.backend), (DriverKind::Iip, Backend::Iip));
        let d = detect(&env_of(&[("NFE_SIXEL", "1")]), None);
        assert_eq!((d.kind, d.backend), (DriverKind::Sixel, Backend::Sixel));
    }

    #[test]
    fn negative_markers_skip_probe() {
        for env in [
            env_of(&[("TERM_PROGRAM", "vscode")]),
            env_of(&[("TERM_PROGRAM", "Apple_Terminal")]),
            env_of(&[("VTE_VERSION", "1")]),
            env_of(&[("KONSOLE_VERSION", "1")]),
            env_of(&[("TERM", "linux")]),
            env_of(&[("TERM", "dumb")]),
        ] {
            assert!(!needs_probe(&env), "{:?}", env);
        }
        assert!(needs_probe(&env_of(&[("TERM", "xterm-256color")])));
        assert!(needs_probe(&env_of(&[("TERM", "tmux-256color")])));
    }

    #[test]
    fn legacy_console_defaults_to_half() {
        let bare = Env::new();
        #[cfg(windows)]
        assert_eq!(default_image_mode(&bare), super::super::image::ImageMode::Half);
        #[cfg(not(windows))]
        assert_eq!(
            default_image_mode(&bare),
            super::super::image::ImageMode::Sextant
        );
        assert_eq!(
            default_image_mode(&env_of(&[("WT_SESSION", "x")])),
            super::super::image::ImageMode::Sextant
        );
    }

    #[test]
    fn report_starts_with_the_matches_line() {
        let lines = report_lines();
        assert!(lines[0].starts_with("Adapter Drivers.matches: "));
        assert!(lines.iter().any(|l| l.starts_with("Adapter backend: ")));
        assert!(lines.iter().any(|l| l.starts_with("Adapter reason: ")));
    }
}
