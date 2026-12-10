//! `serve ral` — browser editor and previewer for run aliases.
//!
//! Reads are always available. Writes (create, update, delete, rename, import)
//! are enabled on loopback binds only; a non-loopback `--bind` keeps every
//! mutation endpoint refused so an exposed inspector never becomes an
//! unauthenticated config editor.

use super::share::public_base_url;
use super::web;
use crate::config::{validate_alias_name, Config, ConfigScope, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_warning};
use crate::shell::alias::{
    find_invalid_array_sep, named_refs_in_groups, parse_hint_spec, serialize_hint_spec,
    split_hint_annotations, substitute_params_ral, ParamHint, ParamHintKind, ParamSelectKind,
};
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::net::http::respond;
use crate::shell::commands::support::net::tokenize;
use crate::shell::hinter::ALIAS_GENERATION;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

const PAGE: &str = include_str!("assets/ral_web.html");

/// Serializes read-modify-write sequences (a save touches the alias map, the
/// hint map and possibly both names). The config helpers each take their own
/// lock; this outer lock keeps two browser tabs from interleaving a rename.
static WRITE_LOCK: Mutex<()> = Mutex::new(());

fn write_lock() -> MutexGuard<'static, ()> {
    WRITE_LOCK
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

pub(crate) fn cmd_serve_ral(args: &str, nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_ral_help();
        return Ok(false);
    }
    let _cwd = nav.current_path().to_path_buf();

    let mut port = Config::global_get_serve_port(ServeService::Ral);
    let mut bind = Config::global_get_serve_bind(ServeService::Ral);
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
            other => anyhow::bail!("{}", t!("cmd.serve.unknown_option", other)),
        }
        i += 1;
    }

    let writable = web::is_loopback(&bind);
    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&t!("cmd.serve.ral_serving", public_base_url(&bind, port)));
    if !writable {
        print_warning(&t!("cmd.serve.ral_read_only_warning"));
    }

    let shutdown = Arc::new(AtomicBool::new(false));
    crate::shell::commands::init_ctrlc_handler();
    crate::shell::commands::register_shutdown_flag(shutdown.clone());
    listener.set_nonblocking(true)?;
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                std::thread::spawn(move || handle(stream, writable));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            Err(e) => print_error(&format!("Accept: {}", e)),
        }
    }
    print_info(&t!("cmd.serve.stopped"));
    crate::shell::commands::unregister_shutdown_flag(&shutdown);
    crate::shell::commands::init_ctrlc_handler();
    Ok(false)
}

fn handle(mut stream: TcpStream, writable: bool) {
    let request = match web::read_request(&mut stream) {
        Ok(request) => request,
        Err(status) => {
            web::error_response(&mut stream, status, "invalid request");
            return;
        }
    };
    route(&mut stream, &request, writable);
}

fn route(stream: &mut TcpStream, request: &web::Request, writable: bool) {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            respond(stream, 200, "text/html; charset=utf-8", PAGE.as_bytes());
        }
        ("GET", "/api/ral/state") => web::json_response(stream, 200, &state(writable)),
        ("POST", "/api/ral/preview") => preview(stream, &request.body),
        ("GET", "/api/ral/export") => export_route(stream, request),
        ("POST", "/api/ral/save") => mutate(stream, writable, &request.body, save),
        ("POST", "/api/ral/delete") => mutate(stream, writable, &request.body, delete),
        ("POST", "/api/ral/rename") => mutate(stream, writable, &request.body, rename),
        ("POST", "/api/ral/import") => mutate(stream, writable, &request.body, import),
        _ => web::error_response(stream, 404, "not found"),
    }
}

/// Shared plumbing for the mutation endpoints: parse JSON, refuse writes when
/// the bind is not loopback, then map the handler's error to a status.
fn mutate(
    stream: &mut TcpStream,
    writable: bool,
    body: &[u8],
    handler: fn(&Value) -> std::result::Result<Value, (u16, String)>,
) {
    if !writable {
        web::error_response(
            stream,
            403,
            "writes are disabled on a non-loopback bind; restart serve ral on 127.0.0.1",
        );
        return;
    }
    let Some(value) = web::body_json(body) else {
        web::error_response(stream, 400, "invalid json");
        return;
    };
    match handler(&value) {
        Ok(value) => web::json_response(stream, 200, &value),
        Err((status, message)) => web::error_response(stream, status, &message),
    }
}

