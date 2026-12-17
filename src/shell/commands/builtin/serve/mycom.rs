//! `serve mycom` — browser dashboard for this machine.
//!
//! Displays CPU / memory / swap / disk usage, the per-core breakdown and a
//! process table (`pid` task manager), plus read-only panels for `spec`,
//! `showenv`, `usrpath`, `syspath`, `autoup` (Windows only), `uptimi` and the
//! current OS user.
//!
//! Read-only unless `--allow-edit` is passed: the payload exposes environment
//! variables and the process table, so the default bind is loopback. With
//! `--allow-edit` the `usrpath` / `syspath` panels may rewrite PATH (an
//! elevated shell is required) and the startup panel may add, remove, disable
//! or enable entries.

use super::share::public_base_url;
use super::web;
use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_warning};
use crate::shell::commands::builtin::autoup;
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::net::http::respond;
use crate::shell::commands::support::net::tokenize;
use crate::shell::commands::support::path_env;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Map, Value};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use sysinfo::{Disks, System};

const PAGE: &str = include_str!("assets/mycom_web.html");

/// Process rows returned by `/api/mycom/snapshot` unless `limit` says more.
const DEFAULT_LIMIT: usize = 40;
const MAX_LIMIT: usize = 300;

pub(crate) fn cmd_serve_mycom(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_mycom_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Mycom);
    let mut bind = Config::global_get_serve_bind(ServeService::Mycom);
    let mut allow_edit = false;
    let mut show_all = false;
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
            "-e" | "--allow-edit" => allow_edit = true,
            "--all" => show_all = true,
            other => anyhow::bail!("{}", t!("cmd.serve.unknown_option", other)),
        }
        i += 1;
    }

    let system = Arc::new(Mutex::new(baseline_system()));
    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&t!("cmd.serve.mycom_serving", public_base_url(&bind, port)));
    if !web::is_loopback(&bind) {
        print_warning(&t!("cmd.serve.mycom_local_warning"));
    }

    let shutdown = Arc::new(AtomicBool::new(false));
    crate::shell::commands::init_ctrlc_handler();
    crate::shell::commands::register_shutdown_flag(shutdown.clone());
    listener.set_nonblocking(true)?;
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let system = system.clone();
                std::thread::spawn(move || handle(stream, &system, allow_edit, show_all));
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

/// A `System` whose first CPU sample is already a delta, so the very first
/// request never reports 0% on every core.
fn baseline_system() -> System {
    let mut sys = System::new_all();
    sys.refresh_all();
    std::thread::sleep(Duration::from_millis(250));
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    sys
}

fn lock(system: &Arc<Mutex<System>>) -> MutexGuard<'_, System> {
    system.lock().unwrap_or_else(|poison| poison.into_inner())
}

fn handle(mut stream: TcpStream, system: &Arc<Mutex<System>>, allow_edit: bool, show_all: bool) {
    let request = match web::read_request(&mut stream) {
        Ok(request) => request,
        Err(status) => {
            web::error_response(&mut stream, status, "invalid request");
            return;
        }
    };
    route(&mut stream, &request, system, allow_edit, show_all);
}

fn route(
    stream: &mut TcpStream,
    request: &web::Request,
    system: &Arc<Mutex<System>>,
    allow_edit: bool,
    show_all: bool,
) {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            respond(stream, 200, "text/html; charset=utf-8", PAGE.as_bytes());
        }
        ("GET", "/api/mycom/snapshot") => {
            let sort = request.query("sort").unwrap_or("cpu");
            let limit = request
                .query("limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(DEFAULT_LIMIT)
                .min(MAX_LIMIT);
            web::json_response(stream, 200, &snapshot(system, sort, limit, show_all));
        }
        ("GET", "/api/mycom/info") => {
            web::json_response(stream, 200, &info(system, allow_edit, show_all))
        }
        ("POST", "/api/mycom/path") => reply(stream, path_request(allow_edit, &request.body)),
        ("POST", "/api/mycom/startup") => reply(stream, startup_request(allow_edit, &request.body)),
        _ => web::error_response(stream, 404, "not found"),
    }
}

/// An edit either returns the refreshed state or the HTTP status and message
/// the page should show.
type EditResult = Result<Value, (u16, String)>;

fn reply(stream: &mut TcpStream, result: EditResult) {
    match result {
        Ok(value) => web::json_response(stream, 200, &value),
        Err((status, message)) => web::error_response(stream, status, &message),
    }
}

