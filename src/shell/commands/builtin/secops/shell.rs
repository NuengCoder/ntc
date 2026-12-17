//! The interactive `secops>` shell.

use super::{
    audit, firewall, hardening, help, overview, ports, report, scan, users, Section,
};
use crate::config::Config;
use crate::navigator::Navigator;
use crate::output::{print_error, print_success, print_warning};
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
use rustyline::error::ReadlineError;
use rustyline::history::FileHistory;
use rustyline::{Config as RlConfig, Editor, EventHandler, KeyCode, KeyEvent, Modifiers};

const PROMPT: &str = "secops> ";

/// What one command line did: keep the shell open, or leave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LineOutcome {
    Continue,
    Exit,
}

/// Run one `secops` command line without the interactive shell.
///
/// `secops overview` and `secops firewall status` from the ntc prompt land
/// here, so the shell is only a convenience and never the only way in.
pub(super) fn run_line(line: &str, nav: &mut Navigator) -> LineOutcome {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return LineOutcome::Continue;
    }
    let tokens = tokenize(trimmed);
    let command = tokens[0].to_lowercase();
    match command.as_str() {
        "overview" | "status" | "sys" | "system" => print_sections(overview::sections()),
        "firewall" | "fw" => run_firewall(&tokens[1..]),
        "hardening" | "harden" | "seos" => print_sections(hardening::sections()),
        "ports" | "port" | "listen" | "listeners" => print_sections(ports::sections()),
        "users" | "user" | "priv" | "privileges" => print_sections(users::sections()),
        "scan" => run_scan(&tokens[1..], nav),
        "audit" | "logs" | "log" => {
            let count = tokens.get(1).and_then(|value| value.parse().ok()).unwrap_or(20);
            print_sections(audit::sections(count));
        }
        "report" | "export" => run_report(&tokens[1..], nav),
        "clear" | "cls" => clear_screen(),
        "help" | "?" | "-h" | "--help" => help::print_shell_help(),
        "exit" | "quit" | "esc" => return LineOutcome::Exit,
        other => {
            print_error(&t!("secops.unknown_cmd", other));
            println!("{}", t!("secops.hint_help").dimmed());
        }
    }
    LineOutcome::Continue
}

pub(super) fn run_secops_shell(nav: &mut Navigator) -> Result<()> {
    let mut editor = Editor::<super::hinter::SecopsHelper, FileHistory>::with_config(
        RlConfig::default(),
    )
    .map_err(|error| anyhow::anyhow!("{}", t!("secops.editor_fail", error)))?;
    let helper = super::hinter::SecopsHelper::new();
    let tab_next = helper.tab_handler(1);
    let tab_prev = helper.tab_handler(-1);
    // Ghost hints plus Tab cycling over the secops commands, so the prompt
    // behaves like the ntc one: Tab / Shift-Tab cycle the ghost in place,
    // Right (rustyline default) / End / Ctrl+E accept it.
    editor.set_helper(Some(helper));
    editor.bind_sequence(
        KeyEvent(KeyCode::Tab, Modifiers::NONE),
        EventHandler::Conditional(Box::new(tab_next)),
    );
    editor.bind_sequence(
        KeyEvent(KeyCode::BackTab, Modifiers::NONE),
        EventHandler::Conditional(Box::new(tab_prev)),
    );
    let accept_hint = || EventHandler::Conditional(Box::new(super::hinter::AcceptHintOrEnd));
    editor.bind_sequence(KeyEvent(KeyCode::End, Modifiers::NONE), accept_hint());
    editor.bind_sequence(KeyEvent(KeyCode::Char('e'), Modifiers::CTRL), accept_hint());
    let history_path = Config::read_global()
        .resolve_history_path()
        .map(|path| secops_history_path(&path));
    if let Some(ref path) = history_path {
        let _ = editor.load_history(path);
    }

    help::print_shell_help();
    loop {
        let line = match editor.readline(PROMPT) {
            Ok(line) => {
                let _ = editor.add_history_entry(&line);
                line
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                continue;
            }
            Err(ReadlineError::Eof) => break,
            Err(error) => {
                print_error(&error.to_string());
                break;
            }
        };

        if run_line(&line, nav) == LineOutcome::Exit {
            break;
        }
    }

    if let Some(path) = history_path {
        let _ = editor.save_history(&path);
    }
    println!("{}", t!("secops.bye").dimmed());
    Ok(())
}

