//! `wi` — live watch interface (fullscreen file-change feed).
//!
//! Opens its own temporary recursive watcher on the target directory and
//! streams Created/Modified/Deleted events. Observe-only: watch trigger
//! aliases never fire while `wi` is open.

pub(crate) mod help;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use crate::navigator::Navigator;
use crate::output::print_error;
use crate::t;
use crate::watcher::{start_watcher, ChangeKind, WatcherHandle};
use anyhow::Result;
use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind,
};
use crossterm::style::{
    Color as CxColor, Print, ResetColor, SetBackgroundColor, SetForegroundColor,
};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{execute, queue};
use std::io::{stdout, Write};
use std::time::{Duration, Instant};
use std::path::{Path, PathBuf};

/// Max live rows kept (oldest dropped from the top).
const MAX_ROWS: usize = 200;

struct LiveEvent {
    kind: ChangeKind,
    name: String,
    file_type: String,
    time: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Filter {
    All,
    Created,
    Modified,
    Deleted,
}

impl Filter {
    fn next(self) -> Self {
        match self {
            Filter::All => Filter::Created,
            Filter::Created => Filter::Modified,
            Filter::Modified => Filter::Deleted,
            Filter::Deleted => Filter::All,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::Created => "created",
            Filter::Modified => "modified",
            Filter::Deleted => "deleted",
        }
    }

    fn matches(self, kind: &ChangeKind) -> bool {
        match self {
            Filter::All => true,
            Filter::Created => *kind == ChangeKind::Created,
            Filter::Modified => *kind == ChangeKind::Modified,
            Filter::Deleted => *kind == ChangeKind::Deleted,
        }
    }
}

fn kind_color(kind: &ChangeKind) -> CxColor {
    match kind {
        ChangeKind::Created => CxColor::Green,
        ChangeKind::Modified => CxColor::Yellow,
        ChangeKind::Deleted => CxColor::Red,
        ChangeKind::Other => CxColor::Cyan,
    }
}

fn kind_label(kind: &ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Created => "created",
        ChangeKind::Modified => "modified",
        ChangeKind::Deleted => "deleted",
        ChangeKind::Other => "changed",
    }
}

fn now_hms() -> String {
    chrono::Local::now().format("%H:%M:%S").to_string()
}

struct Wi {
    events: Vec<LiveEvent>,
    /// Index into `events` of the highlighted row.
    selected: usize,
    /// When true the view sticks to the newest row.
    follow: bool,
    paused: bool,
    /// Events drained while paused (shown in header, not listed).
    skipped: usize,
    filter: Filter,
    created: usize,
    modified: usize,
    deleted: usize,
    term_h: usize,
    term_w: usize,
    root_display: String,
    /// `-c/--cmd`: command to run on each change batch.
    cmd: Option<String>,
    /// `-d/--delay`: quiet seconds before running (<= 0 = immediate).
    delay: i64,
    /// `-l/--log`: append command output to `wi.log` in the watched dir.
    log: bool,
    runs: usize,
    last_status: String,
}

impl Wi {
    fn list_h(&self) -> usize {
        // Header(1) + sep(1) + footer(1) + counters(1).
        self.term_h.saturating_sub(4).max(1)
    }

    fn push(&mut self, ev: LiveEvent) {
        // Count everything even when filtered/paused.
        match ev.kind {
            ChangeKind::Created => self.created += 1,
            ChangeKind::Modified => self.modified += 1,
            ChangeKind::Deleted => self.deleted += 1,
            ChangeKind::Other => {}
        }
        if self.paused {
            self.skipped += 1;
            return;
        }
        if !self.filter.matches(&ev.kind) {
            return;
        }
        self.events.push(ev);
        if self.events.len() > MAX_ROWS {
            let overflow = self.events.len() - MAX_ROWS;
            self.events.drain(..overflow);
        }
        if self.follow {
            self.selected = self.events.len().saturating_sub(1);
        } else if self.selected >= self.events.len() {
            self.selected = self.events.len().saturating_sub(1);
        }
    }

