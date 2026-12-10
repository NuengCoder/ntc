//! `serve tutorial` — browser view of the guided tutorial's lesson catalogue,
//! plus the opt-in `--full` lab that runs a real shell.
//!
//! Without `--full` the page is a read-only window onto the same lesson table
//! the terminal `tutorial` command drives: every lesson, each step's goal, the
//! exact line to type, its hint and one extra command to try. Nothing runs.
//!
//! With `--full` the page becomes the lab, and the lab is a **real shell**:
//! the server starts one `ntc` child per session, feeds it the typed lines and
//! reads its output back. The child keeps its own working folder, aliases,
//! variables and history for as long as the session lives, so a `cd` on step
//! one is still in effect on step three — exactly like typing in the terminal.
//! The lesson is opened by running `tutorial <lesson>` in that child, which
//! means the tutorial engine itself decides when a step is met and prints the
//! next one; the page only mirrors what the shell reports.
//!
//! The two halves talk through [`crate::shell::embed`]: the child prints one
//! status line after every command (working folder, success, lesson step), so
//! the server can split one reply from the next and follow the step without
//! re-implementing a single check.
//!
//! Running a real shell is why `--full` refuses a non-loopback bind. The
//! tutorial engine's allowlist still applies to everything typed, and commands
//! that need a TTY (editors, monitors, pickers, servers) are refused with a
//! message instead of hanging the session.

use super::share::public_base_url;
use super::web;
use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info};
use crate::shell::commands::builtin::tutorial::tutorial::lessons::{
    ensure_workspace, lesson_by_token, reset_lesson, tutorial_root, LESSONS,
};
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::net::http::respond;
use crate::shell::commands::support::net::tokenize;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use crate::utils::theme::{ThemeColor, ThemeManager};
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

const PAGE: &str = include_str!("assets/tutorial_web.html");

/// Longest line the lab accepts.
const MAX_LINE: usize = 4096;
/// Hard stop for one command: `serve`-style long runners must not pin a
/// connection (and the ones that would are refused anyway).
const COMMAND_TIMEOUT: Duration = Duration::from_secs(20);
/// Commands that need a real terminal: full-screen UIs, pickers and servers.
/// They would block a child with no TTY, so the lab refuses them up front
/// instead of letting the timeout collect them.
const TERMINAL_ONLY: &[&str] = &[
    "serve", "ne", "nfe", "sys", "wi", "ndb", "nsheet", "fgo", "fsc",
];
/// Lines that would end the lab shell itself. The tutorial engine allows them
/// (they are how you leave the lesson in a terminal), but the page needs the
/// session to stay open, so they are refused here.
const LAB_FORBIDDEN: &[&str] = &["exit", "quit"];

/// `--full` is process-wide: the page and the API must agree on it.
static FULL_MODE: AtomicBool = AtomicBool::new(false);

struct LabState {
    lesson: usize,
    step: usize,
    steps: usize,
    cwd: PathBuf,
    shell: LabShell,
}

fn session() -> &'static Mutex<Option<LabState>> {
    static SESSION: OnceLock<Mutex<Option<LabState>>> = OnceLock::new();
    SESSION.get_or_init(|| Mutex::new(None))
}

fn lock() -> MutexGuard<'static, Option<LabState>> {
    session().lock().unwrap_or_else(|e| e.into_inner())
}

fn full_enabled() -> bool {
    FULL_MODE.load(Ordering::Relaxed)
}

// ── the lab shell ─────────────────────────────────────────────────────────

/// One `ntc` child, driven one line at a time.
///
/// The child reads the lines from its stdin as a script (that is what a piped
/// shell does) and keeps every bit of state a real session keeps. Its output
/// arrives on a channel; the status line `shell::embed` prints after each
/// command is what marks the end of a reply.
struct LabShell {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    token: String,
}

/// What the shell reported after one command.
struct Reply {
    output: String,
    cwd: String,
    ok: bool,
    lesson: Option<String>,
    step: usize,
    steps: usize,
}

