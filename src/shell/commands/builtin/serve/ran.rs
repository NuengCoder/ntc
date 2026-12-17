//! `serve ran` — browser inspector and opt-in runner for the project's
//! `NTCRANFILE`.
//!
//! Reads (state, dry-run plan) are always available. Execution requires
//! `--allow-run` and a loopback bind; every run request is refused otherwise.
//! Runs are supervised in a background thread: one at a time, output is
//! captured and polled incrementally, and cancellation kills the child.

use super::share::public_base_url;
use super::web;
use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_warning};
use crate::shell::commands::builtin::ran::ranfile::check;
use crate::shell::commands::builtin::ran::ranfile::parser;
use crate::shell::commands::builtin::ran::ranfile::platform;
use crate::shell::commands::builtin::ran::ranfile::runner::{resolve_order, skipped_deps};
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::net::http::respond;
use crate::shell::commands::support::net::tokenize;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PAGE: &str = include_str!("assets/ran_web.html");

/// Captured output limit per run. Anything beyond this is dropped and the run
/// is marked `truncated` so the UI can say so.
const MAX_OUTPUT: usize = 256 * 1024;

pub(crate) fn cmd_serve_ran(args: &str, nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_ran_help();
        return Ok(false);
    }
    let cwd = nav.current_path().to_path_buf();

    let mut port = Config::global_get_serve_port(ServeService::Ran);
    let mut bind = Config::global_get_serve_bind(ServeService::Ran);
    let mut allow_run = false;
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
            "-r" | "--allow-run" => allow_run = true,
            other => anyhow::bail!("{}", t!("cmd.serve.unknown_option", other)),
        }
        i += 1;
    }

    if allow_run && !web::is_loopback(&bind) {
        anyhow::bail!("{}", t!("cmd.serve.ran_run_loopback"));
    }

    let registry = Arc::new(Registry::default());
    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&t!("cmd.serve.ran_serving", public_base_url(&bind, port)));
    if allow_run {
        print_warning(&t!("cmd.serve.ran_run_enabled"));
    }
    if !web::is_loopback(&bind) {
        print_info(&t!("cmd.serve.ran_local_warning"));
    }

    let shutdown = Arc::new(AtomicBool::new(false));
    crate::shell::commands::init_ctrlc_handler();
    crate::shell::commands::register_shutdown_flag(shutdown.clone());
    listener.set_nonblocking(true)?;
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let cwd = cwd.clone();
                let registry = registry.clone();
                std::thread::spawn(move || handle(stream, &cwd, allow_run, &registry));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => print_error(&format!("Accept: {}", e)),
        }
    }
    print_info(&t!("cmd.serve.stopped"));
    crate::shell::commands::unregister_shutdown_flag(&shutdown);
    crate::shell::commands::init_ctrlc_handler();
    Ok(false)
}

fn handle(mut stream: TcpStream, cwd: &Path, allow_run: bool, registry: &Arc<Registry>) {
    let request = match web::read_request(&mut stream) {
        Ok(request) => request,
        Err(status) => {
            web::error_response(&mut stream, status, "invalid request");
            return;
        }
    };
    route(&mut stream, &request, cwd, allow_run, registry);
}

fn route(
    stream: &mut TcpStream,
    request: &web::Request,
    cwd: &Path,
    allow_run: bool,
    registry: &Arc<Registry>,
) {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            respond(stream, 200, "text/html; charset=utf-8", PAGE.as_bytes());
        }
        ("GET", "/api/ran/state") => web::json_response(stream, 200, &state(cwd, allow_run)),
        ("GET", "/api/ran/plan") => match request.query("target") {
            Some(target) => match plan(cwd, target) {
                Ok(value) => web::json_response(stream, 200, &value),
                Err(error) => web::error_response(stream, 400, &error),
            },
            None => web::error_response(stream, 400, "target is required"),
        },
        ("POST", "/api/ran/run") => start_route(stream, &request.body, cwd, allow_run, registry),
        ("GET", "/api/ran/run") => {
            let id = request.query("id").and_then(|v| v.parse::<u64>().ok());
            let since = request
                .query("since")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            match registry.snapshot(id, since) {
                Some(value) => web::json_response(stream, 200, &value),
                None => web::error_response(stream, 404, "no run yet"),
            }
        }
        ("POST", "/api/ran/cancel") => cancel_route(stream, &request.body, registry),
        ("GET", "/api/ran/runs") => web::json_response(stream, 200, &registry.history()),
        _ => web::error_response(stream, 404, "not found"),
    }
}