fn run_firewall(tokens: &[String]) {
    let sub = tokens
        .first()
        .map(|value| value.to_lowercase())
        .unwrap_or_else(|| "status".to_string());

    let lines = match sub.as_str() {
        "status" | "show" => firewall::status_lines(),
        "rules" | "list" => firewall::rules_lines(),
        "on" | "enable" => firewall::set_enabled(true),
        "off" | "disable" => firewall::set_enabled(false),
        "policy" => {
            let policy = tokens
                .get(1)
                .map(|value| value.to_lowercase())
                .unwrap_or_default();
            match policy.as_str() {
                "allow" | "allowinbound" | "permit" => firewall::set_policy(true),
                "block" | "blockinbound" | "deny" => firewall::set_policy(false),
                _ => vec![t!("secops.firewall_policy_usage")],
            }
        }
        "add" => match parse_add_rule(&tokens[1..]) {
            Ok(spec) => firewall::add_spec(&spec),
            Err(message) => vec![message],
        },
        "remove" | "delete" | "rm" => {
            let Some(target) = tokens.get(1) else {
                return firewall_section(vec![t!("secops.firewall_remove_usage")]);
            };
            let proto = tokens.get(2).map(String::as_str).unwrap_or("tcp");
            firewall::remove_rule(target, proto)
        }
        // `firewall block <ip> [in|out]` / `firewall unblock <ip>`
        "block" | "deny" => {
            let Some(address) = tokens.get(1) else {
                return firewall_section(vec![t!("secops.firewall_block_usage")]);
            };
            if is_port(address) {
                // `firewall block 8080` keeps meaning "block this port".
                firewall::add_rule(address, tokens.get(2).map(String::as_str).unwrap_or("tcp"), false)
            } else {
                let dir = tokens
                    .get(2)
                    .map(|value| value.to_lowercase())
                    .filter(|value| value == "in" || value == "out")
                    .unwrap_or_else(|| "in".to_string());
                firewall::block_address(address, &dir)
            }
        }
        "unblock" | "allow-ip" => {
            let Some(address) = tokens.get(1) else {
                return firewall_section(vec![t!("secops.firewall_block_usage")]);
            };
            firewall::unblock_address(address)
        }
        // `firewall program <path> [allow|block]`
        "program" | "app" => {
            let Some(path) = tokens.get(1) else {
                return firewall_section(vec![t!("secops.firewall_program_usage")]);
            };
            let allow = !matches!(
                tokens.get(2).map(|value| value.to_lowercase()).as_deref(),
                Some("block") | Some("deny")
            );
            firewall::program_rule(path, allow)
        }
        "log" | "logging" => match tokens.get(1).map(|value| value.to_lowercase()).as_deref() {
            Some("on") | Some("enable") => firewall::set_logging(true),
            Some("off") | Some("disable") => firewall::set_logging(false),
            _ => vec![t!("secops.firewall_log_usage")],
        },
        "profile" => {
            let (Some(profile), Some(state)) = (tokens.get(1), tokens.get(2)) else {
                return firewall_section(vec![t!("secops.firewall_profile_usage", "")]);
            };
            let on = match state.to_lowercase().as_str() {
                "on" | "enable" => true,
                "off" | "disable" => false,
                _ => return firewall_section(vec![t!("secops.firewall_profile_usage", profile)]),
            };
            firewall::set_profile_enabled(profile, on)
        }
        "reset" => {
            let confirmed = tokens
                .iter()
                .any(|value| value == "-y" || value == "--yes");
            let proceed = confirmed
                || crate::utils::interactive::prompt_yes_no(
                    &t!("secops.firewall_reset_confirm"),
                    false,
                )
                .unwrap_or(false);
            if proceed {
                firewall::reset()
            } else {
                vec![t!("secops.firewall_reset_cancelled")]
            }
        }
        "export" | "save" => match tokens.get(1) {
            Some(path) => firewall::export(path),
            None => vec![t!("secops.firewall_export_usage")],
        },
        "import" | "load" => match tokens.get(1) {
            Some(path) => firewall::import(path),
            None => vec![t!("secops.firewall_import_usage")],
        },
        _ => vec![t!("secops.firewall_usage")],
    };

    firewall_section(lines);
}

/// Print one firewall block (the usage lines land here too).
fn firewall_section(lines: Vec<String>) {
    print_sections(vec![Section::new("Firewall", lines)]);
}

/// True when the token is a port or a port range rather than an address.
fn is_port(token: &str) -> bool {
    !token.is_empty()
        && token
            .chars()
            .all(|c| c.is_ascii_digit() || c == '-' || c == ':' || c == '/')
}