impl LabShell {
    /// Start a shell in `dir` and hand it the marker token it must echo.
    fn spawn(dir: &Path) -> std::result::Result<LabShell, String> {
        let exe = std::env::current_exe().map_err(|e| format!("{}", e))?;
        let token = marker_token();
        let mut child = Command::new(exe)
            .current_dir(dir)
            // The child is piped, so it would normally be plain: give it a
            // colour-capable TERM and drop every inherited opt-out. Its own
            // `cfg color off` preference still wins inside the child.
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env("TERM", "xterm-256color")
            .env(crate::shell::embed::MARKER_ENV, &token)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{}", e))?;

        let (tx, rx) = mpsc::channel::<String>();
        // Both streams feed one channel: the page shows one terminal, so the
        // reply is the text a terminal would have shown. The shell's own
        // errors already go to stdout in embed mode, which keeps them on the
        // right side of the status line.
        for stream in [
            child.stdout.take().map(Stream::Out),
            child.stderr.take().map(Stream::Err),
        ]
        .into_iter()
        .flatten()
        {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let reader = BufReader::new(stream.into_reader());
                for line in reader.lines() {
                    match line {
                        Ok(line) => {
                            if tx.send(line).is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
            });
        }
        drop(tx);

        let stdin = child.stdin.take();
        Ok(LabShell {
            child,
            stdin,
            lines: rx,
            token,
        })
    }

    /// Type one line into the shell and wait for its status line.
    fn run(&mut self, line: &str) -> std::result::Result<Reply, String> {
        let Some(stdin) = self.stdin.as_mut() else {
            return Err(t!("cmd.serve.tutorial_shell_gone"));
        };
        writeln!(stdin, "{}", line)
            .and_then(|_| stdin.flush())
            .map_err(|e| t!("cmd.serve.tutorial_shell_gone_err", e))?;
        self.read_reply()
    }

    /// Collect output until the marker line, which carries the shell's state.
    fn read_reply(&mut self) -> std::result::Result<Reply, String> {
        let deadline = Instant::now() + COMMAND_TIMEOUT;
        let mut text = String::new();
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                self.kill();
                return Err(t!("cmd.serve.tutorial_timeout", COMMAND_TIMEOUT.as_secs()));
            }
            match self.lines.recv_timeout(remaining) {
                Ok(line) => {
                    if let Some((head, status)) = split_marker(&line, &self.token) {
                        push_line(&mut text, &head);
                        let status =
                            status.ok_or_else(|| t!("cmd.serve.tutorial_shell_confused"))?;
                        return Reply::from(status, text);
                    }
                    push_line(&mut text, &line);
                }
                Err(RecvTimeoutError::Timeout) => {
                    self.kill();
                    return Err(t!("cmd.serve.tutorial_timeout", COMMAND_TIMEOUT.as_secs()));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.kill();
                    return Err(t!("cmd.serve.tutorial_shell_gone"));
                }
            }
        }
    }

    /// Stop the child. Called on every session change and when a reply times
    /// out, so a stuck command never holds a zombie.
    fn kill(&mut self) {
        self.stdin = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for LabShell {
    fn drop(&mut self) {
        self.kill();
    }
}

enum Stream {
    Out(std::process::ChildStdout),
    Err(std::process::ChildStderr),
}

impl Stream {
    fn into_reader(self) -> Box<dyn std::io::Read + Send> {
        match self {
            Stream::Out(out) => Box::new(out),
            Stream::Err(err) => Box::new(err),
        }
    }
}

/// A per-session token: it never occurs in ordinary command output, so the
/// status line cannot be confused with the command's own text.
fn marker_token() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("ntclab{}{}", std::process::id(), nanos)
}

/// Split a status line into the text before the token and the parsed status.
///
/// A command that printed without a trailing newline leaves its last fragment
/// on the marker line, so the head is kept as output instead of being dropped.
fn split_marker(line: &str, token: &str) -> Option<(String, Option<Value>)> {
    let index = line.find(token)?;
    let head = line[..index].to_string();
    let status = serde_json::from_str::<Value>(line[index + token.len()..].trim()).ok();
    Some((head, status))
}