fn state(cwd: &Path, allow_run: bool) -> Value {
    let Some((path, fmt)) = parser::resolve(cwd) else {
        return json!({
            "found": false,
            "allow_run": allow_run,
            "candidates": parser::ranfile_names(),
        });
    };
    let path_text = path.display().to_string();
    let content = match std::fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) => {
            return json!({
                "found": true,
                "allow_run": allow_run,
                "path": path_text,
                "format": fmt.ext(),
                "error": error.to_string(),
                "targets": [],
                "problems": [],
            });
        }
    };
    let problems = check::check_text_as(&content, fmt);
    if !problems.is_empty() {
        return json!({
            "found": true,
            "allow_run": allow_run,
            "path": path_text,
            "format": fmt.ext(),
            "problems": problems_json(&problems),
            "targets": [],
        });
    }
    let ranfile = match parser::parse_text(&content, fmt) {
        Ok(ranfile) => ranfile,
        Err(error) => {
            return json!({
                "found": true,
                "allow_run": allow_run,
                "path": path_text,
                "format": fmt.ext(),
                "error": error.to_string(),
                "targets": [],
                "problems": [],
            });
        }
    };

    let mut names: Vec<&String> = ranfile.targets.keys().collect();
    names.sort();
    let mut targets = Vec::new();
    for name in names {
        let target = &ranfile.targets[name];
        let order = resolve_order(name, &ranfile);
        targets.push(json!({
            "name": name,
            "deps": target.deps,
            "command": target.cmd,
            "expanded": parser::expand_command(&target.cmd, &ranfile),
            "os": target.os,
            "applicable": platform::applies(&target.os),
            "good": target.good,
            "good_expanded": parser::expand_command(&target.good, &ranfile),
            "bad": target.bad,
            "bad_expanded": parser::expand_command(&target.bad, &ranfile),
            "order": order.as_ref().ok(),
            "order_error": order.as_ref().err(),
        }));
    }

    json!({
        "found": true,
        "allow_run": allow_run,
        "path": path_text,
        "format": fmt.ext(),
        "host": platform::host_label(),
        "vars": sorted_map(&ranfile.vars),
        "env": sorted_map(&ranfile.env),
        "targets": targets,
        "problems": [],
    })
}

fn plan(cwd: &Path, target: &str) -> std::result::Result<Value, String> {
    let ranfile = parser::parse(cwd).map_err(|e| e.to_string())?;
    if !ranfile.targets.contains_key(target) {
        return Err(format!("target '{}' not found", target));
    }
    let order = resolve_order(target, &ranfile)?;
    let steps: Vec<Value> = order
        .iter()
        .map(|name| {
            let command = &ranfile.targets[name].cmd;
            json!({
                "name": name,
                "command": parser::expand_command(command, &ranfile),
            })
        })
        .collect();
    let root = &ranfile.targets[target];
    let skipped: Vec<Value> = skipped_deps(target, &ranfile)
        .into_iter()
        .map(|(name, os)| json!({ "name": name, "os": os }))
        .collect();
    let good = parser::expand_command(&root.good, &ranfile);
    let bad = parser::expand_command(&root.bad, &ranfile);
    Ok(json!({
        "target": target,
        "skipped": skipped,
        "order": order,
        "steps": steps,
        "good": if good.trim().is_empty() { Value::Null } else { json!(good) },
        "bad": if bad.trim().is_empty() { Value::Null } else { json!(bad) },
        "env": sorted_map(&ranfile.env),
    }))
}

fn start_route(
    stream: &mut TcpStream,
    body: &[u8],
    cwd: &Path,
    allow_run: bool,
    registry: &Arc<Registry>,
) {
    let Some(value) = web::body_json(body) else {
        web::error_response(stream, 400, "invalid json");
        return;
    };
    let target = value
        .get("target")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let Some(target) = target else {
        web::error_response(stream, 400, "target is required");
        return;
    };
    match start_run(cwd, allow_run, registry, target, None) {
        Ok(value) => web::json_response(stream, 202, &value),
        Err((status, message)) => web::error_response(stream, status, &message),
    }
}