/// Parse the extended `firewall add` form:
///
/// ```text
/// add <port|range> [tcp|udp|any] [allow|block] [in|out]
///     [--name N] [--remote IP] [--program PATH] [--profile p1,p2] [--desc TEXT]
/// ```
///
/// Everything after the port may also be given as flags, in any order, so
/// `add --remote 10.0.0.5 --name nope` blocks that address without a port.
fn parse_add_rule(tokens: &[String]) -> Result<firewall::RuleSpec, String> {
    let mut spec = firewall::RuleSpec {
        proto: "tcp".to_string(),
        allow: true,
        dir: "in".to_string(),
        ..firewall::RuleSpec::default()
    };
    let mut positional: Vec<String> = Vec::new();
    let mut index = 0;
    while index < tokens.len() {
        let token = tokens[index].as_str();
        let (flag, inline) = match token.split_once('=') {
            Some((flag, value)) if flag.starts_with('-') => (flag, Some(value.to_string())),
            _ => (token, None),
        };
        let mut value = |label: &str| -> Result<String, String> {
            if let Some(ref inline) = inline {
                return Ok(inline.clone());
            }
            index += 1;
            tokens
                .get(index)
                .cloned()
                .ok_or_else(|| t!("secops.firewall_missing_value", label))
        };
        match flag {
            "--name" | "-n" => spec.name = Some(value("--name")?),
            "--remote" | "-r" | "--from" => spec.remote = Some(value("--remote")?),
            "--program" | "-p" => spec.program = Some(value("--program")?),
            "--profile" => spec.profile = Some(value("--profile")?),
            "--desc" | "--description" | "-m" => spec.desc = Some(value("--desc")?),
            "--dir" => spec.dir = direction(&value("--dir")?)?,
            other if other.starts_with('-') => {
                return Err(t!("secops.firewall_unknown_flag", other))
            }
            other => positional.push(other.to_string()),
        }
        index += 1;
    }

    for word in positional {
        match word.to_lowercase().as_str() {
            "tcp" | "udp" | "any" | "all" => spec.proto = firewall::normalize_proto(&word),
            "allow" | "permit" | "block" | "deny" => {
                spec.allow = !matches!(word.to_lowercase().as_str(), "block" | "deny")
            }
            "in" | "out" => spec.dir = direction(&word)?,
            _ if spec.port.is_empty() && is_port(&word) => spec.port = word.clone(),
            _ if spec.remote.is_none() && word.contains('.') => spec.remote = Some(word.clone()),
            _ => return Err(t!("secops.firewall_add_usage")),
        }
    }
    if spec.port.is_empty() && spec.remote.is_none() && spec.program.is_none() {
        return Err(t!("secops.firewall_add_usage"));
    }
    Ok(spec)
}

fn direction(raw: &str) -> Result<String, String> {
    match raw.to_ascii_lowercase().as_str() {
        "in" | "inbound" => Ok("in".to_string()),
        "out" | "outbound" => Ok("out".to_string()),
        _ => Err(t!("secops.firewall_add_usage")),
    }
}

fn run_scan(tokens: &[String], nav: &mut Navigator) {
    let mut target: Option<String> = None;
    let mut top = 100usize;
    let mut index = 0;
    while index < tokens.len() {
        let token = tokens[index].as_str();
        if token == "--top" {
            if let Some(value) = tokens.get(index + 1).and_then(|value| value.parse().ok()) {
                top = value;
            }
            index += 2;
            continue;
        }
        if !token.starts_with('-') && target.is_none() {
            target = Some(token.to_string());
        }
        index += 1;
    }

    let Some(target) = target else {
        print_warning(&t!("secops.scan_usage"));
        return;
    };
    print_sections(scan::sections(&target, top, nav));
}

fn run_report(tokens: &[String], nav: &mut Navigator) {
    let format = tokens
        .first()
        .map(|value| value.to_lowercase())
        .unwrap_or_else(|| "markdown".to_string());
    let dir = nav.current_path().to_path_buf();
    let report = report::Report::collect();

    let results: Vec<Result<std::path::PathBuf, String>> = match format.as_str() {
        "markdown" | "md" => vec![report.write_markdown(&dir)],
        "json" => vec![report.write_json(&dir)],
        "csv" => vec![report.write_csv(&dir)],
        "both" => vec![report.write_markdown(&dir), report.write_json(&dir)],
        "all" => vec![
            report.write_markdown(&dir),
            report.write_json(&dir),
            report.write_csv(&dir),
        ],
        _ => {
            print_warning(&t!("secops.report_usage"));
            return;
        }
    };

    for result in results {
        match result {
            Ok(path) => print_success(&t!("secops.report_written", path.display().to_string())),
            Err(error) => print_error(&error),
        }
    }
}