fn field(body: &[u8], key: &str) -> Option<String> {
    web::body_json(body)?.get(key)?.as_str().map(str::to_string)
}

/// Numeric JSON field (`index`, `to`). Browsers send these as numbers, but
/// accepting a numeric string keeps hand-written requests working.
fn number(body: &[u8], key: &str) -> Option<usize> {
    let value = web::body_json(body)?.get(key)?.clone();
    value
        .as_u64()
        .map(|n| n as usize)
        .or_else(|| value.as_str()?.parse::<usize>().ok())
}

/// `usrpath` / `syspath` edits: gated behind `--allow-edit` *and* an elevated
/// shell, because both levels live in stores a normal process cannot write.
fn path_request(allow_edit: bool, body: &[u8]) -> EditResult {
    if !allow_edit {
        return Err((403, t!("cmd.serve.mycom_edit_disabled")));
    }
    if !path_env::is_privileged() {
        return Err((403, t!("cmd.serve.mycom_edit_needs_admin")));
    }
    let level = field(body, "level").unwrap_or_default().to_lowercase();
    let user = match level.as_str() {
        "user" => true,
        "system" => false,
        _ => return Err((400, t!("cmd.serve.mycom_bad_level", level))),
    };
    let action = field(body, "action").unwrap_or_default().to_lowercase();
    if !matches!(action.as_str(), "add" | "remove" | "move") {
        return Err((400, t!("cmd.serve.mycom_unknown_action", action)));
    }
    let value = field(body, "value").unwrap_or_default();
    if action == "add" {
        if value.trim().is_empty() {
            return Err((400, t!("cmd.serve.mycom_path_entry_required")));
        }
        if value.chars().count() > 1024 || value.contains(['\n', '\r']) {
            return Err((400, t!("cmd.serve.mycom_path_entry_invalid")));
        }
    }
    let (index, target) = if action == "move" {
        match (number(body, "index"), number(body, "to")) {
            (Some(index), Some(target)) => (index, target),
            _ => return Err((400, t!("cmd.serve.mycom_path_index_required"))),
        }
    } else {
        (number(body, "index").unwrap_or(0), 0)
    };
    match path_env::edit_entries(user, &action, &value, index, target) {
        Ok(entries) => Ok(json!({ "ok": true, "level": level, "entries": entries })),
        Err(e) => Err((400, e.to_string())),
    }
}

/// Startup edits only need `--allow-edit`: `HKCU` needs no elevation and the
/// per-machine key already asks for one inside `autoup`.
fn startup_request(allow_edit: bool, body: &[u8]) -> EditResult {
    if !allow_edit {
        return Err((403, t!("cmd.serve.mycom_edit_disabled")));
    }
    if !cfg!(windows) {
        return Err((400, t!("autoup.windows_only")));
    }
    let action = field(body, "action").unwrap_or_default().to_lowercase();
    if !matches!(action.as_str(), "add" | "remove" | "disable" | "enable") {
        return Err((400, t!("cmd.serve.mycom_unknown_action", action)));
    }
    let name = field(body, "name").unwrap_or_default();
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 128 || name.contains(['\n', '\r']) {
        return Err((400, t!("cmd.serve.mycom_startup_name_required")));
    }
    let command = field(body, "command").unwrap_or_default();
    if command.chars().count() > 2048 || command.contains(['\n', '\r']) {
        return Err((400, t!("cmd.serve.mycom_startup_command_invalid")));
    }
    match autoup::edit_startup(&action, name, &command) {
        Ok(()) => Ok(json!({ "ok": true, "entries": startup_entries_json() })),
        Err(e) => Err((400, e.to_string())),
    }
}