fn cancel_route(stream: &mut TcpStream, body: &[u8], registry: &Arc<Registry>) {
    let value = web::body_json(body).unwrap_or_else(|| json!({}));
    let id = value.get("id").and_then(Value::as_u64);
    match registry.cancel(id) {
        Ok(()) => web::json_response(stream, 200, &json!({ "ok": true })),
        Err((status, message)) => web::error_response(stream, status, &message),
    }
}

/// Validate the target, reserve the single run slot, then hand execution to a
/// background thread.
fn start_run(
    cwd: &Path,
    allow_run: bool,
    registry: &Arc<Registry>,
    target: &str,
    delay: Option<Duration>,
) -> std::result::Result<Value, (u16, String)> {
    if !allow_run {
        return Err((
            403,
            "execution is disabled; restart serve ran with --allow-run".to_string(),
        ));
    }
    let ranfile = parser::parse(cwd).map_err(|e| (400, e.to_string()))?;
    if !ranfile.targets.contains_key(target) {
        return Err((404, format!("target '{}' not found", target)));
    }
    // A target written for another OS would fail mid-run behind the page; the
    // request is refused with the reason instead of starting it.
    if !platform::applies(&ranfile.targets[target].os) {
        return Err((
            409,
            format!(
                "target '{}' is for {}; this server is {}",
                target,
                platform::label(&ranfile.targets[target].os),
                platform::host_label()
            ),
        ));
    }
    let order = resolve_order(target, &ranfile).map_err(|e| (400, e))?;
    let steps: Vec<(String, String)> = order
        .iter()
        .map(|name| {
            (
                name.clone(),
                parser::expand_command(&ranfile.targets[name].cmd, &ranfile),
            )
        })
        .collect();
    let env = ranfile.env.clone();
    let root = &ranfile.targets[target];
    let hooks = Hooks {
        target: target.to_string(),
        good: parser::expand_command(&root.good, &ranfile),
        bad: parser::expand_command(&root.bad, &ranfile),
    };

    let (id, cancel) = registry.begin(target).map_err(|_| {
        (
            409,
            "a run is already active; wait for it to finish or cancel it".to_string(),
        )
    })?;

    let cwd = cwd.to_path_buf();
    let registry = registry.clone();
    std::thread::spawn(move || {
        if let Some(delay) = delay {
            std::thread::sleep(delay);
        }
        execute(&registry, id, &steps, &hooks, &env, &cwd, &cancel);
    });

    Ok(json!({
        "id": id,
        "target": target,
        "status": "Running",
        "order": order,
    }))
}

/// The requested target's hooks; only this target carries them into a run.
struct Hooks {
    target: String,
    good: String,
    bad: String,
}

enum StepOutcome {
    Succeeded(Option<i32>),
    Failed(Option<i32>),
    Cancelled,
}

fn execute(
    registry: &Arc<Registry>,
    id: u64,
    steps: &[(String, String)],
    hooks: &Hooks,
    env: &HashMap<String, String>,
    cwd: &Path,
    cancel: &Arc<AtomicBool>,
) {
    let mut failed = false;
    let mut cancelled = false;
    let mut exit_code = None;

    for (name, command) in steps {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            registry.set_step(id, name, "Cancelled");
            break;
        }
        if command.trim().is_empty() {
            registry.set_step(id, name, "Skipped");
            continue;
        }

        match run_one(registry, id, name, command, env, cwd, cancel) {
            StepOutcome::Succeeded(code) => exit_code = code,
            StepOutcome::Failed(code) => {
                exit_code = code;
                failed = true;
                break;
            }
            StepOutcome::Cancelled => {
                cancelled = true;
                break;
            }
        }
    }

    // A cancel that arrived after the last step still means the run was
    // aborted, so it gets the bad hook rather than the good one.
    if !failed && !cancelled && cancel.load(Ordering::Relaxed) {
        cancelled = true;
    }

    let run_good = !failed && !cancelled;
    let hook = if run_good { &hooks.good } else { &hooks.bad };
    if !hook.trim().is_empty() {
        // Cancellation stops the plan, not the cleanup hook: clear the flag so
        // `bad` can run. A second Cancel still stops the hook.
        cancel.store(false, Ordering::Relaxed);
        let label = if run_good { "good" } else { "bad" };
        let name = format!("{} ({})", hooks.target, label);
        match run_one(registry, id, &name, hook, env, cwd, cancel) {
            StepOutcome::Succeeded(_) => {}
            StepOutcome::Failed(code) => {
                if !cancelled {
                    exit_code = code;
                }
                failed = true;
            }
            StepOutcome::Cancelled => cancelled = true,
        }
    }

    let status = if cancelled {
        "Cancelled"
    } else if failed {
        "Failed"
    } else {
        "Succeeded"
    };
    registry.finish(id, status, exit_code);
}