    fn visible_range(&self) -> (usize, usize) {
        let lh = self.list_h();
        if self.events.is_empty() {
            return (0, 0);
        }
        if self.follow {
            let end = self.events.len();
            (end.saturating_sub(lh), end)
        } else {
            let start = self
                .selected
                .saturating_sub(lh.saturating_sub(1))
                .min(self.events.len().saturating_sub(lh.min(self.events.len())));
            (start, (start + lh).min(self.events.len()))
        }
    }

    fn render(&self, stdout: &mut std::io::Stdout) -> std::io::Result<()> {
        let theme = crate::utils::theme::ThemeManager::current();
        let cols = self.term_w.max(20);

        queue!(stdout, terminal::Clear(ClearType::All))?;

        // ── Header ──
        let state = if self.paused {
            format!("PAUSED (+{} skipped)", self.skipped)
        } else {
            "LIVE".to_string()
        };
        let cmd_info = match &self.cmd {
            Some(c) => format!(
                "  |  cmd:{} runs:{} {}",
                truncate_cols(c, 28),
                self.runs,
                self.last_status
            ),
            None => String::new(),
        };
        let header = format!(
            " wi: {}  |  {}  |  C:{} M:{} D:{}  |  filter:{}{} ",
            truncate_cols(&self.root_display, cols.saturating_sub(60).max(10)),
            state,
            self.created,
            self.modified,
            self.deleted,
            self.filter.label(),
            cmd_info,
        );
        queue!(
            stdout,
            MoveTo(0, 0),
            SetForegroundColor(theme.shell.info.to_crossterm()),
            SetBackgroundColor(theme.editor.status_bg.to_crossterm()),
            Print(truncate_cols(&header, cols)),
            ResetColor,
        )?;

        let sep = "\u{2500}".repeat(cols);
        queue!(stdout, MoveTo(0, 1), Print(&sep), ResetColor)?;

        // ── Event list ──
        let lh = self.list_h();
        let (start, end) = self.visible_range();
        if self.events.is_empty() {
            let msg = if self.paused {
                " paused — press SPACE to resume "
            } else {
                " no changes yet — create, modify or delete a file to see it flow "
            };
            queue!(
                stdout,
                MoveTo(0, 2),
                Print(truncate_cols(msg, cols)),
                ResetColor
            )?;
            for row in 3..lh + 2 {
                if row < self.term_h {
                    queue!(
                        stdout,
                        MoveTo(0, row as u16),
                        Clear(ClearType::UntilNewLine)
                    )?;
                }
            }
        } else {
            for (i, idx) in (start..end).enumerate() {
                let row = 2 + i;
                if row >= self.term_h {
                    break;
                }
                let ev = &self.events[idx];
                let prefix = format!("[{}] {}  {}  ", kind_label(&ev.kind), ev.time, ev.name);
                let avail = cols.saturating_sub(prefix.len() + ev.file_type.len() + 2);
                let _ = avail;
                let line = format!("{}{}", prefix, ev.file_type);
                let shown = truncate_cols(&line, cols);
                if idx == self.selected {
                    queue!(
                        stdout,
                        MoveTo(0, row as u16),
                        SetForegroundColor(theme.editor.selection_bg.to_crossterm()),
                        SetBackgroundColor(theme.editor.selection_bg.to_crossterm()),
                        Print(shown),
                        ResetColor,
                    )?;
                } else {
                    queue!(stdout, MoveTo(0, row as u16))?;
                    queue!(
                        stdout,
                        SetForegroundColor(kind_color(&ev.kind)),
                        Print(format!("[{}]", kind_label(&ev.kind))),
                        ResetColor,
                        Print(format!(" {}  {}  ", ev.time, ev.name)),
                    )?;
                    // file_type dimmed is skipped for width simplicity; plain print:
                    queue!(
                        stdout,
                        Print(truncate_cols(&ev.file_type, cols)),
                        ResetColor
                    )?;
                    queue!(stdout, Clear(ClearType::UntilNewLine))?;
                }
            }
            // Clear leftover rows when the list shrank (filter change / clear).
            for row in 2 + (end - start)..2 + lh {
                if row < self.term_h {
                    queue!(
                        stdout,
                        MoveTo(0, row as u16),
                        Clear(ClearType::UntilNewLine)
                    )?;
                }
            }
        }

        // ── Footer ──
        let footer_row = lh + 2;
        if footer_row < self.term_h {
            let footer = " j/k navigate · End=follow · f=filter · SPACE=pause · c=clear · q=quit ";
            queue!(
                stdout,
                MoveTo(0, footer_row as u16),
                Print(truncate_cols(footer, cols)),
                ResetColor
            )?;
        }

        stdout.flush()?;
        Ok(())
    }
}

