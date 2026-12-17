use crate::cli::helpers::{print_help, spawn_new_terminal};
use crate::navigator::Navigator;
use crate::output::print_error;
use crate::shell::commands::execute_command_with_status;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;

/// When set to `"1"`, a `ntc <command>` child stays in an interactive shell
/// after running the command (used by `ntc -n <command>`).
pub(crate) const STAY_ENV: &str = "NTC_STAY";

/// Parse command-line arguments and execute the appropriate action.
///
/// Kept surface:
/// - `ntc` (no args) → `Ok((true, 0))`, launch interactive shell
/// - `ntc <command> [args...]` → expand ral aliases, run through the shell;
///   the second field is the process exit code (0 or 1)
/// - `ntc -c/--command <line>` → run that exact command line, without
///   reconstructing it from argv (so cmd/bash quoting is preserved); `{…}`
///   brace groups are still expanded exactly like the interactive shell
/// - `ntc -n` / `ntc --new [command...]` → open a new terminal (stay interactive), `Ok((false, 0))`
/// - `ntc --upgrade/-u` → self-upgrade, `Ok((false, 0))`
/// - `ntc --version` / `ntc -v` → version, `Ok((false, 0))`
/// - `ntc --here/--cwd/-w` → interactive shell in the current directory, ignoring the
///   last session directory, `Ok((true, 0))`
/// - `ntc -p/--path <dir>` → interactive shell starting in `<dir>`,
///   `Ok((true, 0))`
/// - `ntc --help` / `ntc -h` → minimal help, `Ok((false, 0))`
pub fn run_cli() -> Result<(bool, i32)> {
    let raw_args: Vec<String> = std::env::args().collect();
    if raw_args.len() <= 1 {
        return Ok((true, 0));
    }
    let args = &raw_args[1..];

    match args[0].as_str() {
        "--version" | "-v" => {
            println!(
                "{}",
                format!(
                    "{} ({})",
                    t!("msg.version.format", env!("CARGO_PKG_VERSION")),
                    env!("BUILD_GIT_HASH")
                )
                .green()
                .bold()
            );
            Ok((false, 0))
        }
        "--upgrade" | "-u" => {
            crate::shell::commands::support::upgrade::cmd_upgrade().map(|_| (false, 0))
        }
        "--help" | "-h" => {
            print_help();
            Ok((false, 0))
        }
        "--here" | "--cwd" | "-w" => {
            // Start in the launch directory and skip the session feature for
            // this run (no restore, no save).
            let cwd = std::env::current_dir()?;
            crate::shell::entry::set_startup_dir(cwd);
            crate::shell::entry::disable_session();
            Ok((true, 0))
        }
        "-p" | "--path" => {
            let Some(raw) = args.get(1) else {
                print_error(&t!("cli.path.missing"));
                return Ok((false, 1));
            };
            let expanded = crate::utils::paths::expand_path_str(raw);
            let path = std::path::PathBuf::from(expanded);
            let path = if path.is_absolute() {
                path
            } else {
                std::env::current_dir()?.join(path)
            };
            if !path.is_dir() {
                print_error(&t!("cli.path.not_a_directory", path.display()));
                return Ok((false, 1));
            }
            crate::shell::entry::set_startup_dir(path.canonicalize().unwrap_or(path));
            Ok((true, 0))
        }
        "-n" | "--new" => {
            // The child would recover PowerShell's ScriptBlock argv itself,
            // but decode here too so `-n` behaves like the other one-shot
            // paths and hands the new terminal a normal command line.
            let child_args = restore_powershell_scriptblocks(&args[1..]);
            let stay = !child_args.is_empty();
            spawn_new_terminal(&child_args, stay)?;
            println!("{}", t!("cli.new.opened"));
            Ok((false, 0))
        }
        arg if arg == "-c" || arg == "--command" || arg.starts_with("--command=") => {
            match explicit_command(args) {
                ExplicitCommand::Line(line) => run_shell_command_line(line),
                ExplicitCommand::Missing => {
                    print_error(&t!("cli.command.missing"));
                    Ok((false, 1))
                }
                ExplicitCommand::Extra => {
                    print_error(&t!("cli.command.unexpected"));
                    Ok((false, 1))
                }
            }
        }
        _ => {
            let cmd = quote_argv(&restore_powershell_scriptblocks(args));
            if cmd.trim().is_empty() {
                return Ok((true, 0));
            }
            run_shell_command_line(&cmd)
        }
    }
}