fn run_one(
    registry: &Arc<Registry>,
    id: u64,
    name: &str,
    command: &str,
    env: &HashMap<String, String>,
    cwd: &Path,
    cancel: &Arc<AtomicBool>,
) -> StepOutcome {
    registry.set_step(id, name, "Running");
    registry.append(id, &format!("$ [{}] {}\n\n", name, command.trim()));

    let mut child = match spawn_shell(command, cwd, env) {
        Err(error) => {
            registry.append(id, &format!("failed to start: {}\n\n", error));
            registry.set_step(id, name, "Failed");
            return StepOutcome::Failed(None);
        }
        Ok(child) => child,
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let mut readers = Vec::new();
    if let Some(out) = stdout {
        readers.push(spawn_reader(registry.clone(), id, out));
    }
    if let Some(err) = stderr {
        readers.push(spawn_reader(registry.clone(), id, err));
    }

    let mut killed = false;
    let mut kill_deadline = None;
    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            if !killed {
                // The shell wrapper is not the real work: kill the whole
                // tree, or the command keeps running.
                kill_process_tree(&mut child);
                killed = true;
                kill_deadline = Some(std::time::Instant::now() + Duration::from_secs(3));
            }
            if kill_deadline.is_some_and(|deadline| std::time::Instant::now() > deadline) {
                break None;
            }
        }
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(error) => {
                registry.append(id, &format!("wait failed: {}\n\n", error));
                break None;
            }
        }
    };
    // Never block the run on a reader: a process we could not kill
    // keeps its pipes open, and waiting for EOF would hang here.
    let join_deadline = std::time::Instant::now() + Duration::from_secs(2);
    for reader in readers {
        while !reader.is_finished() {
            if std::time::Instant::now() > join_deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        if reader.is_finished() {
            let _ = reader.join();
        }
    }

    if cancel.load(Ordering::Relaxed) {
        registry.set_step(id, name, "Cancelled");
        registry.append(id, "\n[cancelled]\n\n");
        return StepOutcome::Cancelled;
    }

    match status {
        Some(status) if status.success() => {
            registry.set_step(id, name, "Succeeded");
            registry.append(id, &format!("\n[exit {}]\n\n", exit_label(status.code())));
            StepOutcome::Succeeded(status.code())
        }
        Some(status) => {
            registry.set_step(id, name, "Failed");
            registry.append(id, &format!("\n[exit {}]\n\n", exit_label(status.code())));
            StepOutcome::Failed(status.code())
        }
        None => {
            registry.set_step(id, name, "Failed");
            StepOutcome::Failed(None)
        }
    }
}

fn exit_label(code: Option<i32>) -> String {
    code.map(|c| c.to_string())
        .unwrap_or_else(|| "signal".to_string())
}

fn spawn_reader(
    registry: Arc<Registry>,
    id: u64,
    mut reader: impl Read + Send + 'static,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut pending: Vec<u8> = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let read = match reader.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            pending.extend_from_slice(&buf[..read]);
            let (valid_len, text) = match std::str::from_utf8(&pending) {
                Ok(text) => (pending.len(), text.to_string()),
                Err(error) => {
                    let upto = error.valid_up_to();
                    let text = String::from_utf8_lossy(&pending[..upto]).into_owned();
                    (upto, text)
                }
            };
            if !text.is_empty() {
                registry.append(id, &text);
            }
            pending.drain(..valid_len);
            // A partial multi-byte tail that never completes cannot be
            // rendered; drop it rather than growing the buffer forever.
            if pending.len() > 3 {
                pending.clear();
            }
        }
        if !pending.is_empty() {
            registry.append(id, &String::from_utf8_lossy(&pending));
        }
    })
}