/// Live resource usage plus the process table, refreshed on every poll.
fn snapshot(system: &Arc<Mutex<System>>, sort: &str, limit: usize, show_all: bool) -> Value {
    let mut sys = lock(system);
    sys.refresh_all();

    let cores: Vec<Value> = sys
        .cpus()
        .iter()
        .map(|cpu| json!(round1(cpu.cpu_usage())))
        .collect();
    let threads = if cores.is_empty() {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0)
    } else {
        cores.len()
    };
    let physical = sys
        .physical_core_count()
        .filter(|n| *n > 0)
        .unwrap_or(threads);
    let brand = sys
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .unwrap_or_default();

    let mut processes: Vec<Value> = sys
        .processes()
        .values()
        .map(|process| {
            json!({
                "pid": process.pid().as_u32(),
                "name": process.name().to_string_lossy(),
                "cpu": round1(process.cpu_usage()),
                "mem": process.memory(),
            })
        })
        .collect();
    let by_cpu = !sort.eq_ignore_ascii_case("mem") && !sort.eq_ignore_ascii_case("memory");
    processes.sort_by(|a, b| {
        let key = if by_cpu { "cpu" } else { "mem" };
        let av = a[key].as_f64().unwrap_or(0.0);
        let bv = b[key].as_f64().unwrap_or(0.0);
        bv.partial_cmp(&av).unwrap_or(std::cmp::Ordering::Equal)
    });
    processes.truncate(limit);
    let cpu_usage = round1(sys.global_cpu_usage());
    let mem = usage_json(sys.used_memory(), sys.total_memory());
    let swap = usage_json(sys.used_swap(), sys.total_swap());
    drop(sys);

    let mut report = json!({
        "cpu": {
            "usage": cpu_usage,
            "cores": physical,
            "threads": threads,
            "brand": brand,
            "per_core": cores,
        },
        "mem": mem,
        "swap": swap,
        "disks": disk_rows(),
        "uptime": System::uptime(),
        "load": load_json(),
        "processes": processes,
    });
    // `--all`: utilization only, polled cheaply through `nvidia-smi`, so the
    // dashboard can refresh the GPU bars like the CPU threads. The adapter list
    // itself stays one-shot in `info` because enumerating it is slow.
    if show_all {
        report["gpu_usage"] = json!(crate::utils::gpu::gpu_usage_rows()
            .into_iter()
            .map(|(name, usage)| json!({ "name": name, "usage": usage }))
            .collect::<Vec<_>>());
    }
    report
}

fn usage_json(used: u64, total: u64) -> Value {
    json!({
        "used": used,
        "total": total,
        "percent": if total == 0 { 0.0 } else { round1(used as f32 / total as f32 * 100.0) },
    })
}