fn state(writable: bool) -> Value {
    let (global, local) = Config::get_run_aliases_by_source();
    let (global_hints, local_hints) = Config::get_run_alias_hints_by_source();
    let local_path = Config::get_local_config_path();
    let local_available = local_path.is_some();

    let mut aliases = Vec::new();
    push_scope(&mut aliases, "global", &global, &global_hints, Some(&local));
    push_scope(&mut aliases, "local", &local, &local_hints, None);

    let hint_lists: Map<String, Value> = Config::get_run_hint_lists_merged()
        .into_iter()
        .map(|(name, values)| (name, json!(values)))
        .collect();

    json!({
        "local_config": local_path.map(|p| p.display().to_string()),
        "local_available": local_available,
        "writable": writable,
        "aliases": aliases,
        "hint_lists": hint_lists,
        "hint_kinds": hint_kind_names(),
        "select_kinds": select_kind_names(),
    })
}

fn push_scope(
    out: &mut Vec<Value>,
    scope: &str,
    aliases: &HashMap<String, String>,
    hints: &HashMap<String, String>,
    shadowing: Option<&HashMap<String, String>>,
) {
    let mut names: Vec<&String> = aliases.keys().collect();
    names.sort();
    for name in names {
        let raw = hints.get(name).map(String::as_str).unwrap_or("");
        out.push(json!({
            "name": name,
            "command": aliases[name],
            "scope": scope,
            "shadowed": shadowing.is_some_and(|m| m.contains_key(name)),
            "hints_raw": raw,
            "params": params_json(raw),
        }));
    }
}

fn params_json(raw: &str) -> Value {
    Value::Array(
        parse_hint_spec(raw)
            .iter()
            .map(param_json)
            .collect::<Vec<_>>(),
    )
}

fn param_json(hint: &ParamHint) -> Value {
    json!({
        "name": hint.param,
        "array": hint.is_array,
        "separator": hint.array_sep.map(|c| c.to_string()),
        "kinds": hint.kinds.iter().map(hint_kind_json).collect::<Vec<_>>(),
        "selects": hint.selects.iter().map(select_kind_json).collect::<Vec<_>>(),
    })
}

fn hint_kind_json(kind: &ParamHintKind) -> Value {
    match kind {
        ParamHintKind::Tp => json!({ "kind": "tp" }),
        ParamHintKind::Ext(v) => json!({ "kind": "ext", "values": v }),
        ParamHintKind::ExtName(v) => json!({ "kind": "ext-name", "values": v }),
        ParamHintKind::Spf => json!({ "kind": "spf" }),
        ParamHintKind::File => json!({ "kind": "file" }),
        ParamHintKind::FileName => json!({ "kind": "file-name" }),
        ParamHintKind::Dir => json!({ "kind": "dir" }),
        ParamHintKind::Fd => json!({ "kind": "fd" }),
        ParamHintKind::All => json!({ "kind": "all" }),
        ParamHintKind::Values(v) => json!({ "kind": "values", "values": v }),
        ParamHintKind::Named(name) => json!({ "kind": "named", "name": name }),
        ParamHintKind::Table => json!({ "kind": "table" }),
        ParamHintKind::TableColName(name) => {
            json!({ "kind": "table-col-name", "name": name })
        }
    }
}

fn select_kind_json(kind: &ParamSelectKind) -> Value {
    match kind {
        ParamSelectKind::Tp => json!({ "kind": "tp" }),
        ParamSelectKind::Ext(v) => json!({ "kind": "ext", "values": v }),
        ParamSelectKind::ExtName(v) => json!({ "kind": "ext-name", "values": v }),
        ParamSelectKind::File => json!({ "kind": "file" }),
        ParamSelectKind::FileName => json!({ "kind": "file-name" }),
        ParamSelectKind::Dir => json!({ "kind": "dir" }),
        ParamSelectKind::Fd => json!({ "kind": "fd" }),
        ParamSelectKind::Values(v) => json!({ "kind": "values", "values": v }),
        ParamSelectKind::Named(name) => json!({ "kind": "named", "name": name }),
    }
}

