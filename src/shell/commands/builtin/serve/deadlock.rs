//! `serve deadlock` — browser front end for the encrypted password vault.
//!
//! The master password is never stored anywhere: the page keeps it in memory
//! for that tab only and sends it with every request, and the server re-derives
//! the key and decrypts the vault before answering. There is no session, no
//! cookie and no server-side cache, so closing the tab (or pressing **Lock**)
//! ends the unlock.
//!
//! The socket is loopback-only: `--bind` refuses anything else, because the
//! API carries the vault's secrets and its master password.
//!
//! Reads and writes both go through [`Vault`] from the `deadlock` engine, so
//! the browser and the terminal share one vault format, one Argon2id key
//! derivation and one set of name rules. The OS credential-store registration
//! and delete protection stay with the terminal shell — the browser never
//! touches the keychain.

use super::share::public_base_url;
use super::web;
use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info};
use crate::shell::commands::builtin::deadlock::deadlock::vault::{self, UnlockError, Vault};
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::net::http::respond;
use crate::shell::commands::support::net::tokenize;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const PAGE: &str = include_str!("assets/deadlock_web.html");

/// Longest secret the page may submit. Real passwords are short; the cap only
/// keeps a hand-written request from bloating the encrypted payload.
const MAX_SECRET: usize = 1024;

/// Pause before answering a wrong master password, so a scripted guesser
/// cannot use the reply time as a cheap oracle (the Argon2id work still
/// dominates, this only removes the early-exit shortcut).
const WRONG_MASTER_DELAY: Duration = Duration::from_millis(300);

pub(crate) fn cmd_serve_deadlock(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_deadlock_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Deadlock);
    let mut bind = Config::global_get_serve_bind(ServeService::Deadlock);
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

    check_bind(&bind).map_err(|message| anyhow::anyhow!("{}", message))?;
    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&t!(
        "cmd.serve.deadlock_serving",
        public_base_url(&bind, port)
    ));

    let shutdown = Arc::new(AtomicBool::new(false));
    crate::shell::commands::init_ctrlc_handler();
    crate::shell::commands::register_shutdown_flag(shutdown.clone());
    listener.set_nonblocking(true)?;
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                std::thread::spawn(move || handle(stream));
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

/// The vault API may only be reachable from this machine.
fn check_bind(bind: &str) -> std::result::Result<(), String> {
    if web::is_loopback(bind) {
        Ok(())
    } else {
        Err(t!("cmd.serve.deadlock_loopback_only"))
    }
}

fn handle(mut stream: TcpStream) {
    let request = match web::read_request(&mut stream) {
        Ok(request) => request,
        Err(status) => {
            web::error_response(&mut stream, status, "invalid request");
            return;
        }
    };
    route(&mut stream, &request);
}

fn route(stream: &mut TcpStream, request: &web::Request) {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            respond(stream, 200, "text/html; charset=utf-8", PAGE.as_bytes());
        }
        ("POST", "/api/deadlock/unlock") => reply(stream, unlock_request(&request.body)),
        ("POST", "/api/deadlock/reveal") => reply(stream, reveal_request(&request.body)),
        ("POST", "/api/deadlock/add") => reply(stream, add_request(&request.body)),
        ("POST", "/api/deadlock/remove") => reply(stream, remove_request(&request.body)),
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

fn field(body: &[u8], key: &str) -> Option<String> {
    web::body_json(body)?.get(key)?.as_str().map(str::to_string)
}

/// Decrypt the vault with the master password that came with this request.
/// Nothing is cached: every endpoint pays the Argon2id cost again.
fn unlock_vault(body: &[u8]) -> Result<Vault, (u16, String)> {
    let master = field(body, "master").unwrap_or_default();
    if master.is_empty() {
        return Err((400, t!("cmd.serve.deadlock_master_required")));
    }
    let path = vault::ensure_vault_location();
    if !vault::exists(&path) {
        return Err((404, t!("cmd.serve.deadlock_no_vault")));
    }
    match Vault::unlock(&path, &master) {
        Ok(vault) => Ok(vault),
        Err(UnlockError::WrongPassword) => {
            std::thread::sleep(WRONG_MASTER_DELAY);
            Err((401, t!("cmd.serve.deadlock_wrong_master")))
        }
        Err(UnlockError::Corrupt(reason)) => Err((
            500,
            t!(
                "cmd.serve.deadlock_vault_error",
                format!("corrupt: {}", reason)
            ),
        )),
        Err(UnlockError::Other(reason)) => Err((500, t!("cmd.serve.deadlock_vault_error", reason))),
    }
}

/// Names, count and the default-password warning the page shows after unlock.
fn state(vault: &Vault) -> Value {
    json!({
        "ok": true,
        "count": vault.entries().len(),
        "names": vault.entries().keys().cloned().collect::<Vec<String>>(),
        "default_master": vault.is_default_master(),
        "path": vault.path().display().to_string(),
    })
}

