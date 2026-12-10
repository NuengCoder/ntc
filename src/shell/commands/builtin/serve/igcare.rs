//! `serve igcare` — browser editor for the ignore/care lists.
//!
//! Shows the global `config.toml` store and the local `ntconfig.toml` store
//! side by side, one list at a time (ignored / cared / extra-supported, for
//! directories, extensions and files). Read-only by default: writes need
//! `--allow-edit` *and* a loopback bind, because either store is a file on
//! this machine that every later `view`, `scan` and search run reads.
//!
//! The writes go through `Config::add_igcare_entry` / `remove_igcare_entry`,
//! which apply the same conflict rules as `ignore` and `care` (an ignore drops
//! the name from the cared list in the same store, caring does the opposite).

use super::share::public_base_url;
use super::web;
use crate::config::{Config, ConfigScope, IgcareList, IgcareSets, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_warning};
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::net::http::respond;
use crate::shell::commands::support::net::tokenize;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const PAGE: &str = include_str!("assets/igcare_web.html");

/// Longest value the browser may submit. Directory and file names are short;
/// the cap only stops a hand-written request from filling the config file.
const MAX_VALUE: usize = 256;

/// Largest `.ntc.igcare` upload the page may send: the document is a handful
/// of TOML arrays, so anything bigger is a mistake or an abuse attempt.
const MAX_IMPORT: usize = 256 * 1024;

pub(crate) fn cmd_serve_igcare(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_igcare_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Igcare);
    let mut bind = Config::global_get_serve_bind(ServeService::Igcare);
    let mut allow_edit = false;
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
            other => anyhow::bail!("{}", t!("cmd.serve.unknown_option", other)),
        }
        i += 1;
    }

    // Writes are loopback-only: a shared instance would let anyone on the
    // network rewrite what every later scan of this machine ignores.
    let writable = allow_edit && web::is_loopback(&bind);
    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&t!(
        "cmd.serve.igcare_serving",
        public_base_url(&bind, port)
    ));
    if allow_edit && !writable {
        print_warning(&t!("cmd.serve.igcare_loopback_warning"));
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
        ("GET", "/api/igcare/info") => web::json_response(stream, 200, &info(writable)),
        ("POST", "/api/igcare/edit") => reply(stream, edit_request(writable, &request.body)),
        // Exporting only renders what the page already shows, so it stays
        // available on a read-only instance.
        ("POST", "/api/igcare/export") => reply(stream, export_request(&request.body)),
        ("POST", "/api/igcare/import") => reply(stream, import_request(writable, &request.body)),
        _ => web::error_response(stream, 404, "not found"),
    }
}

/// An edit returns the refreshed stores, or the HTTP status and message the
/// page should show.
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

/// Both stores with every list, sorted. The page renders one list at a time
/// from this payload.
fn info(writable: bool) -> Value {
    let local_path = Config::get_local_config_path();
    json!({
        "ok": true,
        "writable": writable,
        "global": {
            "path": Config::global_config_path().map(|p| p.display().to_string()),
            "lists": lists_json(&Config::global_igcare_sets()),
        },
        "local": {
            "path": local_path.map(|p| p.display().to_string()),
            "lists": lists_json(&Config::local_igcare_sets()),
        },
    })
}

fn lists_json(sets: &IgcareSets) -> Value {
    json!({
        "ignored_dirs": sorted(&sets.ignored_directory_names),
        "ignored_exts": sorted(&sets.ignored_extensions),
        "ignored_files": sorted(&sets.ignored_files),
        "cared_dirs": sorted(&sets.cared_directory_names),
        "cared_exts": sorted(&sets.cared_extensions),
        "cared_files": sorted(&sets.cared_files),
        "supported_exts": sorted(&sets.extra_supported_extensions),
        "supported_files": sorted(&sets.extra_supported_files),
    })
}

fn sorted(values: &HashSet<String>) -> Vec<String> {
    let mut out: Vec<String> = values.iter().cloned().collect();
    out.sort();
    out
}