/// The line passed to `-c/--command`, or the usage error it represents.
#[derive(Debug, PartialEq)]
enum ExplicitCommand<'a> {
    Line(&'a str),
    Missing,
    Extra,
}

/// `-c <line>` / `--command <line>` / `--command=<line>`.
///
/// Exactly one argument is accepted: joining extra argv elements would turn
/// an exact command line back into a lossy reconstruction.
fn explicit_command(args: &[String]) -> ExplicitCommand<'_> {
    if let Some(line) = args[0].strip_prefix("--command=") {
        return if args.len() == 1 {
            ExplicitCommand::Line(line)
        } else {
            ExplicitCommand::Extra
        };
    }
    match args.len() {
        1 => ExplicitCommand::Missing,
        2 => ExplicitCommand::Line(&args[1]),
        _ => ExplicitCommand::Extra,
    }
}

/// Expand ral aliases (prompting on stdin like the interactive shell),
/// execute the resulting command line, and stay interactive when `NTC_STAY=1`.
fn run_shell_command_line(cmd: &str) -> Result<(bool, i32)> {
    let stay = std::env::var(STAY_ENV).as_deref() == Ok("1");
    if stay {
        std::env::remove_var(STAY_ENV);
    }
    let mut nav = Navigator::new()?;
    // `ntc -c` and one-shot commands need exported plugin names too, even
    // though they never construct the interactive hinter.
    crate::shell::commands::plugin::reload();

    // Heredocs on the command line read their bodies from process stdin.
    if crate::shell::pipeline::has_heredoc(cmd) {
        let bodies = read_heredocs_stdin(cmd);
        crate::shell::pipeline::set_heredoc_bodies(bodies);
    } else {
        crate::shell::pipeline::set_heredoc_bodies(Vec::new());
    }

    let mut exit_code = 0;
    // Apply the same line expansions the interactive shell does before alias
    // lookup: `$(…)` command substitution, then `{…}` brace expansion. A
    // shell that already expanded the braces (`ntc mkf file{1..10}` in bash)
    // hands over plain words, which pass through untouched; a shell that does
    // not (cmd, or a quoted `"file{1..10}"`) would otherwise reach the command
    // with the literal braces and create a single oddly named file instead of
    // ten. PowerShell's ScriptBlock form is turned back into braces in
    // `restore_powershell_scriptblocks` before the line is built.
    let substituted = crate::shell::expand::expand_command_substitution(cmd, nav.current_path());
    let braced = crate::shell::expand::expand_braces(&substituted);
    let expanded = match crate::shell::alias::expand_command_line_interactive(&braced, &mut nav)? {
        None => return Ok((false, 0)),
        Some(s) => s,
    };
    if !expanded.trim().is_empty() {
        let (_, success) = execute_command_with_status(&expanded, &mut nav, &None)?;
        if !success {
            exit_code = 1;
        }
    }

    if stay {
        // The new terminal keeps an interactive shell open; the initial
        // command's status is not the process result anymore.
        crate::shell::run_shell_with_nav(nav)?;
        return Ok((false, 0));
    }
    Ok((false, exit_code))
}