fn push_line(text: &mut String, line: &str) {
    if line.is_empty() {
        return;
    }
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(line);
}

impl Reply {
    fn from(status: Value, text: String) -> std::result::Result<Reply, String> {
        let cwd = status
            .get("cwd")
            .and_then(|v| v.as_str())
            .ok_or_else(|| t!("cmd.serve.tutorial_shell_confused"))?;
        let tutorial = status.get("tutorial").filter(|v| !v.is_null());
        let lesson = tutorial
            .and_then(|v| v.get("lesson"))
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let number = |key: &str| {
            tutorial
                .and_then(|v| v.get(key))
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as usize
        };
        Ok(Reply {
            output: clean_output(&text),
            cwd: cwd.to_string(),
            ok: status.get("ok").and_then(|v| v.as_bool()).unwrap_or(false),
            lesson,
            step: number("step"),
            steps: number("steps"),
        })
    }
}

/// Trim the trailing blank lines a reply collects. ANSI escapes are kept: the
/// page renders them with the active ntc theme, so the lab reads like the
/// terminal instead of a plain-text transcript.
fn clean_output(input: &str) -> String {
    input.trim_end().to_string()
}

pub(crate) fn cmd_serve_tutorial(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_tutorial_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Tutorial);
    let mut bind = Config::global_get_serve_bind(ServeService::Tutorial);
    let mut full = false;
    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "-p" | "--port" => {
                i += 1;
                port = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_port")))?
                    .parse()
                    .map_err(|_| anyhow::anyhow!("{}", t!("cmd.serve.invalid_port")))?;
            }
            "-b" | "--bind" => {
                i += 1;
                bind = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_bind")))?
                    .clone();
            }
            "--full" => full = true,
            other => anyhow::bail!("{}", t!("cmd.serve.unknown_option", other)),
        }
        i += 1;
    }

    // The lab runs a shell on this machine, so it never leaves loopback.
    if full && !web::is_loopback(&bind) {
        anyhow::bail!("{}", t!("cmd.serve.tutorial_full_loopback"));
    }
    FULL_MODE.store(full, Ordering::Relaxed);

    // The workspace is what makes the page actionable: if it cannot be
    // prepared the lessons still render, but say so instead of pretending.
    let root = match ensure_workspace() {
        Ok(path) => path,
        Err(error) => {
            print_error(&t!("cmd.serve.tutorial_workspace_error", error));
            tutorial_root()
        }
    };
    // One canonical root: the shell reports absolute folders, and comparing or
    // stripping needs the same shape the OS hands back (on Windows that adds
    // the `\?\` prefix).
    let root = root.canonicalize().unwrap_or(root);

    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&t!(
        "cmd.serve.tutorial_serving",
        public_base_url(&bind, port)
    ));
    if full {
        print_info(&t!("cmd.serve.tutorial_full_on"));
    }

    let root = Arc::new(root);
    let shutdown = Arc::new(AtomicBool::new(false));
    crate::shell::commands::init_ctrlc_handler();
    crate::shell::commands::register_shutdown_flag(shutdown.clone());
    listener.set_nonblocking(true)?;
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let root = root.clone();
                std::thread::spawn(move || handle(stream, &root));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => print_error(&format!("Accept: {}", e)),
        }
    }
    print_info(&t!("cmd.serve.stopped"));
    // The lab shell is a child of this process: drop the session so it stops
    // with the service instead of lingering on a closed pipe.
    *lock() = None;
    crate::shell::commands::unregister_shutdown_flag(&shutdown);
    crate::shell::commands::init_ctrlc_handler();
    Ok(false)
}

fn handle(mut stream: TcpStream, root: &Path) {
    let request = match web::read_request(&mut stream) {
        Ok(request) => request,
        Err(status) => {
            web::error_response(&mut stream, status, "invalid request");
            return;
        }
    };
    route(&mut stream, &request, root);
}