/// `add` / `remove` one value in one list of one store.
fn edit_request(writable: bool, body: &[u8]) -> EditResult {
    if !writable {
        return Err((403, t!("cmd.serve.igcare_edit_disabled")));
    }
    let store = field(body, "store").unwrap_or_default().to_lowercase();
    let scope = match store.as_str() {
        "global" => ConfigScope::Global,
        // `Auto` is the local store when the current directory has one; the
        // check below refuses the request when it does not.
        "local" => ConfigScope::Auto,
        _ => return Err((400, t!("cmd.serve.igcare_unknown_store", store))),
    };
    let list_name = field(body, "list").unwrap_or_default();
    let Some(list) = IgcareList::parse(&list_name) else {
        return Err((400, t!("cmd.serve.igcare_unknown_list", list_name)));
    };
    let action = field(body, "action").unwrap_or_default().to_lowercase();
    if !matches!(action.as_str(), "add" | "remove") {
        return Err((400, t!("cmd.serve.igcare_unknown_action", action)));
    }
    let value = field(body, "value").unwrap_or_default();
    let value = value.trim();
    if value.is_empty() {
        return Err((400, t!("cmd.serve.igcare_value_required")));
    }
    if value.chars().count() > MAX_VALUE || value.contains(['\n', '\r']) {
        return Err((400, t!("cmd.serve.igcare_value_invalid", MAX_VALUE)));
    }
    if scope.is_local() && Config::get_local_config_path().is_none() {
        return Err((400, t!("cmd.serve.igcare_no_local_config")));
    }
    let outcome = if action == "add" {
        Config::add_igcare_entry(list, value, scope)
    } else {
        Config::remove_igcare_entry(list, value, scope)
    };
    match outcome {
        Ok(()) => {
            Config::reload_global();
            Ok(json!({ "ok": true, "info": info(writable) }))
        }
        Err(e) => Err((400, e.to_string())),
    }
}

/// Download one store as a `.ntc.igcare` document, or `combined` for the
/// effective global + local view `igcare export --all` writes.
fn export_request(body: &[u8]) -> EditResult {
    let kind = field(body, "store").unwrap_or_default().to_lowercase();
    let sets = match kind.as_str() {
        "global" => Config::global_igcare_sets(),
        "local" => Config::local_igcare_sets(),
        "combined" => IgcareSets::from_effective(&Config::effective_igcare()),
        _ => return Err((400, t!("cmd.serve.igcare_unknown_store", kind))),
    };
    let entries = sets.ignored_directory_names.len()
        + sets.ignored_extensions.len()
        + sets.ignored_files.len()
        + sets.cared_directory_names.len()
        + sets.cared_extensions.len()
        + sets.cared_files.len()
        + sets.extra_supported_extensions.len()
        + sets.extra_supported_files.len();
    Ok(json!({
        "ok": true,
        "filename": format!("ntc-igcare-{}.ntc.igcare", kind),
        "content": sets.to_export_toml(),
        "entries": entries,
    }))
}

/// Apply an uploaded `.ntc.igcare` document to one store, through the same
/// parser `igcare import` uses.
fn import_request(writable: bool, body: &[u8]) -> EditResult {
    if !writable {
        return Err((403, t!("cmd.serve.igcare_edit_disabled")));
    }
    let store = field(body, "store").unwrap_or_default().to_lowercase();
    let scope = match store.as_str() {
        "global" => ConfigScope::Global,
        "local" => ConfigScope::Auto,
        _ => return Err((400, t!("cmd.serve.igcare_unknown_store", store))),
    };
    let content = field(body, "content").unwrap_or_default();
    if content.trim().is_empty() {
        return Err((400, t!("cmd.serve.igcare_import_empty")));
    }
    if content.len() > MAX_IMPORT {
        return Err((
            400,
            t!("cmd.serve.igcare_import_too_large", MAX_IMPORT / 1024),
        ));
    }
    if scope.is_local() && Config::get_local_config_path().is_none() {
        return Err((400, t!("cmd.serve.igcare_no_local_config")));
    }
    match Config::import_igcare_content(&content, scope) {
        Ok(total) => {
            Config::reload_global();
            Ok(json!({ "ok": true, "imported": total, "info": info(writable) }))
        }
        Err(e) => Err((400, t!("cmd.serve.igcare_import_failed", e.to_string()))),
    }
}