/// Stop the command and anything it spawned. `child` is the shell wrapper, so
/// killing only it leaves the real work alive (and holding the output pipes).
#[cfg(windows)]
fn kill_process_tree(child: &mut Child) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = Command::new("taskkill")
        .args(["/F", "/T", "/PID", &child.id().to_string()])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
}

#[cfg(not(windows))]
fn kill_process_tree(child: &mut Child) {
    // `sh -c "<single command>"` execs in place, so the child is the command.
    let _ = child.kill();
}

#[cfg(windows)]
fn spawn_shell(line: &str, cwd: &Path, env: &HashMap<String, String>) -> std::io::Result<Child> {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("cmd");
    // Match the shell's own invocation: raw `/S /C "<line>"` keeps quoted
    // executable paths and embedded quotes intact.
    cmd.raw_arg("/S");
    cmd.raw_arg("/C");
    cmd.raw_arg(format!("\"{}\"", line));
    cmd.current_dir(cwd)
        .envs(env)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
}

#[cfg(not(windows))]
fn spawn_shell(line: &str, cwd: &Path, env: &HashMap<String, String>) -> std::io::Result<Child> {
    Command::new("sh")
        .args(["-c", line])
        .current_dir(cwd)
        .envs(env)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
}

// ---- run registry ----------------------------------------------------------

#[derive(Clone)]
struct Step {
    name: String,
    status: String,
}

struct Run {
    id: u64,
    target: String,
    status: String,
    started_at: u64,
    finished_at: Option<u64>,
    exit_code: Option<i32>,
    steps: Vec<Step>,
    output: Arc<Mutex<String>>,
    truncated: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
struct RegistryInner {
    current: Option<Run>,
    running: bool,
    history: Vec<Value>,
    next_id: u64,
}

#[derive(Default)]
struct Registry {
    inner: Mutex<RegistryInner>,
}

impl Registry {
    fn begin(&self, target: &str) -> std::result::Result<(u64, Arc<AtomicBool>), ()> {
        let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if inner.running {
            return Err(());
        }
        inner.next_id += 1;
        let id = inner.next_id;
        let cancel = Arc::new(AtomicBool::new(false));
        inner.current = Some(Run {
            id,
            target: target.to_string(),
            status: "Running".to_string(),
            started_at: now_secs(),
            finished_at: None,
            exit_code: None,
            steps: Vec::new(),
            output: Arc::new(Mutex::new(String::new())),
            truncated: Arc::new(AtomicBool::new(false)),
            cancel: cancel.clone(),
        });
        inner.running = true;
        Ok((id, cancel))
    }

    fn append(&self, id: u64, text: &str) {
        let output = {
            let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            match inner.current.as_ref().filter(|run| run.id == id) {
                Some(run) => (run.output.clone(), run.truncated.clone()),
                None => return,
            }
        };
        append_output(&output.0, &output.1, text);
    }

    fn set_step(&self, id: u64, name: &str, status: &str) {
        let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let Some(run) = inner.current.as_mut().filter(|run| run.id == id) else {
            return;
        };
        match run.steps.iter_mut().find(|step| step.name == name) {
            Some(step) => step.status = status.to_string(),
            None => run.steps.push(Step {
                name: name.to_string(),
                status: status.to_string(),
            }),
        }
    }

    fn finish(&self, id: u64, status: &str, exit_code: Option<i32>) {
        let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let Some(run) = inner.current.as_mut().filter(|run| run.id == id) else {
            inner.running = false;
            return;
        };
        run.status = status.to_string();
        run.finished_at = Some(now_secs());
        run.exit_code = exit_code;
        let summary = json!({
            "id": run.id,
            "target": run.target,
            "status": run.status,
            "started_at": run.started_at,
            "finished_at": run.finished_at,
            "exit_code": run.exit_code,
        });
        inner.history.insert(0, summary);
        inner.history.truncate(20);
        inner.running = false;
    }