fn unlock_request(body: &[u8]) -> ApiResult {
    let vault = unlock_vault(body)?;
    Ok(state(&vault))
}

/// One secret per request: the list never ships every password at once.
fn reveal_request(body: &[u8]) -> ApiResult {
    let name = field(body, "name").unwrap_or_default();
    if name.trim().is_empty() {
        return Err((400, t!("cmd.serve.deadlock_name_required")));
    }
    let vault = unlock_vault(body)?;
    match vault.get(&name) {
        Some(password) => Ok(json!({ "ok": true, "name": name, "password": password })),
        None => Err((404, t!("cmd.serve.deadlock_secret_missing", name))),
    }
}

fn add_request(body: &[u8]) -> ApiResult {
    let name = field(body, "name").unwrap_or_default();
    let name = name.trim().to_string();
    if !vault::valid_name(&name) {
        return Err((400, t!("cmd.serve.deadlock_name_invalid")));
    }
    let password = field(body, "password").unwrap_or_default();
    if password.is_empty() {
        return Err((400, t!("cmd.serve.deadlock_password_required")));
    }
    if password.chars().count() > MAX_SECRET || password.contains(['\n', '\r']) {
        return Err((400, t!("cmd.serve.deadlock_password_invalid", MAX_SECRET)));
    }
    let mut vault = unlock_vault(body)?;
    match vault.add(&name, &password) {
        Ok(created) => {
            let mut value = state(&vault);
            value["created"] = json!(created);
            Ok(value)
        }
        Err(message) => Err((400, message)),
    }
}

fn remove_request(body: &[u8]) -> ApiResult {
    let name = field(body, "name").unwrap_or_default();
    if name.trim().is_empty() {
        return Err((400, t!("cmd.serve.deadlock_name_required")));
    }
    let mut vault = unlock_vault(body)?;
    match vault.remove(&name) {
        Ok(true) => {
            let mut value = state(&vault);
            value["removed"] = json!(name);
            Ok(value)
        }
        Ok(false) => Err((404, t!("cmd.serve.deadlock_secret_missing", name))),
        Err(message) => Err((400, message)),
    }
}

fn print_deadlock_help() {
    println!("{}", t!("cmd.serve.deadlock_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.deadlock_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!(
        "  {}",
        t!(
            "cmd.serve.deadlock_help_port",
            Config::global_get_serve_port(ServeService::Deadlock)
        )
    );
    println!(
        "  {}",
        t!(
            "cmd.serve.deadlock_help_bind",
            Config::global_get_serve_bind(ServeService::Deadlock)
        )
    );
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.deadlock_example"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_is_the_deadlock_ui() {
        assert!(PAGE.contains("ntc deadlock"));
        assert!(PAGE.contains("/api/deadlock/unlock"));
        assert!(PAGE.contains("/api/deadlock/reveal"));
        assert!(!PAGE.contains("<script src="));
        // The master password must never be persisted in the tab.
        assert!(!PAGE.contains("localStorage"));
        assert!(!PAGE.contains("sessionStorage"));
    }

    /// The vault API carries secrets, so a shared bind is refused outright.
    #[test]
    fn bind_must_be_loopback() {
        for bind in ["127.0.0.1", "localhost", "::1"] {
            assert!(check_bind(bind).is_ok(), "{} should be allowed", bind);
        }
        for bind in ["0.0.0.0", "192.168.1.10", "::"] {
            assert!(check_bind(bind).is_err(), "{} must be refused", bind);
        }
    }

    /// Input checks run before the vault is touched, so these never read (or
    /// create) the developer's real vault.
    #[test]
    fn add_validates_name_and_password_first() {
        let cases = [
            (r#"{"master":"x","name":"bad name","password":"p"}"#, 400),
            (r#"{"master":"x","name":"","password":"p"}"#, 400),
            (r#"{"master":"x","name":"ok_name","password":""}"#, 400),
            (r#"{"master":"","name":"ok_name","password":"p"}"#, 400),
        ];
        for (body, expected) in cases {
            match add_request(body.as_bytes()) {
                Err((status, _)) => assert_eq!(status, expected, "body: {}", body),
                Ok(_) => panic!("accepted {}", body),
            }
        }
    }

    #[test]
    fn reveal_and_remove_need_a_name() {
        for body in [r#"{"master":"x","name":"  "}"#, r#"{"master":"x"}"#] {
            match reveal_request(body.as_bytes()) {
                Err((400, _)) => {}
                other => panic!("expected a 400, got {:?}", other.map(|v| v.to_string())),
            }
            match remove_request(body.as_bytes()) {
                Err((400, _)) => {}
                other => panic!("expected a 400, got {:?}", other.map(|v| v.to_string())),
            }
        }
    }

    #[test]
    fn missing_master_is_refused_before_unlocking() {
        match unlock_request(br#"{"master":""}"#) {
            Err((400, _)) => {}
            other => panic!("expected a 400, got {:?}", other.map(|v| v.to_string())),
        }
    }
}