fn truncate_cols(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max.min(s.len());
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn terminal_size() -> (usize, usize) {
    let (w, h) = crossterm::terminal::size().unwrap_or((80, 24));
    (w as usize, h as usize)
}

/// Watch mode stays on the main screen (no alternate screen) so the terminal
/// keeps its scrollbar and native mouse-wheel scrolling after quitting.
struct WatchGuard;

impl Drop for WatchGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let mut out = std::io::stdout();
        let _ = execute!(out, Show, ResetColor);
        let _ = out.write_all(b"\r\n");
        let _ = out.flush();
    }
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(
            std::io::stdout(),
            DisableMouseCapture,
            Show,
            LeaveAlternateScreen
        );
    }
}

fn resolve_root_path(arg: &str, nav: &Navigator) -> Option<PathBuf> {
    let a = arg.trim();
    if a.is_empty() {
        return Some(nav.current_path().to_path_buf());
    }
    let a = a
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(a);
    let p = PathBuf::from(a);
    let full = if p.is_absolute() {
        p
    } else {
        nav.current_path().join(p)
    };
    if full.is_dir() {
        Some(full)
    } else {
        None
    }
}

#[derive(Default)]
struct WiOptions {
    path: String,
    cmd: Option<String>,
    delay: i64,
    log: bool,
}

fn parse_wi_options(args: &str) -> std::result::Result<WiOptions, String> {
    let tokens = crate::shell::commands::support::args::tokenize_quoted(args);
    let mut opts = WiOptions {
        path: String::new(),
        cmd: None,
        delay: -1,
        log: false,
    };
    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "-c" | "--cmd" => {
                i += 1;
                if i >= tokens.len() {
                    return Err(t!("misc.wi.missing_cmd"));
                }
                // Consume the command words until the next wi flag, so
                // `wi -c df -h -d 2` means command `df -h` every 2 seconds.
                let mut words: Vec<String> = Vec::new();
                while i < tokens.len() {
                    let tok = tokens[i].as_str();
                    if matches!(
                        tok,
                        "-d" | "--delay" | "-l" | "--log" | "-c" | "--cmd"
                    ) {
                        break;
                    }
                    words.push(tokens[i].clone());
                    i += 1;
                }
                i -= 1;
                if words.is_empty() {
                    return Err(t!("misc.wi.missing_cmd"));
                }
                opts.cmd = Some(words.join(" "));
            }
            "-d" | "--delay" => {
                i += 1;
                let Some(v) = tokens.get(i) else {
                    return Err(t!("misc.wi.invalid_delay", ""));
                };
                match v.parse::<i64>() {
                    Ok(n) if n >= -1 => opts.delay = n,
                    _ => return Err(t!("misc.wi.invalid_delay", v)),
                }
            }
            "-l" | "--log" => opts.log = true,
            tok if tok.starts_with('-') => {
                return Err(t!("misc.wi.usage"));
            }
            tok => {
                if opts.path.is_empty() {
                    opts.path = tok.to_string();
                } else {
                    return Err(t!("misc.wi.usage"));
                }
            }
        }
        i += 1;
    }
    Ok(opts)
}