fn route(stream: &mut TcpStream, request: &web::Request, root: &Path) {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            respond(stream, 200, "text/html; charset=utf-8", PAGE.as_bytes());
        }
        ("GET", "/api/tutorial/info") => web::json_response(stream, 200, &info(root)),
        ("POST", "/api/tutorial/open") => reply(stream, open_request(&request.body, root)),
        ("POST", "/api/tutorial/run") => reply(stream, run_request(&request.body, root)),
        ("POST", "/api/tutorial/skip") => reply(stream, skip_request(&request.body, root)),
        _ => web::error_response(stream, 404, "not found"),
    }
}

type ApiResult = Result<Value, (u16, String)>;

fn reply(stream: &mut TcpStream, result: ApiResult) {
    match result {
        Ok(value) => web::json_response(stream, 200, &value),
        Err((status, message)) => web::error_response(stream, status, &message),
    }
}

/// The active ntc theme as CSS-ready colours for the lab terminal.
///
/// `ansi` is the 16-colour palette the browser uses for the named SGR codes
/// (`30..37`, `90..97`), so a themed shell reads the same in the page as in the
/// terminal; truecolor and 256-colour escapes carry their own values.
///
/// A role set to [`ThemeColor::Reset`] means "use the terminal's own colour",
/// which the page already shows through its CSS defaults, so it is sent as
/// `null` instead of being flattened to white.
fn theme_json() -> Value {
    fn css(color: &ThemeColor) -> Value {
        match color {
            ThemeColor::Reset => Value::Null,
            _ => json!(color.to_hex()),
        }
    }

    let theme = ThemeManager::current();
    let ansi: Vec<String> = [
        ThemeColor::Black,
        ThemeColor::Red,
        ThemeColor::Green,
        ThemeColor::Yellow,
        ThemeColor::Blue,
        ThemeColor::Magenta,
        ThemeColor::Cyan,
        ThemeColor::White,
        ThemeColor::BrightBlack,
        ThemeColor::BrightRed,
        ThemeColor::BrightGreen,
        ThemeColor::BrightYellow,
        ThemeColor::BrightBlue,
        ThemeColor::BrightMagenta,
        ThemeColor::BrightCyan,
        ThemeColor::BrightWhite,
    ]
    .iter()
    .map(ThemeColor::to_hex)
    .collect();
    json!({
        "name": theme.name,
        "terminal": {
            "bg": css(&theme.editor.editor_bg),
            "fg": css(&theme.syntax.normal),
        },
        "ansi": ansi,
        "shell": {
            "prompt": css(&theme.shell.prompt_path),
            "arrow": css(&theme.shell.prompt_arrow),
            "success": css(&theme.shell.success),
            "error": css(&theme.shell.error),
            "warning": css(&theme.shell.warning),
            "info": css(&theme.shell.info),
            "muted": css(&theme.shell.muted),
        },
    })
}

/// The whole catalogue in one payload: it is static text, small enough that
/// per-lesson endpoints would only add round trips.
fn info(root: &Path) -> Value {
    let count = LESSONS.len();
    let lessons: Vec<Value> = LESSONS
        .iter()
        .map(|lesson| {
            let steps: Vec<Value> = lesson
                .steps
                .iter()
                .map(|step| {
                    json!({
                        "goal": step.goal,
                        "command": step.command,
                        "hint": step.hint,
                        "also_try": step.also_try,
                    })
                })
                .collect();
            json!({
                "key": lesson.key,
                "title": lesson.title,
                "summary": lesson.summary,
                "steps": steps,
            })
        })
        .collect();
    json!({
        "ok": true,
        "workspace": root.display().to_string(),
        "full": full_enabled(),
        "count": count,
        "theme": theme_json(),
        "lessons": lessons,
    })
}

// ── full lab ──────────────────────────────────────────────────────────────

fn require_full() -> Result<(), (u16, String)> {
    if full_enabled() {
        Ok(())
    } else {
        Err((403, t!("cmd.serve.tutorial_full_off")))
    }
}

fn field(body: &[u8], key: &str) -> Option<String> {
    web::body_json(body)?.get(key)?.as_str().map(str::to_string)
}