fn print_sections(sections: Vec<Section>) {
    for section in sections {
        println!();
        println!("{}", section.title.cyan().bold());
        for line in section.lines {
            if line.trim().is_empty() {
                println!();
            } else {
                println!("  {}", line);
            }
        }
    }
    println!();
}

fn clear_screen() {
    print!("\x1b[2J\x1b[H");
    let _ = std::io::Write::flush(&mut std::io::stdout());
}

/// Split a line into tokens, honouring single and double quotes.
fn tokenize(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut single = false;
    let mut double = false;
    for ch in input.chars() {
        match ch {
            '\'' if !double => single = !single,
            '"' if !single => double = !double,
            ' ' | '\t' if !single && !double => {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// `ntc_history.txt` -> `ntc_history.txt.secops`.
fn secops_history_path(base: &std::path::Path) -> std::path::PathBuf {
    let mut path = base.to_path_buf();
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "ntc_history".to_string());
    path.set_file_name(format!("{}.secops", name));
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_keeps_quoted_targets_together() {
        assert_eq!(
            tokenize("scan \"my host\" --top 50"),
            vec![
                "scan".to_string(),
                "my host".to_string(),
                "--top".to_string(),
                "50".to_string()
            ]
        );
        assert!(tokenize("   ").is_empty());
    }

    #[test]
    fn add_rule_takes_positional_and_flag_forms() {
        // The classic positional form still means "allow tcp 8080 inbound".
        let spec = parse_add_rule(&["8080".into()]).unwrap();
        assert_eq!(spec.port, "8080");
        assert_eq!(spec.proto, "tcp");
        assert!(spec.allow);
        assert_eq!(spec.dir, "in");

        // A port range, a protocol, an action and a direction.
        let spec = parse_add_rule(&[
            "8000-8100".into(),
            "udp".into(),
            "block".into(),
            "out".into(),
        ])
        .unwrap();
        assert_eq!(spec.port, "8000-8100");
        assert_eq!(spec.proto, "udp");
        assert!(!spec.allow);
        assert_eq!(spec.dir, "out");

        // Flags may replace every positional argument.
        let spec = parse_add_rule(&[
            "--remote".into(),
            "10.0.0.5".into(),
            "--name=drop-it".into(),
            "--desc".into(),
            "bad actor".into(),
        ])
        .unwrap();
        assert_eq!(spec.remote.as_deref(), Some("10.0.0.5"));
        assert_eq!(spec.name.as_deref(), Some("drop-it"));
        assert_eq!(spec.desc.as_deref(), Some("bad actor"));
        assert!(spec.port.is_empty());

        // `any` protocol and a program path.
        let spec = parse_add_rule(&["53".into(), "any".into(), "--program".into(), "C:////dns.exe".into()])
            .unwrap();
        assert_eq!(spec.proto, "any");
        assert_eq!(spec.program.as_deref(), Some("C:////dns.exe"));
    }

    #[test]
    fn add_rule_refuses_incomplete_or_unknown_input() {
        // No port, address or program: nothing to filter on.
        assert!(parse_add_rule(&[]).is_err());
        assert!(parse_add_rule(&["allow".into()]).is_err());
        // Unknown flags and a flag without its value are reported.
        assert!(parse_add_rule(&["8080".into(), "--wat".into()]).is_err());
        assert!(parse_add_rule(&["8080".into(), "--name".into()]).is_err());
        // A direction must be in/out.
        assert!(parse_add_rule(&["8080".into(), "sideways".into()]).is_err());
    }

    #[test]
    fn port_and_address_tokens_are_told_apart() {
        assert!(is_port("8080"));
        assert!(is_port("8000-8100"));
        assert!(!is_port("10.0.0.5"));
        assert!(!is_port("example.com"));
    }

    #[test]
    fn history_path_gets_secops_suffix() {
        let path = secops_history_path(std::path::Path::new("/tmp/ntc_history.txt"));
        assert_eq!(
            path.file_name().unwrap().to_string_lossy(),
            "ntc_history.txt.secops"
        );
    }
}