/// Interactive/TUI commands `wi -c` must not launch (they would take over
/// the terminal or recursively watch it).
fn is_tui_command(word: &str) -> bool {
    let w = word
        .trim_matches(|c| c == '"' || c == '\'')
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(word)
        .to_ascii_lowercase();
    let w = w.trim_end_matches(".exe");
    matches!(
        w,
        "wi" | "ne" | "ntceditor" | "nfe" | "nf" | "nsheet" | "deadlock" | "secops" | "tutorial"
    )
}

/// True when the command (or any `&&` / `||` / `;` / `|` segment of it)
/// invokes `wi` itself or another TUI command.
fn cmd_is_forbidden(cmd: &str) -> bool {
    for segment in cmd.split(['\n', ';', '|']) {
        let segment = segment.split("&&").next().unwrap_or(segment);
        let mut words = segment.split_whitespace().peekable();
        // Skip leading `VAR=value` environment assignments.
        while let Some(w) = words.peek() {
            if w.contains('=') && !w.starts_with('-') {
                words.next();
            } else {
                break;
            }
        }
        let Some(first) = words.next() else {
            continue;
        };
        let first_clean = first.trim_matches(|c| c == '"' || c == '\'');
        if first_clean.eq_ignore_ascii_case("ntc") || first_clean.eq_ignore_ascii_case("ntc.exe") {
            if let Some(next) = words.next() {
                if is_tui_command(next) {
                    return true;
                }
            } else {
                return true;
            }
        } else if is_tui_command(first) {
            return true;
        }
    }
    false
}

/// Run `cmd` in `root`, optionally appending its output to `wi.log`.
/// Returns `(status_label, combined_output)`.
fn run_wi_command(cmd: &str, root: &Path, log: bool) -> (String, String) {
    let (shell, flag) = if cfg!(windows) {
        ("cmd", "/C")
    } else {
        ("sh", "-c")
    };
    let output = std::process::Command::new(shell)
        .arg(flag)
        .arg(cmd)
        .current_dir(root)
        .output();
    match output {
        Ok(o) => {
            let code = o
                .status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "?".to_string());
            let mut text = String::from_utf8_lossy(&o.stdout).to_string();
            text.push_str(&String::from_utf8_lossy(&o.stderr));
            if log {
                let stamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
                let entry = format!("[{}] $ {}\n{}(exit {})\n\n", stamp, cmd, text, code);
                let path = root.join("wi.log");
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                {
                    let _ = f.write_all(entry.as_bytes());
                }
            }
            (format!("exit {}", code), text)
        }
        Err(e) => (format!("error: {}", e), format!("error: {}", e)),
    }
}