fn print_igcare_help() {
    println!("{}", t!("cmd.serve.igcare_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.igcare_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!(
        "  {}",
        t!(
            "cmd.serve.igcare_help_port",
            Config::global_get_serve_port(ServeService::Igcare)
        )
    );
    println!(
        "  {}",
        t!(
            "cmd.serve.igcare_help_bind",
            Config::global_get_serve_bind(ServeService::Igcare)
        )
    );
    println!("  {}", t!("cmd.serve.igcare_help_allow_edit"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.igcare_example"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_is_the_igcare_ui() {
        assert!(PAGE.contains("ntc igcare"));
        assert!(PAGE.contains("/api/igcare/info"));
        assert!(PAGE.contains("/api/igcare/edit"));
        assert!(!PAGE.contains("<script src="));
    }

    /// Every list the API sends must have a nav entry and a heading in the
    /// page, otherwise a store could hold values the UI never shows.
    #[test]
    fn page_names_every_list() {
        for list in [
            "ignored_dirs",
            "ignored_exts",
            "ignored_files",
            "cared_dirs",
            "cared_exts",
            "cared_files",
            "supported_exts",
            "supported_files",
        ] {
            assert!(
                PAGE.contains(&format!("\"{}\"", list)),
                "page does not handle {}",
                list
            );
        }
    }

    fn sets() -> IgcareSets {
        let mut sets = IgcareSets::default();
        sets.ignored_directory_names.insert("build".into());
        sets.ignored_directory_names.insert("dist".into());
        sets.cared_extensions.insert("log".into());
        sets
    }

    #[test]
    fn lists_json_sorts_and_names_every_list() {
        let value = lists_json(&sets());
        assert_eq!(value["ignored_dirs"], json!(["build", "dist"]));
        assert_eq!(value["cared_exts"], json!(["log"]));
        for key in [
            "ignored_exts",
            "ignored_files",
            "cared_dirs",
            "cared_files",
            "supported_exts",
            "supported_files",
        ] {
            assert!(value[key].is_array(), "{} missing", key);
        }
    }

    /// The download must be a document `igcare import` can read back: same
    /// field names, one TOML array each.
    #[test]
    fn export_round_trips_as_toml() {
        let text = sets().to_export_toml();
        let parsed: toml::Value = toml::from_str(&text).expect("valid TOML");
        let table = parsed.as_table().expect("table");
        for key in [
            "ignored_directory_names",
            "ignored_extensions",
            "extra_supported_extensions",
            "ignored_files",
            "extra_supported_files",
            "cared_directory_names",
            "cared_extensions",
            "cared_files",
        ] {
            assert!(table[key].is_array(), "{} missing from export", key);
        }
        let dirs = table["ignored_directory_names"].as_array().expect("array");
        assert_eq!(dirs.len(), 2);
    }

    #[test]
    fn export_answers_each_store_and_rejects_unknown_ones() {
        for kind in ["global", "local", "combined"] {
            let body = format!(r#"{{"store":"{}"}}"#, kind);
            let value = export_request(body.as_bytes()).expect("export");
            assert!(value["content"]
                .as_str()
                .expect("content")
                .contains("ignored_files"));
            assert!(value["filename"]
                .as_str()
                .expect("filename")
                .starts_with("ntc-igcare-"));
        }
        match export_request(br#"{"store":"nope"}"#) {
            Err((400, _)) => {}
            other => panic!("expected a 400, got {:?}", other.map(|v| v.to_string())),
        }
    }

    #[test]
    fn import_validates_before_touching_a_store() {
        let cases = [
            (r#"{"store":"global","content":"   "}"#, 400),
            (r#"{"store":"nope","content":"x"}"#, 400),
            // Invalid TOML fails in the parser, before any write.
            (r#"{"store":"global","content":"not toml ="}"#, 400),
        ];
        for (body, expected) in cases {
            match import_request(true, body.as_bytes()) {
                Err((status, _)) => assert_eq!(status, expected, "body: {}", body),
                Ok(_) => panic!("accepted {}", body),
            }
        }
        match import_request(false, br#"{"store":"global","content":"x"}"#) {
            Err((403, _)) => {}
            other => panic!("expected a 403, got {:?}", other.map(|v| v.to_string())),
        }
    }

    #[test]
    fn edits_are_refused_without_allow_edit() {
        let body = br#"{"store":"global","list":"ignored_dirs","action":"add","value":"tmp"}"#;
        match edit_request(false, body) {
            Err((403, _)) => {}
            other => panic!("expected a 403, got {:?}", other.map(|v| v.to_string())),
        }
    }

    #[test]
    fn edits_validate_store_list_and_value() {
        let cases = [
            (
                r#"{"store":"elsewhere","list":"ignored_dirs","action":"add","value":"x"}"#,
                400,
            ),
            (
                r#"{"store":"global","list":"nope","action":"add","value":"x"}"#,
                400,
            ),
            (
                r#"{"store":"global","list":"ignored_dirs","action":"flip","value":"x"}"#,
                400,
            ),
            (
                r#"{"store":"global","list":"ignored_dirs","action":"add","value":"   "}"#,
                400,
            ),
        ];
        for (body, expected) in cases {
            match edit_request(true, body.as_bytes()) {
                Err((status, _)) => assert_eq!(status, expected, "body: {}", body),
                Ok(_) => panic!("accepted {}", body),
            }
        }
    }
}