fn open_request(body: &[u8], root: &Path) -> ApiResult {
    require_full()?;
    let token = field(body, "lesson").unwrap_or_default();
    let index = lesson_by_token(&token)
        .ok_or((400, t!("cmd.serve.tutorial_unknown_lesson", token.clone())))?;
    // Fixtures first: the shell starts inside the lesson folder, so it has to
    // exist before the child is spawned.
    reset_lesson(root, index).map_err(|e| {
        (
            500,
            t!("cmd.serve.tutorial_reset_failed", format!("{:#}", e)),
        )
    })?;

    let lesson = &LESSONS[index];
    let dir = root.join(lesson.key);
    let mut shell = LabShell::spawn(&dir)
        .map_err(|message| (500, t!("cmd.serve.tutorial_shell_failed", message)))?;
    // Entering tutorial mode prints the lesson menu; the page already has the
    // catalogue in its sidebar, so that first render is dropped and only the
    // lesson itself is shown.
    let entered = shell.run("tutorial");
    let entered = match entered {
        Ok(reply) => reply,
        Err(message) => {
            shell.kill();
            return Err((500, message));
        }
    };
    if entered.lesson.is_some() {
        // A fresh child has no lesson; anything else means the shell is not
        // the one this request started.
        shell.kill();
        return Err((500, t!("cmd.serve.tutorial_shell_confused")));
    }
    // Opening the lesson through the tutorial engine is what makes the child a
    // tutorial session: from here on it renders the steps, checks each one and
    // advances by itself.
    let opened = shell.run(&format!("tutorial {}", lesson.key));
    let opened = match opened {
        Ok(reply) => reply,
        Err(message) => {
            shell.kill();
            return Err((500, message));
        }
    };
    if opened.lesson.as_deref() != Some(lesson.key) {
        shell.kill();
        return Err((500, t!("cmd.serve.tutorial_shell_confused")));
    }

    let state = LabState {
        lesson: index,
        step: opened.step,
        steps: opened.steps.max(lesson.steps.len()),
        cwd: PathBuf::from(&opened.cwd),
        shell,
    };
    let value = state_value(root, &state, &opened.output, !opened.ok);
    *lock() = Some(state);
    Ok(value)
}

fn run_request(body: &[u8], root: &Path) -> ApiResult {
    require_full()?;
    let line = field(body, "line").unwrap_or_default().trim().to_string();
    if line.is_empty() {
        return Err((400, t!("cmd.serve.tutorial_line_required")));
    }
    if line.chars().count() > MAX_LINE {
        return Err((400, t!("cmd.serve.tutorial_line_too_long", MAX_LINE)));
    }
    guard_line(&line)?;

    let mut guard = lock();
    let Some(state) = guard.as_mut() else {
        return Err((400, t!("cmd.serve.tutorial_no_lesson")));
    };
    let lesson = &LESSONS[state.lesson];
    if state.step >= state.steps {
        return Err((400, t!("cmd.serve.tutorial_lesson_done")));
    }

    let reply = state.shell.run(&line).map_err(|message| (500, message))?;
    // A shell that lost its lesson (a `tutorial` call that never started one)
    // cannot check steps any more; say so instead of silently stalling.
    if reply.lesson.as_deref() != Some(lesson.key) {
        state.shell.kill();
        return Err((500, t!("cmd.serve.tutorial_shell_confused")));
    }
    state.step = reply.step;
    state.steps = reply.steps.max(lesson.steps.len());
    state.cwd = PathBuf::from(&reply.cwd);
    Ok(state_value(root, state, &reply.output, !reply.ok))
}

fn skip_request(_body: &[u8], root: &Path) -> ApiResult {
    require_full()?;
    let mut guard = lock();
    let Some(state) = guard.as_mut() else {
        return Err((400, t!("cmd.serve.tutorial_no_lesson")));
    };
    let lesson = &LESSONS[state.lesson];
    if state.step >= state.steps {
        return Err((400, t!("cmd.serve.tutorial_lesson_done")));
    }
    // Skipping is the tutorial engine's own `skip`, so the next step is
    // rendered and counted exactly as it is in the terminal.
    let reply = state
        .shell
        .run("tutorial skip")
        .map_err(|message| (500, message))?;
    state.step = reply.step;
    state.steps = reply.steps.max(lesson.steps.len());
    state.cwd = PathBuf::from(&reply.cwd);
    Ok(state_value(root, state, &reply.output, !reply.ok))
}

