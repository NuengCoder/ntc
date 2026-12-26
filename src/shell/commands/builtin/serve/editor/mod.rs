//! `serve editor` — a complete web UI for the ntc editor.
//!
//! The page is a React + Monaco + xterm.js bundle embedded with
//! `rust-embed` (`ntc_editor_web/dist`). It opens with the nfe-style explorer,
//! the terminal panel connected to an embedded ntc shell, and Normal mode
//! active.
//!
//! Defaults come from `serve config editor`: loopback bind, port 48765. The
//! service listens on one address and serves:
//!
//! * embedded static frontend + SPA fallback (`assets.rs`);
//! * workspace-confined file/tree/search/git/LSP APIs (`fs_api.rs`,
//!   `git_api.rs`, `lsp_api.rs`);
//! * command/file execution (`query_api.rs`) and a WebSocket PTY terminal
//!   (`ws.rs`, `term.rs`) gated to loopback binds;
//! * theme switching and session persistence (`theme_api.rs`,
//!   `session_api.rs`).
//!
//! `--auth user:pass` adds HTTP Basic + session cookie auth, and every
//! mutating request / WebSocket upgrade is checked against `Origin`.

mod api;
mod assets;
mod auth;
mod fs_api;
mod git_api;
mod lsp_api;
mod query_api;
mod session_api;
mod state;
mod term;
mod theme_api;
mod ws;

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};

use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info};
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::net::tokenize;
use crate::shell::commands::{
    init_ctrlc_handler, register_shutdown_flag, unregister_shutdown_flag,
};
use crate::t;
use crate::utils::theme::style::ThemeColorize;

use state::{ApiError, AuthConfig, EditorServer};

/// Parsed command-line options for one `serve editor` invocation.
struct Options {
    port: u16,
    bind: String,
    auth: Option<AuthConfig>,
    root: PathBuf,
}

fn print_editor_help() {
    println!("{}", t!("cmd.serve.editor_title").bold());
    println!();
    println!("{}", t!("cmd.serve.editor_usage").cyan());
    println!("{}", t!("cmd.serve.editor_help_port"));
    println!("{}", t!("cmd.serve.editor_help_bind"));
    println!("{}", t!("cmd.serve.editor_help_auth"));
    println!();
    println!("{}", t!("cmd.serve.editor_example"));
}

fn parse_options(tokens: &[String], base: &std::path::Path) -> Result<Options> {
    let mut port = Config::global_get_serve_port(ServeService::Editor);
    let mut bind = Config::global_get_serve_bind(ServeService::Editor);
    let mut auth: Option<AuthConfig> = None;
    let mut workspace: Option<String> = None;

    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "-p" | "--port" => {
                i += 1;
                port = tokens
                    .get(i)
                    .ok_or_else(|| anyhow!("{}", t!("cmd.serve.missing_port")))?
                    .parse()
                    .map_err(|_| anyhow!("{}", t!("cmd.serve.invalid_port")))?;
            }
            "-b" | "--bind" => {
                i += 1;
                bind = tokens
                    .get(i)
                    .ok_or_else(|| anyhow!("{}", t!("cmd.serve.missing_bind")))?
                    .clone();
            }
            "--auth" => {
                i += 1;
                let value = tokens
                    .get(i)
                    .ok_or_else(|| anyhow!("{}", t!("cmd.serve.missing_auth")))?;
                let (user, pass) = auth::parse_auth_flag(value)
                    .map_err(|msg| anyhow!("{}", msg))?;
                auth = Some(auth::build_auth(user, pass));
            }
            other if other.starts_with('-') => {
                anyhow::bail!("{}", t!("cmd.serve.unknown_option", other));
            }
            other => {
                if workspace.is_some() {
                    anyhow::bail!("{}", t!("cmd.serve.unknown_option", other));
                }
                workspace = Some(other.to_string());
            }
        }
        i += 1;
    }

    let raw_root = match workspace {
        Some(raw) => {
            let p = PathBuf::from(&raw);
            if p.is_absolute() {
                p
            } else {
                base.join(p)
            }
        }
        None => base.to_path_buf(),
    };
    let root = state::canonical_dir(&raw_root)
        .with_context(|| t!("cmd.serve.editor_bad_request", raw_root.display()))?;
    Ok(Options {
        port,
        bind,
        auth,
        root,
    })
}

pub(crate) fn cmd_serve_editor(args: &str, nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_editor_help();
        return Ok(false);
    }
    let options = parse_options(&tokens, nav.current_path())?;
    let local = super::web::is_loopback(&options.bind);
    let addr = format!("{}:{}", options.bind, options.port);
    let listener = std::net::TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;

    print_info(&t!(
        "cmd.serve.editor_serving",
        super::share::public_base_url(&options.bind, options.port)
    ));
    if !local {
        print_info(&t!("cmd.serve.editor_local_off"));
    }

    let server = Arc::new(EditorServer::new(
        options.root,
        local,
        options.auth,
    ));
    let shutdown = Arc::new(std::sync::atomic::AtomicBool::new(false));
    init_ctrlc_handler();
    register_shutdown_flag(shutdown.clone());

    listener.set_nonblocking(true)?;
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _peer)) => {
                let server = Arc::clone(&server);
                std::thread::spawn(move || {
                    api::handle_connection(stream, server);
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => print_error(&format!("Accept: {}", e)),
        }
    }

    server.shutdown.store(true, Ordering::Relaxed);
    server.close_terminals();
    print_info(&t!("cmd.serve.stopped"));
    unregister_shutdown_flag(&shutdown);
    init_ctrlc_handler();
    Ok(false)
}

/// Errors from API setup used while documenting the handler contract; keeps
/// the `ApiError` import meaningful in non-test builds.
#[allow(dead_code)]
fn _api_error_shape(err: ApiError) -> (u16, String) {
    (err.status, err.message)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn default_options_use_editor_service_port_and_current_folder() {
        let base = std::env::temp_dir();
        let opts = parse_options(&[], &base).unwrap();
        assert_eq!(opts.port, 48765);
        assert_eq!(opts.bind, "127.0.0.1");
        assert!(opts.auth.is_none());
        assert_eq!(opts.root, state::canonical_dir(&base).unwrap());
    }

    #[test]
    fn flags_and_workspace_are_parsed() {
        let base = std::env::temp_dir();
        let opts = parse_options(
            &tokens(&[
                "--port",
                "50123",
                "-b",
                "0.0.0.0",
                "--auth",
                "admin:secret",
                ".",
            ]),
            &base,
        )
        .unwrap();
        assert_eq!(opts.port, 50123);
        assert_eq!(opts.bind, "0.0.0.0");
        let auth = opts.auth.expect("auth");
        assert_eq!(auth.user, "admin");
        assert_eq!(auth.pass, "secret");
        assert_eq!(opts.root, state::canonical_dir(&base).unwrap());
    }

    #[test]
    fn bad_port_and_bad_auth_are_rejected() {
        let base = std::env::temp_dir();
        assert!(parse_options(&tokens(&["-p", "nope"]), &base).is_err());
        assert!(parse_options(&tokens(&["--auth", "noseparator"]), &base).is_err());
        assert!(parse_options(&tokens(&["--unknown"]), &base).is_err());
    }
}