    fn cancel(&self, id: Option<u64>) -> std::result::Result<(), (u16, String)> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let Some(run) = inner.current.as_ref() else {
            return Err((404, "no run yet".to_string()));
        };
        if id.is_some_and(|id| id != run.id) {
            return Err((404, "run not found".to_string()));
        }
        if !inner.running {
            return Err((409, "run already finished".to_string()));
        }
        run.cancel.store(true, Ordering::Relaxed);
        Ok(())
    }

    fn snapshot(&self, id: Option<u64>, since: usize) -> Option<Value> {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let run = inner.current.as_ref()?;
        if id.is_some_and(|id| id != run.id) {
            return None;
        }
        let output = run.output.lock().unwrap_or_else(|p| p.into_inner());
        let start = floor_char_boundary(&output, since.min(output.len()));
        let chunk = &output[start..];
        Some(json!({
            "id": run.id,
            "target": run.target,
            "status": run.status,
            "running": inner.running,
            "started_at": run.started_at,
            "finished_at": run.finished_at,
            "exit_code": run.exit_code,
            "steps": run.steps.iter().map(|step| json!({
                "name": step.name,
                "status": step.status,
            })).collect::<Vec<_>>(),
            "output": chunk,
            "cursor": output.len(),
            "truncated": run.truncated.load(Ordering::Relaxed),
        }))
    }

    fn history(&self) -> Value {
        let inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        json!({ "runs": inner.history })
    }
}

fn append_output(output: &Arc<Mutex<String>>, truncated: &Arc<AtomicBool>, text: &str) {
    if text.is_empty() {
        return;
    }
    let mut out = output.lock().unwrap_or_else(|p| p.into_inner());
    let remaining = MAX_OUTPUT.saturating_sub(out.len());
    if remaining == 0 {
        truncated.store(true, Ordering::Relaxed);
        return;
    }
    if text.len() > remaining {
        let cut = floor_char_boundary(text, remaining);
        out.push_str(&text[..cut]);
        truncated.store(true, Ordering::Relaxed);
    } else {
        out.push_str(text);
    }
}