/// Re-quote the OS argv so the shell sees the same argument boundaries the
/// process received. Without this, `ntc nprintf "%s has %d items\n" cart 3`
/// loses its quotes and the format is split on the spaces.
fn quote_argv(args: &[String]) -> String {
    // A single argv string is already a complete command line
    // (`ntc "cp a b || say failed"`). Re-quoting it would make the OS treat
    // the operators and spaces as literal text instead of shell syntax.
    if let [line] = args {
        return line.clone();
    }
    args.iter()
        .map(|arg| quote_arg(arg))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Windows PowerShell turns an unquoted `{…}` in an argument to a native
/// command into a ScriptBlock and serialises the ScriptBlock as the pair
/// `-encodedCommand <base64>`, followed by `-inputFormat xml -outputFormat
/// <text|xml>` at the end of argv (`text` on a console, `xml` when the
/// output is piped or captured). `ntc mkf file{1..10}` would otherwise reach
/// the command as the literal words `file`, `-encodedCommand`, …, so the
/// issue is undone here and the brace expansion can run.
fn restore_powershell_scriptblocks(args: &[String]) -> Vec<String> {
    let Some(tail_start) = powershell_tail_start(args) else {
        return args.to_vec();
    };
    let Some(encoded) = args[..tail_start]
        .iter()
        .position(|arg| arg == "-encodedCommand")
    else {
        return args.to_vec();
    };
    let Some(body) = args
        .get(encoded + 1)
        .filter(|_| encoded + 1 < tail_start)
        .and_then(|b64| decode_scriptblock(b64))
    else {
        return args.to_vec();
    };

    let mut out: Vec<String> = args[..tail_start].to_vec();
    out.drain(encoded..encoded + 2);
    let block = format!("{{{body}}}");
    // `file{1..10}` reached PowerShell as the two words `file` and the
    // ScriptBlock, so a group after the command word is glued back onto the
    // word before it. A group straight after the command (`{1..3}`) was its
    // own argument and stays one.
    if encoded > 1 {
        out[encoded - 1].push_str(&block);
    } else {
        out.insert(encoded.min(out.len()), block);
    }
    out
}

/// Start of the `-inputFormat xml -outputFormat <text|xml>` tail PowerShell
/// appends after serialising a ScriptBlock, or `None` for ordinary argv.
fn powershell_tail_start(args: &[String]) -> Option<usize> {
    let start = args.len().checked_sub(4)?;
    let tail = &args[start..];
    (tail[0] == "-inputFormat"
        && tail[1].eq_ignore_ascii_case("xml")
        && tail[2] == "-outputFormat"
        && (tail[3].eq_ignore_ascii_case("text") || tail[3].eq_ignore_ascii_case("xml")))
    .then_some(start)
}

/// Decode a PowerShell `-encodedCommand` payload: base64 of UTF-16LE script
/// text (`1..10` for `{1..10}`). Anything that is not clean text is refused so
/// a genuine flag argument is never rewritten.
fn decode_scriptblock(encoded: &str) -> Option<String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    if bytes.is_empty() || bytes.len() % 2 != 0 {
        return None;
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let body = String::from_utf16_lossy(&units);
    if body.trim().is_empty() || body.chars().any(|c| c.is_control() && !c.is_whitespace()) {
        return None;
    }
    Some(body)
}

fn quote_arg(arg: &str) -> String {
    let needs_quotes = arg.is_empty()
        || arg
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '[' | '<'))
        || matches!(
            arg,
            "|" | "||" | "&&" | ";" | "<" | "<<" | "<<<" | ">" | ">>"
        );
    if !needs_quotes {
        return arg.to_string();
    }

    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    for c in arg.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Read `<<` heredoc bodies (in declaration order) from process stdin.
