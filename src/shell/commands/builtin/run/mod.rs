//! `run` — execute a command line after alias expansion.

pub(crate) mod help;

use super::super::execute_command_with_status;
use crate::navigator::Navigator;
use crate::shell::alias::expand_command_line_interactive;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
use std::path::Path;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

pub fn cmd_run(args: &str, nav: &mut Navigator) -> Result<bool> {
    if args.is_empty() {
        println!("{}", t!("alias.run.usage"));
        println!();
        println!("{}", t!("alias.run.examples_header").green());
        println!("{}", t!("alias.run.example_real"));
        println!("{}", t!("alias.run.example_alias"));
        println!("{}", t!("alias.run.example_alias_args"));
        println!("{}", t!("alias.run.example_param"));
        return Ok(false);
    }

    // `run 'gs TODO | count'`: a quoted whole line carries operators that the
    // outer shell would otherwise consume. Strip only the wrapping pair.
    let command_line = unquote_command_line(args);

    // `run deploy.ntc prod` runs the script: a `.ntc` file is a command line
    // in its own right, and never an OS executable.
    if crate::shell::commands::builtin::scr::looks_like_script(command_line, nav.current_path()) {
        return crate::shell::commands::builtin::scr::run_direct(command_line.trim(), nav);
    }

    let expanded = match expand_command_line_interactive(command_line, nav)? {
        None => return Ok(false),
        Some(s) => s,
    };
    let expanded = expanded.trim();
    if expanded.is_empty() {
        return Ok(false);
    }

    // The OS shell comes first: when a single command names a program on
    // PATH, the whole line is handed to cmd/sh exactly as typed, so its
    // quoting, globbing and argument splitting are the OS shell's, not ntc's.
    // Operator lines (`&&`, `|`, redirection) stay in the ntc engine so ntc
    // builtins and aliases keep working beside OS programs.
    if !crate::shell::pipeline::has_operators(expanded) {
        if let Some(program) = first_word(expanded) {
            if os_program_exists(&program, nav.current_path()) {
                let status = crate::shell::commands::support::system::run_system_command(
                    expanded,
                    nav.current_path(),
                )?;
                if !status.success() {
                    crate::shell::pipeline::mark_failed();
                }
                return Ok(false);
            }
        }
    }

    // ntc fallback: builtins, aliases, pipelines, redirection and `&&`/`||`.
    // Whatever neither side knows is handed to the OS shell by the fallback
    // dispatcher, so its own "command not found" is what the user sees.
    let (_, success) = execute_command_with_status(expanded, nav, &None)?;
    if !success {
        crate::shell::pipeline::mark_failed();
    }
    Ok(false)
}

/// First word of a command line, dropping one level of quoting.
fn first_word(line: &str) -> Option<String> {
    let mut out = String::new();
    let mut quote: Option<char> = None;
    for ch in line.trim_start().chars() {
        match quote {
            Some(q) if ch == q => return Some(out),
            Some(_) => out.push(ch),
            None if ch == '\'' || ch == '"' => quote = Some(ch),
            None if ch.is_whitespace() => return Some(out),
            None => out.push(ch),
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Whether the OS shell can run `program` from `cwd`: a path that exists, or
/// a name found on PATH (with PATHEXT on Windows).
fn os_program_exists(program: &str, cwd: &Path) -> bool {
    if program.is_empty() {
        return false;
    }
    let has_separator = program.contains('/') || (cfg!(windows) && program.contains('\\'));
    if has_separator || program.starts_with('.') {
        let relative = cwd.join(program);
        return executable_at(&relative) || executable_at(Path::new(program));
    }
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| executable_at(&dir.join(program)))
}

fn executable_at(path: &Path) -> bool {
    if path.is_file() {
        return true;
    }
    #[cfg(windows)]
    {
        let exts = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
        for ext in exts.split(';').filter(|e| !e.is_empty()) {
            let mut candidate = path.as_os_str().to_owned();
            candidate.push(ext);
            if Path::new(&candidate).is_file() {
                return true;
            }
        }
    }
    false
}

/// Strip one matching outer quote pair, leaving inner quoting untouched.
fn unquote_command_line(args: &str) -> &str {
    let text = args.trim();
    let bytes = text.as_bytes();
    if text.len() >= 2
        && ((bytes[0] == b'\'' && bytes[text.len() - 1] == b'\'')
            || (bytes[0] == b'"' && bytes[text.len() - 1] == b'"'))
    {
        return &text[1..text.len() - 1];
    }
    text
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "run",
    aliases: &["r"],
    help_topic: Some("run"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_run),
};

#[cfg(test)]
mod tests {
    use super::{first_word, os_program_exists, unquote_command_line};

    #[test]
    fn first_word_drops_one_quote_level() {
        assert_eq!(first_word("git status").as_deref(), Some("git"));
        assert_eq!(first_word("  npm   run build").as_deref(), Some("npm"));
        assert_eq!(
            first_word("\"C:\\Prog Files\\x.exe\" --flag").as_deref(),
            Some("C:\\Prog Files\\x.exe")
        );
        assert_eq!(first_word("   "), None);
    }

    #[test]
    fn os_program_exists_follows_paths_and_path_entries() {
        let cwd = std::env::current_dir().unwrap();
        // The running test binary is a real file, quoted paths included.
        let exe = std::env::current_exe().unwrap();
        assert!(os_program_exists(&exe.to_string_lossy(), &cwd));
        // A missing name and a missing relative path are not programs.
        assert!(!os_program_exists("ntc-no-such-program-xyz", &cwd));
        assert!(!os_program_exists("./ntc-no-such-program-xyz", &cwd));
    }

    #[test]
    fn unwraps_only_a_matching_outer_quote_pair() {
        assert_eq!(unquote_command_line("'gs TODO | count'"), "gs TODO | count");
        assert_eq!(
            unquote_command_line(r#""gs TODO | qel '/x/ { print }'""#),
            "gs TODO | qel '/x/ { print }'"
        );
        assert_eq!(
            unquote_command_line("git status --short"),
            "git status --short"
        );
        assert_eq!(unquote_command_line("say \"hi there\""), "say \"hi there\"");
        assert_eq!(unquote_command_line("'unterminated"), "'unterminated");
    }
}