fn floor_char_boundary(text: &str, index: usize) -> usize {
    let mut index = index.min(text.len());
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn sorted_map(map: &HashMap<String, String>) -> Value {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    let mut out = Map::new();
    for key in keys {
        out.insert(key.clone(), json!(map[key]));
    }
    Value::Object(out)
}

fn problems_json(problems: &[check::Problem]) -> Value {
    Value::Array(
        problems
            .iter()
            .map(|p| {
                json!({
                    "line": p.line,
                    "column": p.col,
                    "message": p.message,
                    "hint": p.hint,
                })
            })
            .collect(),
    )
}

fn print_ran_help() {
    println!("{}", t!("cmd.serve.ran_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.ran_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!("  {}", t!("cmd.serve.ran_help_port"));
    println!("  {}", t!("cmd.serve.ran_help_bind"));
    println!("  {}", t!("cmd.serve.ran_help_allow_run"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.ran_example"));
    println!("  {}", t!("cmd.serve.ran_example_run"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::test_support::TempCwd;

    fn ranfile_fixture(body: &str) -> TempCwd {
        TempCwd::with_fixture(&[("NTCRANFILE.toml", body)], &[])
    }

    fn wait_for_finish(registry: &Arc<Registry>, timeout: Duration) -> Value {
        let deadline = std::time::Instant::now() + timeout;
        loop {
            if let Some(value) = registry.snapshot(None, 0) {
                if value["running"] == false {
                    return value;
                }
            }
            if std::time::Instant::now() > deadline {
                panic!("run did not finish in time");
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn page_is_the_ran_dashboard() {
        assert!(PAGE.contains("ntc ran"));
        assert!(PAGE.contains("/api/ran/state"));
        assert!(PAGE.contains("/api/ran/run"));
        assert!(PAGE.contains("/api/ran/cancel"));
        assert!(PAGE.contains("On success"));
        assert!(PAGE.contains("On failure"));
        assert!(!PAGE.contains("<script src="));
    }

    #[test]
    fn state_lists_targets_and_resolves_order() {
        let _cwd = ranfile_fixture(
            "[targets.build]\ndeps = [\"lint\"]\ncmd = \"echo build\"\ngood = \"echo build-good\"\nbad = \"echo build-bad\"\n\n[targets.lint]\ndeps = []\ncmd = \"echo lint\"\n",
        );
        let value = state(Path::new("."), false);
        assert_eq!(value["found"], true);
        assert_eq!(value["allow_run"], false);
        let targets = value["targets"].as_array().expect("targets");
        let build = targets
            .iter()
            .find(|t| t["name"] == "build")
            .expect("build");
        assert_eq!(build["order"], json!(["lint", "build"]));
        assert_eq!(build["good"], "echo build-good");
        assert_eq!(build["good_expanded"], "echo build-good");
        assert_eq!(build["bad"], "echo build-bad");
        assert_eq!(build["bad_expanded"], "echo build-bad");
        let lint = targets.iter().find(|t| t["name"] == "lint").expect("lint");
        assert_eq!(lint["good"], "");
    }

    #[test]
    fn plan_is_a_dry_run_and_rejects_unknown_targets() {
        let _cwd = ranfile_fixture(
            "[targets.build]\ndeps = [\"lint\"]\ncmd = \"echo $(MSG)\"\ngood = \"echo good-$(MSG)\"\nbad = \"echo bad-$(MSG)\"\n\n[targets.lint]\ndeps = []\ncmd = \"echo lint\"\n\n[vars]\nMSG = \"build\"\n",
        );
        let value = plan(Path::new("."), "build").expect("plan");
        assert_eq!(value["order"], json!(["lint", "build"]));
        assert_eq!(value["good"], "echo good-build");
        assert_eq!(value["bad"], "echo bad-build");
        assert!(plan(Path::new("."), "missing").is_err());
    }

    #[test]
    fn run_is_refused_without_allow_run() {
        let _cwd = ranfile_fixture("[targets.hi]\ndeps = []\ncmd = \"echo hi\"\n");
        let registry = Arc::new(Registry::default());
        let error = start_run(Path::new("."), false, &registry, "hi", None).unwrap_err();
        assert_eq!(error.0, 403);
        assert!(registry.snapshot(None, 0).is_none());
    }

    #[test]
    fn harmless_target_runs_and_captures_output() {
        let _cwd = ranfile_fixture("[targets.hi]\ndeps = []\ncmd = \"echo hello-ntc\"\n");
        let registry = Arc::new(Registry::default());
        let started = start_run(Path::new("."), true, &registry, "hi", None).expect("start");
        assert_eq!(started["status"], "Running");
        let done = wait_for_finish(&registry, Duration::from_secs(20));
        assert_eq!(done["status"], "Succeeded");
        assert!(done["output"]
            .as_str()
            .expect("output")
            .contains("hello-ntc"));
        assert_eq!(done["steps"][0]["status"], "Succeeded");
    }

    #[cfg(windows)]
    const FAIL: &str = "exit /b 1";
    #[cfg(not(windows))]
    const FAIL: &str = "exit 1";

    #[test]
    fn good_hook_runs_after_success_without_running_bad() {
        let _cwd = ranfile_fixture(
            "[targets.hi]\ndeps = []\ncmd = \"echo hello-ntc\"\ngood = \"echo good-ntc\"\nbad = \"echo bad-ntc\"\n",
        );
        let registry = Arc::new(Registry::default());
        start_run(Path::new("."), true, &registry, "hi", None).expect("start");
        let done = wait_for_finish(&registry, Duration::from_secs(20));

        assert_eq!(done["status"], "Succeeded");
        let output = done["output"].as_str().expect("output");
        assert!(output.contains("good-ntc"), "{output}");
        assert!(!output.contains("bad-ntc"), "{output}");
        assert_eq!(done["steps"].as_array().expect("steps").len(), 2);
    }

    #[test]
    fn bad_hook_runs_after_failure() {
        let _cwd = ranfile_fixture(&format!(
            "[targets.broken]\ndeps = []\ncmd = \"{}\"\ngood = \"echo good-ntc\"\nbad = \"echo cleanup-ntc\"\n",
            FAIL
        ));
        let registry = Arc::new(Registry::default());
        start_run(Path::new("."), true, &registry, "broken", None).expect("start");
        let done = wait_for_finish(&registry, Duration::from_secs(20));

        assert_eq!(done["status"], "Failed");
        let output = done["output"].as_str().expect("output");
        assert!(output.contains("cleanup-ntc"), "{output}");
        assert!(!output.contains("good-ntc"), "{output}");
    }

    #[test]
    fn dependency_hooks_are_not_run() {
        let _cwd = ranfile_fixture(
            "[targets.root]\ndeps = [\"dep\"]\ncmd = \"echo root-ntc\"\n\n[targets.dep]\ndeps = []\ncmd = \"echo dep-ntc\"\ngood = \"echo dep-good-ntc\"\nbad = \"echo dep-bad-ntc\"\n",
        );
        let registry = Arc::new(Registry::default());
        start_run(Path::new("."), true, &registry, "root", None).expect("start");
        let done = wait_for_finish(&registry, Duration::from_secs(20));

        assert_eq!(done["status"], "Succeeded");
        let output = done["output"].as_str().expect("output");
        assert!(output.contains("root-ntc"), "{output}");
        assert!(!output.contains("dep-good-ntc"), "{output}");
        assert!(!output.contains("dep-bad-ntc"), "{output}");
    }

    #[test]
    fn cancelled_run_still_runs_the_bad_hook() {
        #[cfg(windows)]
        const SLOW: &str = "ping -n 20 127.0.0.1 > nul";
        #[cfg(not(windows))]
        const SLOW: &str = "sleep 20";
        let _cwd = ranfile_fixture(&format!(
            "[targets.slow]\ndeps = []\ncmd = \"{}\"\nbad = \"echo rescued-ntc\"\n",
            SLOW
        ));
        let registry = Arc::new(Registry::default());
        let started = start_run(Path::new("."), true, &registry, "slow", None).expect("start");
        let id = started["id"].as_u64().expect("id");
        std::thread::sleep(Duration::from_millis(300));
        registry.cancel(Some(id)).expect("cancel");
        let done = wait_for_finish(&registry, Duration::from_secs(20));

        assert_eq!(done["status"], "Cancelled");
        assert!(
            done["output"]
                .as_str()
                .expect("output")
                .contains("rescued-ntc"),
            "{done}"
        );
    }

    #[test]
    fn second_run_while_active_is_rejected() {
        let registry = Arc::new(Registry::default());
        registry.begin("first").expect("reserve");
        assert!(registry.begin("second").is_err());
    }

    #[test]
    fn cancel_marks_the_run_cancelled() {
        #[cfg(windows)]
        const SLOW: &str = "ping -n 20 127.0.0.1 > nul";
        #[cfg(not(windows))]
        const SLOW: &str = "sleep 20";
        let _cwd = ranfile_fixture(&format!("[targets.slow]\ndeps = []\ncmd = \"{}\"\n", SLOW));
        let registry = Arc::new(Registry::default());
        let started = start_run(Path::new("."), true, &registry, "slow", None).expect("start");
        let id = started["id"].as_u64().expect("id");
        std::thread::sleep(Duration::from_millis(300));
        registry.cancel(Some(id)).expect("cancel");
        let done = wait_for_finish(&registry, Duration::from_secs(20));
        assert_eq!(done["status"], "Cancelled");
    }

    #[test]
    fn finished_run_is_kept_in_history() {
        let _cwd = ranfile_fixture("[targets.hi]\ndeps = []\ncmd = \"echo hi\"\n");
        let registry = Arc::new(Registry::default());
        start_run(Path::new("."), true, &registry, "hi", None).expect("start");
        wait_for_finish(&registry, Duration::from_secs(20));
        let history = registry.history();
        assert_eq!(history["runs"][0]["target"], "hi");
    }

    #[test]
    fn output_keeps_ansi_and_is_capped() {
        let output = Arc::new(Mutex::new(String::new()));
        let truncated = Arc::new(AtomicBool::new(false));
        append_output(&output, &truncated, "\u{1b}[38;2;255;0;0mred\u{1b}[0m");
        assert_eq!(
            output.lock().unwrap().as_str(),
            "\u{1b}[38;2;255;0;0mred\u{1b}[0m"
        );

        let big = "x".repeat(MAX_OUTPUT + 10);
        append_output(&output, &truncated, &big);
        assert_eq!(output.lock().unwrap().len(), MAX_OUTPUT);
        assert!(truncated.load(Ordering::Relaxed));
    }
}