fn read_heredocs_stdin(line: &str) -> Vec<Vec<u8>> {
    let delims = crate::shell::pipeline::scan_heredoc_delims(line);
    let mut bodies: Vec<Vec<u8>> = Vec::new();
    if delims.is_empty() {
        return bodies;
    }
    use std::io::BufRead;
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    for delim in delims {
        let mut body = String::new();
        while let Some(Ok(l)) = lines.next() {
            if l.trim_end_matches(['\r', '\n']) == delim {
                break;
            }
            body.push_str(&l);
            body.push('\n');
        }
        bodies.push(body.into_bytes());
    }
    bodies
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_argv_string_stays_a_command_line() {
        assert_eq!(
            quote_argv(&["cp a.txt b.txt || say recovered".to_string()]),
            "cp a.txt b.txt || say recovered"
        );
        assert_eq!(
            quote_argv(&["git commit -m \"a b\"".to_string()]),
            "git commit -m \"a b\""
        );
    }

    #[test]
    fn one_shot_argv_keeps_argument_boundaries() {
        assert_eq!(
            quote_argv(&[
                "nprintf".into(),
                "%s has %d items\\n".into(),
                "cart".into(),
                "3".into(),
            ]),
            "nprintf \"%s has %d items\\\\n\" cart 3"
        );
        assert_eq!(
            quote_argv(&["say".into(), "hello world".into(), "".into()]),
            "say \"hello world\" \"\""
        );
        // A bare `*` or `3*4` is not an operator and stays readable.
        assert_eq!(quote_argv(&["math".into(), "3*4".into()]), "math 3*4");
        // Standalone operators become literal arguments.
        assert_eq!(
            quote_argv(&["nprintf".into(), "%s".into(), "|".into()]),
            "nprintf %s \"|\""
        );
    }

    #[test]
    fn powershell_scriptblocks_become_brace_groups_again() {
        let args = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();

        // `ntc mkf file{1..10}` in Windows PowerShell.
        assert_eq!(
            restore_powershell_scriptblocks(&args(&[
                "mkf",
                "file",
                "-encodedCommand",
                "MQAuAC4AMQAwAA==",
                "-inputFormat",
                "xml",
                "-outputFormat",
                "text",
            ])),
            vec!["mkf", "file{1..10}"]
        );
        // `ntc mkf {1..3}`: the group is its own argument.
        assert_eq!(
            restore_powershell_scriptblocks(&args(&[
                "mkf",
                "-encodedCommand",
                "MQAuAC4AMwA=",
                "-inputFormat",
                "xml",
                "-outputFormat",
                "text",
            ])),
            vec!["mkf", "{1..3}"]
        );
        // `ntc mkf file{1..10} trailing`: later words are kept.
        assert_eq!(
            restore_powershell_scriptblocks(&args(&[
                "mkf",
                "file",
                "-encodedCommand",
                "MQAuAC4AMQAwAA==",
                "trailing",
                "-inputFormat",
                "xml",
                "-outputFormat",
                "text",
            ])),
            vec!["mkf", "file{1..10}", "trailing"]
        );
        // Piped or captured PowerShell output uses `-outputFormat xml`.
        assert_eq!(
            restore_powershell_scriptblocks(&args(&[
                "mkf",
                "file",
                "-encodedCommand",
                "MQAuAC4AMQAwAA==",
                "-inputFormat",
                "xml",
                "-outputFormat",
                "xml",
            ])),
            vec!["mkf", "file{1..10}"]
        );
        // `rmf r{1..3}` with the same piped serialisation.
        assert_eq!(
            restore_powershell_scriptblocks(&args(&[
                "rmf",
                "r",
                "-encodedCommand",
                "MQAuAC4AMwA=",
                "-inputFormat",
                "xml",
                "-outputFormat",
                "xml",
            ])),
            vec!["rmf", "r{1..3}"]
        );
        // Ordinary argv and a lookalike flag without the PowerShell tail stay put.
        assert_eq!(
            restore_powershell_scriptblocks(&args(&["mkf", "a.txt", "b.txt"])),
            vec!["mkf", "a.txt", "b.txt"]
        );
        assert_eq!(
            restore_powershell_scriptblocks(&args(&["mkf", "-encodedCommand", "MQAuAC4AMwA="])),
            vec!["mkf", "-encodedCommand", "MQAuAC4AMwA="]
        );
        // A payload that is not UTF-16 text is left alone.
        assert_eq!(
            restore_powershell_scriptblocks(&args(&[
                "mkf",
                "x",
                "-encodedCommand",
                "!!!",
                "-inputFormat",
                "xml",
                "-outputFormat",
                "text",
            ])),
            vec![
                "mkf",
                "x",
                "-encodedCommand",
                "!!!",
                "-inputFormat",
                "xml",
                "-outputFormat",
                "text",
            ]
        );
    }

    #[test]
    fn explicit_command_takes_exactly_one_line() {
        let args = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();

        assert_eq!(
            explicit_command(&args(&["-c", "git commit -m \"a b\""])),
            ExplicitCommand::Line("git commit -m \"a b\"")
        );
        assert_eq!(
            explicit_command(&args(&["--command", "say hi"])),
            ExplicitCommand::Line("say hi")
        );
        assert_eq!(
            explicit_command(&args(&["--command=say hi"])),
            ExplicitCommand::Line("say hi")
        );
        assert_eq!(
            explicit_command(&args(&["--command"])),
            ExplicitCommand::Missing
        );
        assert_eq!(
            explicit_command(&args(&["-c", "say hi", "extra"])),
            ExplicitCommand::Extra
        );
        assert_eq!(
            explicit_command(&args(&["--command=say hi", "extra"])),
            ExplicitCommand::Extra
        );
    }
}