fn hint_kind_names() -> Vec<&'static str> {
    vec![
        "tp",
        "ext",
        "ext-name",
        "spf",
        "file",
        "file-name",
        "dir",
        "fd",
        "all",
        "values",
        "named",
        "table",
        "table-col-name",
    ]
}

fn select_kind_names() -> Vec<&'static str> {
    vec![
        "tp",
        "ext",
        "ext-name",
        "file",
        "file-name",
        "dir",
        "fd",
        "values",
        "named",
    ]
}

fn preview(stream: &mut TcpStream, body: &[u8]) {
    let Some(value) = web::body_json(body) else {
        web::error_response(stream, 400, "invalid json");
        return;
    };
    let Some(command) = value.get("command").and_then(Value::as_str) else {
        web::error_response(stream, 400, "command is required");
        return;
    };
    let args: Vec<String> = value
        .get("args")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_default();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let expanded = substitute_params_ral(command, &refs);
    web::json_response(stream, 200, &json!({ "expanded": expanded }));
}

// ---- mutations -------------------------------------------------------------

fn field<'a>(value: &'a Value, key: &str) -> std::result::Result<&'a str, (u16, String)> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| (400, format!("{} is required", key)))
}

fn scope_of(value: &Value) -> std::result::Result<ConfigScope, (u16, String)> {
    let local_available = Config::get_local_config_path().is_some();
    match value
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or("global")
    {
        "global" => Ok(ConfigScope::Global),
        "local" if local_available => Ok(ConfigScope::Auto),
        "local" => Err((
            403,
            "no ntconfig.toml in the working directory; local aliases are unavailable".to_string(),
        )),
        other => Err((400, format!("unknown scope '{}'", other))),
    }
}

fn scope_name(scope: ConfigScope) -> &'static str {
    if scope.is_local() {
        "local"
    } else {
        "global"
    }
}

fn scoped_aliases(scope: ConfigScope) -> HashMap<String, String> {
    let (global, local) = Config::get_run_aliases_by_source();
    if scope.is_local() {
        local
    } else {
        global
    }
}

fn finish_write() {
    Config::reload_global();
    ALIAS_GENERATION.fetch_add(1, Ordering::Relaxed);
}

/// Create or update one alias. A rename is expressed by sending a different
/// `original_name`; the hint spec moves with it.
fn save(value: &Value) -> std::result::Result<Value, (u16, String)> {
    let _guard = write_lock();
    let scope = scope_of(value)?;
    let name = field(value, "name")?.to_lowercase();
    if !validate_alias_name(&name) {
        return Err((400, format!("invalid alias name '{}'", name)));
    }

    let command = field(value, "command")?.to_string();
    if let Some((display, _)) = find_invalid_array_sep(&command) {
        return Err((
            400,
            format!(
                "{} uses an unsupported array separator; use ${{x[,]}}",
                display
            ),
        ));
    }

    let hints_raw = value
        .get("hints_raw")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let (clean_command, hints) = if hints_raw.is_empty() {
        (command.clone(), Vec::new())
    } else {
        split_hint_annotations(&format!("{} {}", command.trim(), hints_raw))
            .map_err(|code| (400, format!("invalid hint spec: {}", code)))?
    };
    if !hints_raw.is_empty() && hints.is_empty() {
        return Err((400, "invalid hint spec".to_string()));
    }
    let lists = Config::get_run_hint_lists_merged();
    if let Some(missing) = named_refs_in_groups(&hints)
        .into_iter()
        .find(|n| !lists.contains_key(n))
    {
        return Err((400, format!("unknown hint list '{}'", missing)));
    }
    let spec = serialize_hint_spec(&hints);

    let existing = scoped_aliases(scope);
    let original = value
        .get("original_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    match original {
        Some(old) if old != name => {
            if !existing.contains_key(&old) {
                return Err((404, format!("alias '{}' not found", old)));
            }
            if existing.contains_key(&name) {
                return Err((409, format!("alias '{}' already exists", name)));
            }
            Config::add_run_alias(&name, &clean_command, scope)
                .map_err(|e| (500, e.to_string()))?;
            Config::rename_run_alias_hint(&old, &name, scope);
            Config::remove_run_alias(&old, scope).map_err(|e| (500, e.to_string()))?;
        }
        Some(old) => {
            if !existing.contains_key(&old) {
                return Err((404, format!("alias '{}' not found", old)));
            }
            Config::update_run_alias(&name, &clean_command, scope)
                .map_err(|e| (500, e.to_string()))?;
        }
        None => {
            if existing.contains_key(&name) {
                return Err((409, format!("alias '{}' already exists", name)));
            }
            Config::add_run_alias(&name, &clean_command, scope)
                .map_err(|e| (500, e.to_string()))?;
        }
    }

    if spec.is_empty() {
        Config::remove_run_alias_hint(&name, scope).map_err(|e| (500, e.to_string()))?;
    } else {
        Config::add_run_alias_hint(&name, &spec, scope).map_err(|e| (500, e.to_string()))?;
    }
    finish_write();

    Ok(json!({
        "ok": true,
        "name": name,
        "scope": scope_name(scope),
        "command": clean_command,
        "hints_raw": spec,
    }))
}