/// Refuse the two things a lab line must never do: hang a TTY-less child, or
/// end the shell the page is talking to.
///
/// The tutorial allowlist is *not* repeated here: the engine checks it after
/// alias expansion, so an alias a lesson creates still counts, and the page
/// shows the engine's own refusal instead of inventing a second one.
fn guard_line(line: &str) -> Result<(), (u16, String)> {
    let (cmd, args) = split_line(line);
    if cmd.is_empty() {
        return Err((400, t!("cmd.serve.tutorial_line_required")));
    }
    if TERMINAL_ONLY.contains(&cmd.as_str()) {
        return Err((403, t!("cmd.serve.tutorial_terminal_only", cmd)));
    }
    if LAB_FORBIDDEN.contains(&cmd.as_str())
        || (cmd == "tutorial" && matches!(args.as_str(), "exit" | "stop"))
    {
        return Err((403, t!("cmd.serve.tutorial_shell_kept", cmd)));
    }
    Ok(())
}

fn state_value(root: &Path, state: &LabState, output: &str, failed: bool) -> Value {
    let lesson = &LESSONS[state.lesson];
    let done = state.step >= state.steps;
    json!({
        "ok": true,
        "lesson": lesson.key,
        "title": lesson.title,
        "step": state.step,
        "steps": state.steps,
        "cwd": display_cwd(root, &state.cwd),
        "lesson_done": done,
        "output": output,
        "failed": failed,
        "also_try": if state.step > 0 && state.step <= lesson.steps.len() {
            lesson.steps[state.step - 1].also_try
        } else {
            ""
        },
    })
}

/// `cmd` lowercased plus the raw argument tail, the way the shell splits a line.
fn split_line(line: &str) -> (String, String) {
    let mut parts = line.splitn(2, ' ');
    let cmd = parts.next().unwrap_or("").to_lowercase();
    let args = parts.next().unwrap_or("").trim().to_string();
    (cmd, args)
}

fn display_cwd(root: &Path, cwd: &Path) -> String {
    let relative = cwd.strip_prefix(root).unwrap_or(Path::new(""));
    let text = relative.to_string_lossy().replace('\\', "/");
    if text.is_empty() {
        ".".to_string()
    } else {
        text
    }
}