/// `wi -c <cmd> [-d <seconds>] [-l]`: watch-style periodic command runner.
/// Like Linux `watch`, it runs `<cmd>` every N seconds (default 2) and shows
/// the latest output full-screen until `q`/Esc.
fn run_watch_mode(cmd: &str, root: &Path, interval_secs: u64, log: bool) -> Result<()> {
    let interval = Duration::from_secs(interval_secs.max(1));
    let mut stdout = stdout();
    let _guard = WatchGuard;
    // Main screen only: no alternate screen, no mouse capture.
    execute!(stdout, Hide, ResetColor)?;
    terminal::enable_raw_mode()?;

    let (mut term_w, mut term_h) = terminal_size();
    let mut lines: Vec<String> = Vec::new();
    let mut runs: usize = 0;
    let mut status = String::new();
    let mut paused = false;
    let mut scroll: usize = 0; // lines scrolled up from the bottom (0 = follow)
    let mut next_run = Instant::now();

    loop {
        if !paused && Instant::now() >= next_run {
            let (st, out) = run_wi_command(cmd, root, log);
            status = st;
            runs += 1;
            lines = out
                .replace("\r\n", "\n")
                .split('\n')
                .map(|l| l.trim_end_matches('\r').to_string())
                .collect();
            while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
                lines.pop();
            }
            if lines.is_empty() {
                lines.push(String::new());
            }
            scroll = 0;
            next_run = Instant::now() + interval;
        }

        // ── Render ──
        let cols = term_w.max(20);
        let rows = term_h.max(6);
        let theme = crate::utils::theme::ThemeManager::current();
        queue!(stdout, terminal::Clear(ClearType::All))?;
        let state = if paused { "PAUSED" } else { "WATCH" };
        let header = format!(
            " wi -c {}  |  {}  |  every {}s  |  runs:{}  |  {} ",
            truncate_cols(cmd, cols.saturating_sub(60).max(10)),
            state,
            interval_secs.max(1),
            runs,
            status
        );
        queue!(
            stdout,
            MoveTo(0, 0),
            SetForegroundColor(theme.shell.info.to_crossterm()),
            SetBackgroundColor(theme.editor.status_bg.to_crossterm()),
            Print(truncate_cols(&header, cols)),
            ResetColor,
        )?;
        let sep = "\u{2500}".repeat(cols);
        queue!(stdout, MoveTo(0, 1), Print(&sep), ResetColor)?;

        let body_h = rows.saturating_sub(3);
        let max_scroll = lines.len().saturating_sub(body_h);
        let view_scroll = scroll.min(max_scroll);
        let start = lines.len().saturating_sub(body_h + view_scroll);
        for i in 0..body_h {
            let idx = start + i;
            if idx < lines.len() {
                let line = truncate_cols(&lines[idx], cols);
                queue!(stdout, MoveTo(0, (2 + i) as u16), Print(line), ResetColor)?;
            }
        }
        let footer = if max_scroll > 0 {
            format!(
                " q quit · r refresh · SPACE pause · ↑/↓ scroll {}/{} ",
                view_scroll, max_scroll
            )
        } else {
            " q quit · r refresh · SPACE pause ".to_string()
        };
        queue!(
            stdout,
            MoveTo(0, (rows - 1) as u16),
            Print(truncate_cols(&footer, cols)),
            ResetColor
        )?;
        stdout.flush()?;

        // ── Input / wait ──
        let wait = next_run
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(120));
        if event::poll(wait)? {
            match event::read()? {
                Event::Key(ke) => {
                    if ke.kind != KeyEventKind::Press {
                        continue;
                    }
                    match ke.code {
                        KeyCode::Esc | KeyCode::Char('q') => break,
                        KeyCode::Char(' ') => {
                            paused = !paused;
                            if !paused {
                                next_run = Instant::now();
                            }
                        }
                        KeyCode::Char('r') => {
                            paused = false;
                            next_run = Instant::now();
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            scroll = (scroll + 1).min(max_scroll);
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            scroll = scroll.saturating_sub(1);
                        }
                        KeyCode::PageUp => {
                            scroll = (scroll + body_h.max(1)).min(max_scroll);
                        }
                        KeyCode::PageDown => {
                            scroll = scroll.saturating_sub(body_h.max(1));
                        }
                        KeyCode::Home => scroll = max_scroll,
                        KeyCode::End | KeyCode::Char('G') => scroll = 0,
                        _ => {}
                    }
                }
                Event::Resize(nw, nh) => {
                    term_w = nw as usize;
                    term_h = nh as usize;
                }
                _ => {}
            }
        }
    }
    Ok(())
}