fn disk_rows() -> Value {
    let disks = Disks::new_with_refreshed_list();
    let mut rows: Vec<Value> = disks
        .iter()
        .map(|disk| {
            let total = disk.total_space();
            let used = total.saturating_sub(disk.available_space());
            json!({
                "mount": disk.mount_point().to_string_lossy(),
                "name": disk.name().to_string_lossy(),
                "fs": disk.file_system().to_string_lossy(),
                "total": total,
                "used": used,
                "percent": if total == 0 { 0.0 } else { round1(used as f32 / total as f32 * 100.0) },
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        let am = a["mount"].as_str().unwrap_or_default();
        let bm = b["mount"].as_str().unwrap_or_default();
        am.cmp(bm)
    });
    Value::Array(rows)
}

fn load_json() -> Value {
    #[cfg(unix)]
    {
        let load = System::load_average();
        json!([
            round1(load.one as f32),
            round1(load.five as f32),
            round1(load.fifteen as f32)
        ])
    }
    #[cfg(not(unix))]
    {
        Value::Null
    }
}

/// One-shot panels: `spec`, `showenv`, `usrpath`, `syspath`, `autoup`,
/// `uptimi` and the current OS user.
fn info(system: &Arc<Mutex<System>>, allow_edit: bool, show_all: bool) -> Value {
    let (brand, cores, threads, ram, arch) = {
        let sys = lock(system);
        let brand = sys
            .cpus()
            .first()
            .map(|cpu| cpu.brand().trim().to_string())
            .unwrap_or_default();
        let threads = sys.cpus().len();
        let cores = sys
            .physical_core_count()
            .filter(|n| *n > 0)
            .unwrap_or(threads);
        (
            brand,
            cores,
            threads,
            sys.total_memory(),
            System::cpu_arch(),
        )
    };

    // `--all` adds the hardware extras (GPU list + Wi-Fi summary) that are
    // skipped by default because probing them can be slow on some systems.
    let wifi = if show_all {
        match crate::utils::wifi::wifi_info() {
            Some(w) => json!({
                "ssid": w.ssid,
                "state": w.state,
                "signal": w.signal,
                "rx_kbps": w.rx_kbps,
                "tx_kbps": w.tx_kbps,
                "summary": w.summary(),
            }),
            None => Value::Null,
        }
    } else {
        Value::Null
    };

    json!({
        "all": show_all,
        "wifi": wifi,
        "spec": {
            "host": System::host_name().unwrap_or_default(),
            "os": System::name().unwrap_or_default(),
            "os_version": System::os_version().unwrap_or_default(),
            "long_os": System::long_os_version().unwrap_or_default(),
            "kernel": System::kernel_version().unwrap_or_default(),
            "arch": arch,
            "system_type": crate::shell::commands::builtin::spec::system_type(),
            "system_sku": crate::shell::commands::builtin::spec::system_sku()
                .unwrap_or_default(),
            "cpu": brand,
            "cores": cores,
            "threads": threads,
            "memory": ram,
            // `--all` adapters carry the utilization percent when the driver
            // exposes it; the dashboard draws them as per-GPU bars.
            "gpus": if show_all {
                crate::utils::gpu::gpu_adapters()
                    .into_iter()
                    .map(|gpu| json!({ "name": gpu.name, "usage": gpu.usage }))
                    .collect::<Vec<_>>()
            } else {
                Vec::<Value>::new()
            },
            "disks": disk_rows(),
        },
        "user": {
            "name": os_user(),
            "home": os_home(),
            "shell": std::env::var("SHELL").unwrap_or_default(),
        },
        "uptime": System::uptime(),
        "load": load_json(),
        "env": env_panel(),
        "usrpath": path_entries(true),
        "syspath": path_entries(false),
        "autoup": autoup_panel(),
        "editable": {
            "allow_edit": allow_edit,
            "privileged": path_env::is_privileged(),
            "paths": allow_edit && path_env::is_privileged(),
            "startup": allow_edit && cfg!(windows),
        },
    })
}

fn os_user() -> String {
    ["USERNAME", "USER", "LOGNAME"]
        .iter()
        .find_map(|key| std::env::var(key).ok().filter(|v| !v.trim().is_empty()))
        .unwrap_or_default()
}

fn os_home() -> String {
    ["USERPROFILE", "HOME"]
        .iter()
        .find_map(|key| std::env::var(key).ok().filter(|v| !v.trim().is_empty()))
        .unwrap_or_default()
}

fn path_entries(user: bool) -> Value {
    match path_env::read_entries(user) {
        Some(entries) => json!(entries),
        None => Value::Null,
    }
}

/// `showenv` equivalent: venv, `PATH`, NTC-managed variables and the process
/// environment.
fn env_panel() -> Value {
    let separator = if cfg!(windows) { ';' } else { ':' };
    let path: Vec<String> = std::env::var("PATH")
        .unwrap_or_default()
        .split(separator)
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_string)
        .collect();

    let (global_env, local_env) = Config::get_env_by_source();
    let mut environment: Vec<(String, String)> = std::env::vars().collect();
    environment.sort_by(|a, b| a.0.cmp(&b.0));
    let all: Map<String, Value> = environment
        .into_iter()
        .map(|(name, value)| (name, json!(value)))
        .collect();

    json!({
        "venv": std::env::var("VIRTUAL_ENV").unwrap_or_default(),
        "path": path,
        "ntc_global": sorted_map(global_env),
        "ntc_local": sorted_map(local_env),
        "all": all,
    })
}

fn sorted_map(map: std::collections::HashMap<String, String>) -> Value {
    let mut entries: Vec<(String, String)> = map.into_iter().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = Map::new();
    for (name, value) in entries {
        out.insert(name, json!(value));
    }
    Value::Object(out)
}

fn autoup_panel() -> Value {
    json!({
        "supported": cfg!(windows),
        "entries": startup_entries_json(),
    })
}

fn startup_entries_json() -> Value {
    #[cfg(windows)]
    {
        let entries: Vec<Value> = autoup::startup_entries()
            .into_iter()
            .map(|entry| {
                json!({
                    "name": entry.name,
                    "command": entry.command,
                    "source": entry.source,
                    "disabled": entry.disabled,
                })
            })
            .collect();
        Value::Array(entries)
    }
    #[cfg(not(windows))]
    {
        Value::Array(Vec::new())
    }
}

/// One decimal place, widened to `f64` so JSON shows `1.7` rather than the
/// exact binary value of the `f32`.
fn round1(value: f32) -> f64 {
    ((value as f64) * 10.0).round() / 10.0
}

fn print_mycom_help() {
    println!("{}", t!("cmd.serve.mycom_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.mycom_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!("  {}", t!("cmd.serve.mycom_help_port"));
    println!("  {}", t!("cmd.serve.mycom_help_bind"));
    println!("  {}", t!("cmd.serve.mycom_help_allow_edit"));
    println!("  {}", t!("cmd.serve.mycom_help_all"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.mycom_example"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_is_the_mycom_dashboard() {
        assert!(PAGE.contains("ntc mycom"));
        assert!(PAGE.contains("/api/mycom/snapshot"));
        assert!(PAGE.contains("/api/mycom/info"));
        assert!(!PAGE.contains("<script src="));
    }

    #[test]
    fn snapshot_reports_resources_and_processes() {
        let system = Arc::new(Mutex::new(baseline_system()));
        let value = snapshot(&system, "cpu", 5, false);
        assert!(value["cpu"]["threads"].as_u64().unwrap_or(0) > 0);
        assert!(value["mem"]["total"].as_u64().unwrap_or(0) > 0);
        assert!(!value["cpu"]["per_core"]
            .as_array()
            .expect("per_core")
            .is_empty());
        let processes = value["processes"].as_array().expect("processes");
        assert!(processes.len() <= 5);
        assert!(processes.iter().all(|p| p["pid"].as_u64().is_some()));
    }

    #[test]
    fn snapshot_sorts_by_memory_when_asked() {
        let system = Arc::new(Mutex::new(baseline_system()));
        let value = snapshot(&system, "mem", 5, false);
        let processes = value["processes"].as_array().expect("processes");
        let mems: Vec<f64> = processes
            .iter()
            .map(|p| p["mem"].as_f64().unwrap_or(0.0))
            .collect();
        assert!(
            mems.windows(2).all(|pair| pair[0] >= pair[1]),
            "got {:?}",
            mems
        );
    }

    #[test]
    fn info_lists_spec_and_environment_panels() {
        let system = Arc::new(Mutex::new(baseline_system()));
        let value = info(&system, false, false);
        assert!(value["spec"]["threads"].as_u64().unwrap_or(0) > 0);
        // GPU probing only happens with --all, so the default payload is empty
        // and carries no Wi-Fi block.
        assert_eq!(value["all"], false);
        assert!(value["wifi"].is_null());
        assert_eq!(value["spec"]["gpus"].as_array().unwrap().len(), 0);
        assert!(value["spec"]["disks"].as_array().is_some());
        assert!(value["spec"]["system_type"]
            .as_str()
            .is_some_and(|s| !s.is_empty()));
        assert!(value["spec"]["system_sku"].is_string());
        assert!(value["env"]["all"].is_object());
        assert!(value["autoup"].get("supported").is_some());
        assert!(value["uptime"].as_u64().is_some());
        assert_eq!(value["editable"]["paths"], false);
    }

    #[test]
    fn info_all_enables_hardware_extras() {
        let system = Arc::new(Mutex::new(baseline_system()));
        let value = info(&system, false, true);
        assert_eq!(value["all"], true);
        assert!(value["spec"]["gpus"].as_array().is_some());
        // Wi-Fi is optional hardware: either a summary object or null.
        assert!(value["wifi"].is_object() || value["wifi"].is_null());
    }

    #[test]
    fn numeric_fields_accept_numbers_and_strings() {
        let body = br#"{"index":3,"to":"1"}"#;
        assert_eq!(number(body, "index"), Some(3));
        assert_eq!(number(body, "to"), Some(1));
        assert_eq!(number(body, "missing"), None);
    }

    #[test]
    fn edits_are_refused_without_allow_edit() {
        let body = br#"{"level":"user","action":"add","value":"/opt/bin"}"#;
        let (status, _) = path_request(false, body).expect_err("locked");
        assert_eq!(status, 403);
        let (status, _) =
            startup_request(false, br#"{"action":"disable","name":"x"}"#).expect_err("locked");
        assert_eq!(status, 403);
    }

    /// Only bodies that are rejected by validation or by the elevation gate are
    /// exercised here: a valid edit would rewrite the real PATH store when the
    /// test suite happens to run as root.
    #[test]
    fn edit_requests_validate_their_shape() {
        let bodies: [&[u8]; 4] = [
            br#"{"level":"nope","action":"add","value":"/opt/bin"}"#,
            br#"{"level":"user","action":"nope"}"#,
            br#"{"level":"user","action":"add","value":"  "}"#,
            br#"{"level":"user","action":"move","index":0}"#,
        ];
        for body in bodies {
            let (status, _) = path_request(true, body).expect_err("rejected");
            assert!(status == 400 || status == 403, "got {}", status);
        }
        let (status, _) = startup_request(true, br#"{"action":"add","name":"","command":"x"}"#)
            .expect_err("rejected");
        assert!(status == 400 || status == 403, "got {}", status);
    }
}