fn delete(value: &Value) -> std::result::Result<Value, (u16, String)> {
    let _guard = write_lock();
    let scope = scope_of(value)?;
    let name = field(value, "name")?.to_lowercase();
    if !scoped_aliases(scope).contains_key(&name) {
        return Err((404, format!("alias '{}' not found", name)));
    }
    Config::remove_run_alias(&name, scope).map_err(|e| (500, e.to_string()))?;
    Config::remove_run_alias_hint(&name, scope).map_err(|e| (500, e.to_string()))?;
    finish_write();
    Ok(json!({ "ok": true, "name": name, "scope": scope_name(scope) }))
}

fn rename(value: &Value) -> std::result::Result<Value, (u16, String)> {
    let _guard = write_lock();
    let scope = scope_of(value)?;
    let old = field(value, "name")?.to_lowercase();
    let new = field(value, "new_name")?.to_lowercase();
    if !validate_alias_name(&new) {
        return Err((400, format!("invalid alias name '{}'", new)));
    }
    let existing = scoped_aliases(scope);
    let Some(command) = existing.get(&old).cloned() else {
        return Err((404, format!("alias '{}' not found", old)));
    };
    if existing.contains_key(&new) {
        return Err((409, format!("alias '{}' already exists", new)));
    }
    Config::add_run_alias(&new, &command, scope).map_err(|e| (500, e.to_string()))?;
    Config::rename_run_alias_hint(&old, &new, scope);
    Config::remove_run_alias(&old, scope).map_err(|e| (500, e.to_string()))?;
    finish_write();
    Ok(json!({ "ok": true, "name": new, "scope": scope_name(scope) }))
}