pub fn cmd_wi(args: &str, nav: &mut Navigator) -> Result<bool> {
    let opts = match parse_wi_options(args) {
        Ok(o) => o,
        Err(e) => {
            print_error(&e);
            return Ok(false);
        }
    };
    if let Some(ref cmd) = opts.cmd {
        if cmd.trim().is_empty() {
            print_error(&t!("misc.wi.missing_cmd"));
            return Ok(false);
        }
        if cmd_is_forbidden(cmd) {
            print_error(&t!("misc.wi.cmd_forbidden", cmd));
            return Ok(false);
        }
    }
    let root = match resolve_root_path(&opts.path, nav) {
        Some(p) => p,
        None => {
            print_error(&t!("misc.wi.not_dir", opts.path.trim()));
            return Ok(false);
        }
    };

    if let Some(ref cmd) = opts.cmd {
        let interval = if opts.delay > 0 { opts.delay as u64 } else { 2 };
        run_watch_mode(cmd, &root, interval, opts.log)?;
        return Ok(false);
    }

    let handle: WatcherHandle = match start_watcher(&root) {
        Ok(h) => h,
        Err(e) => {
            print_error(&t!("misc.wi.start_error", e));
            return Ok(false);
        }
    };

    let mut stdout = stdout();
    let _guard = TerminalGuard;
    execute!(stdout, EnterAlternateScreen, Hide, EnableMouseCapture)?;
    terminal::enable_raw_mode()?;

    let (w, h) = terminal_size();
    let mut wi = Wi {
        events: Vec::new(),
        selected: 0,
        follow: true,
        paused: false,
        skipped: 0,
        filter: Filter::All,
        created: 0,
        modified: 0,
        deleted: 0,
        term_h: h,
        term_w: w,
        root_display: root.to_string_lossy().replace('\\', "/"),
        cmd: opts.cmd.clone(),
        delay: opts.delay,
        log: opts.log,
        runs: 0,
        last_status: String::new(),
    };
    wi.render(&mut stdout)?;
    let mut pending_run: Option<Instant> = None;

    loop {
        // Debounced `-c` command: run once the quiet delay has elapsed.
        if let Some(deadline) = pending_run {
            if Instant::now() >= deadline {
                pending_run = None;
                if let Some(ref cmd) = wi.cmd.clone() {
                    wi.last_status = "…".to_string();
                    wi.render(&mut stdout)?;
                    let (status, _out) = run_wi_command(cmd, &root, wi.log);
                    wi.runs += 1;
                    wi.last_status = status;
                    wi.render(&mut stdout)?;
                }
            }
        }
        // Watcher batches on a ~400ms debounce; 150ms tick keeps UI snappy.
        if event::poll(std::time::Duration::from_millis(150))? {
            let ev = event::read()?;
            match ev {
                Event::Key(ke) => {
                    if ke.kind != KeyEventKind::Press {
                        continue;
                    }
                    match ke.code {
                        KeyCode::Esc | KeyCode::Char('q') => break,
                        KeyCode::Char('f') => {
                            wi.filter = wi.filter.next();
                            // Re-anchor selection into the (possibly shorter) view.
                            if !wi.events.is_empty() {
                                wi.selected = wi.selected.min(wi.events.len() - 1);
                            }
                            wi.render(&mut stdout)?;
                        }
                        KeyCode::Char(' ') => {
                            wi.paused = !wi.paused;
                            if !wi.paused {
                                wi.skipped = 0;
                            }
                            wi.render(&mut stdout)?;
                        }
                        KeyCode::Char('c') => {
                            wi.events.clear();
                            wi.selected = 0;
                            wi.follow = true;
                            wi.render(&mut stdout)?;
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            if wi.selected > 0 {
                                wi.selected -= 1;
                            }
                            wi.follow = wi.selected + 1 >= wi.events.len();
                            wi.render(&mut stdout)?;
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            if wi.selected + 1 < wi.events.len() {
                                wi.selected += 1;
                            }
                            wi.follow = wi.selected + 1 >= wi.events.len();
                            wi.render(&mut stdout)?;
                        }
                        KeyCode::PageUp => {
                            let step = wi.list_h().max(1);
                            wi.selected = wi.selected.saturating_sub(step);
                            wi.follow = false;
                            wi.render(&mut stdout)?;
                        }
                        KeyCode::PageDown => {
                            let step = wi.list_h().max(1);
                            wi.selected =
                                (wi.selected + step).min(wi.events.len().saturating_sub(1));
                            wi.follow = wi.selected + 1 >= wi.events.len();
                            wi.render(&mut stdout)?;
                        }
                        KeyCode::Home => {
                            wi.selected = 0;
                            wi.follow = false;
                            wi.render(&mut stdout)?;
                        }
                        KeyCode::End | KeyCode::Char('G') => {
                            wi.follow = true;
                            wi.selected = wi.events.len().saturating_sub(1);
                            wi.render(&mut stdout)?;
                        }
                        _ => {}
                    }
                }
                Event::Resize(nw, nh) => {
                    wi.term_w = nw as usize;
                    wi.term_h = nh as usize;
                    wi.render(&mut stdout)?;
                }
                Event::Mouse(m) => match m.kind {
                    crossterm::event::MouseEventKind::ScrollUp => {
                        if wi.selected > 0 {
                            wi.selected -= 1;
                        }
                        wi.follow = false;
                        wi.render(&mut stdout)?;
                    }
                    crossterm::event::MouseEventKind::ScrollDown => {
                        if wi.selected + 1 < wi.events.len() {
                            wi.selected += 1;
                        }
                        wi.follow = wi.selected + 1 >= wi.events.len();
                        wi.render(&mut stdout)?;
                    }
                    _ => {}
                },
                _ => {}
            }
        }

        // Drain watcher batches (observe-only: trigger_alias deliberately ignored).
        if let Some(summary) = handle.poll() {
            if !summary.events.is_empty() {
                for ev in summary.events {
                    wi.push(LiveEvent {
                        kind: ev.kind,
                        name: ev.name,
                        file_type: ev.file_type,
                        time: now_hms(),
                    });
                }
                if let Some(ref cmd) = wi.cmd.clone() {
                    if wi.delay > 0 {
                        pending_run = Some(Instant::now() + Duration::from_secs(wi.delay as u64));
                    } else {
                        let (status, _out) = run_wi_command(cmd, &root, wi.log);
                        wi.runs += 1;
                        wi.last_status = status;
                    }
                }
                wi.render(&mut stdout)?;
            }
        }
    }

    Ok(false)
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "wi",
    aliases: &[],
    help_topic: Some("wi"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_wi),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_cycles_all_kinds_and_back() {
        let mut f = Filter::All;
        f = f.next();
        assert_eq!(f, Filter::Created);
        f = f.next();
        assert_eq!(f, Filter::Modified);
        f = f.next();
        assert_eq!(f, Filter::Deleted);
        f = f.next();
        assert_eq!(f, Filter::All);
    }

    #[test]
    fn parses_watch_command_until_next_flag() {
        let opts = parse_wi_options("-c df -h -d 2").unwrap();
        assert_eq!(opts.cmd.as_deref(), Some("df -h"));
        assert_eq!(opts.delay, 2);
        let opts = parse_wi_options("-c \"cargo test\" -d 3 -l").unwrap();
        assert_eq!(opts.cmd.as_deref(), Some("cargo test"));
        assert_eq!(opts.delay, 3);
        assert!(opts.log);
        let opts = parse_wi_options("").unwrap();
        assert!(opts.cmd.is_none());
    }

    #[test]
    fn filter_matches_expected_kinds() {
        assert!(Filter::All.matches(&ChangeKind::Created));
        assert!(Filter::All.matches(&ChangeKind::Other));
        assert!(Filter::Created.matches(&ChangeKind::Created));
        assert!(!Filter::Created.matches(&ChangeKind::Deleted));
        assert!(Filter::Modified.matches(&ChangeKind::Modified));
        assert!(!Filter::Modified.matches(&ChangeKind::Created));
        assert!(Filter::Deleted.matches(&ChangeKind::Deleted));
        assert!(!Filter::Deleted.matches(&ChangeKind::Modified));
    }
}