fn print_tutorial_help() {
    println!("{}", t!("cmd.serve.tutorial_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.tutorial_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!(
        "  {}",
        t!(
            "cmd.serve.tutorial_help_port",
            Config::global_get_serve_port(ServeService::Tutorial)
        )
    );
    println!(
        "  {}",
        t!(
            "cmd.serve.tutorial_help_bind",
            Config::global_get_serve_bind(ServeService::Tutorial)
        )
    );
    println!("  {}", t!("cmd.serve.tutorial_help_full"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.tutorial_example"));
    println!("  {}", t!("cmd.serve.tutorial_example_full"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::commands::builtin::tutorial::tutorial::engine::ALLOWED_IN_LAB;

    fn temp_root(tag: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("ntc-serve-tutorial-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        crate::shell::commands::builtin::tutorial::tutorial::lessons::ensure_workspace_at(&root)
            .expect("workspace");
        root
    }

    #[test]
    fn page_is_the_tutorial_ui() {
        assert!(PAGE.contains("ntc tutorial"));
        assert!(PAGE.contains("/api/tutorial/info"));
        assert!(PAGE.contains("/api/tutorial/run"));
        assert!(!PAGE.contains("<script src="));
        // The master switch is the flag, never a client-supplied value.
        assert!(PAGE.contains("state.full"));
        // The lab output is coloured from `/api/tutorial/info`, not hardcoded.
        assert!(PAGE.contains("function ansiToHtml"));
        assert!(PAGE.contains("--term-bg"));
        assert!(PAGE.contains("--ansi-"));
    }

    /// Every lesson and every step must reach the page, in table order, so the
    /// browser can never show less than `tutorial list` does.
    #[test]
    fn info_lists_every_lesson_and_step() {
        let root = Path::new("/tmp/ntc/tutorial");
        let value = info(root);
        assert_eq!(value["ok"], json!(true));
        assert_eq!(value["workspace"], json!(root.display().to_string()));
        assert_eq!(value["count"], json!(LESSONS.len()));
        assert_eq!(value["full"], json!(false));

        let lessons = value["lessons"].as_array().expect("lessons array");
        assert_eq!(lessons.len(), LESSONS.len());
        for (rendered, lesson) in lessons.iter().zip(LESSONS) {
            assert_eq!(rendered["key"], json!(lesson.key));
            assert_eq!(rendered["title"], json!(lesson.title));
            assert_eq!(rendered["summary"], json!(lesson.summary));
            let steps = rendered["steps"].as_array().expect("steps array");
            assert_eq!(steps.len(), lesson.steps.len(), "{}", lesson.key);
            for (step, source) in steps.iter().zip(lesson.steps) {
                assert_eq!(step["goal"], json!(source.goal));
                assert_eq!(step["command"], json!(source.command));
                assert_eq!(step["hint"], json!(source.hint));
                assert_eq!(step["also_try"], json!(source.also_try));
            }
        }
    }

    /// The lab terminal is painted from the active theme, not a built-in
    /// palette: background, foreground and the 16 named ANSI colours.
    #[test]
    fn info_reports_the_active_theme() {
        fn assert_colour(value: &Value, label: &str) {
            // A reset role is sent as null so the page keeps its own default.
            if value.is_null() {
                return;
            }
            let colour = value.as_str().unwrap_or("");
            assert!(
                colour.len() == 7 && colour.starts_with('#'),
                "{label} = {colour}"
            );
        }
        let value = info(Path::new("/tmp"));
        let theme = value.get("theme").expect("theme object");
        assert!(theme["name"].as_str().is_some());
        for key in ["bg", "fg"] {
            assert_colour(&theme["terminal"][key], key);
        }
        let ansi = theme["ansi"].as_array().expect("ansi array");
        assert_eq!(ansi.len(), 16);
        for colour in ansi {
            assert_colour(colour, "ansi");
        }
        for key in [
            "prompt", "arrow", "success", "error", "warning", "info", "muted",
        ] {
            assert_colour(&theme["shell"][key], &format!("shell.{key}"));
        }
    }

    /// The page renders these as the line to type; an empty one would leave a
    /// blank code block with nothing to copy.
    #[test]
    fn every_rendered_step_has_a_command() {
        let value = info(Path::new("/tmp"));
        for lesson in value["lessons"].as_array().unwrap() {
            for step in lesson["steps"].as_array().unwrap() {
                assert!(!step["command"].as_str().unwrap().trim().is_empty());
                assert!(!step["goal"].as_str().unwrap().trim().is_empty());
            }
        }
    }

    /// Without `--full` every lab endpoint refuses before it can touch the
    /// workspace or start a process.
    #[test]
    fn lab_endpoints_are_off_by_default() {
        let root = Path::new(".");
        for (body, status) in [
            (r#"{"lesson":"cd"}"#, 403),
            (r#"{"line":"where"}"#, 403),
            (r#"{}"#, 403),
        ] {
            match open_request(body.as_bytes(), root) {
                Err((s, _)) => assert_eq!(s, status, "open {}", body),
                Ok(_) => panic!("open accepted {}", body),
            }
            match run_request(body.as_bytes(), root) {
                Err((s, _)) => assert_eq!(s, status, "run {}", body),
                Ok(_) => panic!("run accepted {}", body),
            }
            match skip_request(body.as_bytes(), root) {
                Err((s, _)) => assert_eq!(s, status, "skip {}", body),
                Ok(_) => panic!("skip accepted {}", body),
            }
        }
    }

    /// The status line is the only thing that ends a reply, and a command that
    /// printed without a newline keeps its tail in the head.
    #[test]
    fn the_marker_line_splits_output_from_status() {
        let (head, status) = split_marker(
            "hello\nworld ntclab1 {\"cwd\":\"/lab\",\"ok\":true}",
            "ntclab1",
        )
        .expect("marker found");
        assert_eq!(head, "hello\nworld ");
        let status = status.expect("status json");
        assert_eq!(status["cwd"], json!("/lab"));
        assert_eq!(status["ok"], json!(true));

        // A line without the token is ordinary output.
        assert!(split_marker("plain output", "ntclab1").is_none());
    }

    /// A reply carries the shell's folder, its success flag and the lesson the
    /// tutorial engine reports — never the page's own guess.
    #[test]
    fn a_reply_reads_the_shell_state() {
        let status = json!({
            "cwd": "/lab/cd",
            "ok": false,
            "tutorial": {"lesson": "cd", "step": 2, "steps": 3, "done": false},
        });
        let reply = Reply::from(status, "output text".to_string()).expect("reply");
        assert_eq!(reply.cwd, "/lab/cd");
        assert!(!reply.ok);
        assert_eq!(reply.lesson.as_deref(), Some("cd"));
        assert_eq!(reply.step, 2);
        assert_eq!(reply.steps, 3);
        assert_eq!(reply.output, "output text");

        // A shell outside tutorial mode has no lesson: that is a state, not a
        // parse error.
        let plain = Reply::from(
            json!({"cwd": "/", "ok": true, "tutorial": null}),
            String::new(),
        )
        .expect("reply");
        assert!(plain.lesson.is_none());
    }

    #[test]
    fn lines_split_like_the_shell() {
        assert_eq!(
            split_line("view -d 2 .."),
            ("view".to_string(), "-d 2 ..".to_string())
        );
        assert_eq!(split_line("WHERE"), ("where".to_string(), String::new()));
        assert_eq!(split_line("  "), (String::new(), String::new()));
    }

    #[test]
    fn cwd_is_shown_relative_to_the_lab() {
        let root = Path::new("/lab");
        assert_eq!(display_cwd(root, Path::new("/lab")), ".");
        assert_eq!(display_cwd(root, Path::new("/lab/cd/inner")), "cd/inner");
    }

    #[test]
    fn ansi_sequences_survive_for_the_browser() {
        let reply = Reply::from(
            json!({"cwd": "/lab", "ok": true, "tutorial": null}),
            "\u{1b}[31mred\u{1b}[0m text\n\n".to_string(),
        )
        .expect("reply");
        assert_eq!(reply.output, "\u{1b}[31mred\u{1b}[0m text");
        assert_eq!(clean_output(" plain "), " plain");
    }

    /// The lab must never hand the shell a line that hangs it or ends it.
    #[test]
    fn the_lab_refuses_what_would_break_the_session() {
        for line in ["serve", "ne draft.md", "sys", "ndb"] {
            assert!(guard_line(line).is_err(), "{} should be refused", line);
        }
        for line in ["exit", "quit", "tutorial exit", "tutorial stop"] {
            assert!(guard_line(line).is_err(), "{} should be refused", line);
        }
        for line in ["where", "cd inner/", "view notes.txt", "tutorial skip"] {
            assert!(guard_line(line).is_ok(), "{} should be allowed", line);
        }
    }

    /// A blocked TTY command is in the tutorial allowlist — the two lists
    /// answer different questions and must not be confused.
    #[test]
    fn terminal_only_commands_are_still_in_the_lab_allowlist() {
        for cmd in TERMINAL_ONLY {
            assert!(
                ALLOWED_IN_LAB.contains(cmd),
                "{} is not a lab command, so the terminal-only list is wrong",
                cmd
            );
        }
        assert!(!TERMINAL_ONLY.contains(&"where"));
    }

    /// The lab opens a lesson by running the real `tutorial` command, so the
    /// fixtures it starts from must exist for every lesson.
    #[test]
    fn every_lesson_folder_can_be_prepared() {
        let root = temp_root("open");
        for (index, lesson) in LESSONS.iter().enumerate() {
            reset_lesson(&root, index).expect("fixtures");
            assert!(
                root.join(lesson.key).is_dir(),
                "{} has no folder to start in",
                lesson.key
            );
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