fn import(value: &Value) -> std::result::Result<Value, (u16, String)> {
    let _guard = write_lock();
    let scope = scope_of(value)?;
    let body = value
        .get("toml")
        .and_then(Value::as_str)
        .ok_or_else(|| (400, "toml is required".to_string()))?;
    let parsed: toml::Value =
        toml::from_str(body).map_err(|e| (400, format!("invalid TOML: {}", e)))?;

    let aliases = parsed
        .get("run_aliases")
        .and_then(toml::Value::as_table)
        .cloned()
        .unwrap_or_default();
    for name in aliases.keys() {
        if !validate_alias_name(&name.to_lowercase()) {
            return Err((400, format!("invalid alias name '{}'", name)));
        }
    }

    let path = std::env::temp_dir().join(format!(
        "ntc-ral-import-{}-{}.ntc.ral",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::write(&path, body).map_err(|e| (500, e.to_string()))?;
    let result = Config::import_run_aliases_from_file(&path, scope);
    let _ = std::fs::remove_file(&path);
    result.map_err(|e| (400, format!("import failed: {}", e)))?;
    finish_write();
    Ok(json!({
        "ok": true,
        "scope": scope_name(scope),
        "imported": aliases.len(),
    }))
}

fn export_route(stream: &mut TcpStream, request: &web::Request) {
    let local_available = Config::get_local_config_path().is_some();
    let scope = match request.query("scope").unwrap_or("global") {
        "global" => ConfigScope::Global,
        "local" if local_available => ConfigScope::Auto,
        "local" => {
            web::error_response(stream, 403, "no ntconfig.toml in the working directory");
            return;
        }
        other => {
            web::error_response(stream, 400, &format!("unknown scope '{}'", other));
            return;
        }
    };
    let body = export(scope);
    respond(
        stream,
        200,
        "application/toml; charset=utf-8",
        body.as_bytes(),
    );
}

fn export(scope: ConfigScope) -> String {
    let (global_aliases, local_aliases) = Config::get_run_aliases_by_source();
    let (global_hints, local_hints) = Config::get_run_alias_hints_by_source();
    let (global_lists, local_lists) = Config::get_run_hint_lists_by_source();
    let (aliases, hints, lists) = if scope.is_local() {
        (local_aliases, local_hints, local_lists)
    } else {
        (global_aliases, global_hints, global_lists)
    };

    let mut content = String::from("# ntc run aliases export\n");
    content.push_str("# Import with: ral import <file>\n\n");
    content.push_str("[run_aliases]\n");
    let mut sorted: Vec<(&String, &String)> = aliases.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    for (name, cmd) in &sorted {
        content.push_str(&format!("{} = {:?}\n", name, cmd));
    }

    let mut hsorted: Vec<(&String, &String)> = hints
        .iter()
        .filter(|(name, _)| aliases.contains_key(*name))
        .collect();
    hsorted.sort_by(|a, b| a.0.cmp(b.0));
    if !hsorted.is_empty() {
        content.push_str("\n[run_alias_hints]\n");
        for (name, spec) in &hsorted {
            content.push_str(&format!("{} = {:?}\n", name, spec));
        }
    }

    let mut lsorted: Vec<(&String, &Vec<String>)> = lists.iter().collect();
    lsorted.sort_by(|a, b| a.0.cmp(b.0));
    if !lsorted.is_empty() {
        content.push_str("\n[run_hint_lists]\n");
        for (name, values) in &lsorted {
            content.push_str(&format!("{} = {:?}\n", name, values));
        }
    }
    content
}

fn print_ral_help() {
    println!("{}", t!("cmd.serve.ral_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.ral_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!("  {}", t!("cmd.serve.ral_help_port"));
    println!("  {}", t!("cmd.serve.ral_help_bind"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.ral_example"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::test_support::TempCwd;

    fn local_fixture() -> TempCwd {
        TempCwd::with_fixture(
            &[(
                "ntconfig.toml",
                "[run_aliases]\nlocal_alias = \"echo local\"\n",
            )],
            &[],
        )
    }

    #[test]
    fn page_is_the_alias_editor() {
        assert!(PAGE.contains("ntc ral"));
        assert!(PAGE.contains("/api/ral/state"));
        assert!(PAGE.contains("/api/ral/save"));
        assert!(PAGE.contains("/api/ral/import"));
        assert!(!PAGE.contains("<script src="));
    }

    #[test]
    fn state_lists_global_and_local_aliases() {
        let _cwd = local_fixture();
        let value = state(true);
        assert_eq!(value["local_available"], true);
        assert_eq!(value["writable"], true);
        let aliases = value["aliases"].as_array().expect("aliases");
        assert!(aliases
            .iter()
            .any(|a| a["name"] == "local_alias" && a["scope"] == "local"));
    }

    #[test]
    fn save_creates_updates_and_rejects_duplicates() {
        let _cwd = local_fixture();
        let created = save(&json!({
            "scope": "local",
            "name": "greet",
            "command": "echo ${x:-hi}",
            "hints_raw": "#x --hint-dir",
        }))
        .expect("create");
        assert_eq!(created["name"], "greet");

        let duplicate = save(&json!({
            "scope": "local",
            "name": "greet",
            "command": "echo no",
        }));
        assert_eq!(duplicate.unwrap_err().0, 409);

        let updated = save(&json!({
            "scope": "local",
            "original_name": "greet",
            "name": "greet",
            "command": "echo bye",
        }))
        .expect("update");
        assert_eq!(updated["command"], "echo bye");
        assert_eq!(updated["hints_raw"], "");
    }

    #[test]
    fn save_rename_moves_the_hint_spec_and_source_entry() {
        let _cwd = local_fixture();
        save(&json!({
            "scope": "local",
            "name": "old",
            "command": "echo ${x}",
            "hints_raw": "#x --select-dir",
        }))
        .expect("create");

        save(&json!({
            "scope": "local",
            "original_name": "old",
            "name": "new",
            "command": "echo ${x}",
            "hints_raw": "#x --select-dir",
        }))
        .expect("rename via save");

        let aliases = Config::get_local_run_aliases();
        assert!(!aliases.contains_key("old"));
        assert!(aliases.contains_key("new"));
        assert_eq!(
            Config::get_local_run_alias_hints()
                .get("new")
                .map(String::as_str),
            Some("#x --select-dir")
        );
    }

    #[test]
    fn rename_endpoint_updates_name_and_rejects_collisions() {
        let _cwd = local_fixture();
        save(&json!({"scope":"local","name":"alpha_ntc","command":"echo a"})).expect("create a");
        save(&json!({"scope":"local","name":"beta_ntc","command":"echo b"})).expect("create b");
        assert_eq!(
            rename(&json!({"scope":"local","name":"beta_ntc","new_name":"alpha_ntc"}))
                .unwrap_err()
                .0,
            409
        );
        rename(&json!({"scope":"local","name":"beta_ntc","new_name":"gamma_ntc"})).expect("rename");
        let aliases = Config::get_local_run_aliases();
        assert!(!aliases.contains_key("beta_ntc"));
        assert_eq!(aliases.get("gamma_ntc").map(String::as_str), Some("echo b"));
    }

    #[test]
    fn delete_removes_alias_and_hints() {
        let _cwd = local_fixture();
        save(&json!({
            "scope":"local","name":"gone","command":"echo ${x}","hints_raw":"#x --hint-dir"
        }))
        .expect("create");
        delete(&json!({"scope":"local","name":"gone"})).expect("delete");
        assert!(!Config::get_local_run_aliases().contains_key("gone"));
        assert!(!Config::get_local_run_alias_hints().contains_key("gone"));
        assert_eq!(
            delete(&json!({"scope":"local","name":"gone"}))
                .unwrap_err()
                .0,
            404
        );
    }

    #[test]
    fn save_validates_names_and_hint_lists() {
        let _cwd = local_fixture();
        assert_eq!(
            save(&json!({"scope":"local","name":"bad name","command":"echo"}))
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(
            save(&json!({
                "scope":"local","name":"ports","command":"echo ${p}","hints_raw":"#p --hint-n missing"
            }))
            .unwrap_err()
            .0,
            400
        );
    }

    #[test]
    fn export_contains_only_the_requested_scope() {
        let _cwd = local_fixture();
        save(&json!({"scope":"local","name":"mine","command":"echo ${x}","hints_raw":"#x --hint-all"}))
            .expect("create");
        let body = export(ConfigScope::Auto);
        assert!(body.contains("[run_aliases]"));
        assert!(body.contains("local_alias"));
        assert!(body.contains("mine"));
        assert!(body.contains("[run_alias_hints]"));
        assert!(body.contains("mine = \"#x --hint-all\""));
        let global = export(ConfigScope::Global);
        assert!(!global.contains("local_alias"));
    }

    #[test]
    fn import_merges_aliases_and_hints() {
        let _cwd = local_fixture();
        let result = import(&json!({
            "scope": "local",
            "toml": "[run_aliases]\nimported = \"echo hi\"\n\n[run_alias_hints]\nimported = \"#x --hint-dir\"\n"
        }))
        .expect("import");
        assert_eq!(result["imported"], 1);
        let aliases = Config::get_local_run_aliases();
        assert_eq!(aliases.get("imported").map(String::as_str), Some("echo hi"));
        assert_eq!(
            Config::get_local_run_alias_hints()
                .get("imported")
                .map(String::as_str),
            Some("#x --hint-dir")
        );
    }

    #[test]
    fn import_rejects_broken_toml_and_reserved_names() {
        let _cwd = local_fixture();
        assert_eq!(
            import(&json!({"scope":"local","toml":"not = [valid"}))
                .unwrap_err()
                .0,
            400
        );
        assert_eq!(
            import(&json!({"scope":"local","toml":"[run_aliases]\n\"bad name\" = \"echo\""}))
                .unwrap_err()
                .0,
            400
        );
    }

    #[test]
    fn preview_substitutes_arguments_without_running_anything() {
        let expanded = substitute_params_ral("echo ${x:-fallback}", &["value"]);
        assert_eq!(expanded, "echo value");
    }
}
