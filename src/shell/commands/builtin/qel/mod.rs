//! `qel` — Query Eco Line: a Rust-native awk-inspired record processor.
//!
//! Syntax:
//!   qel 'PATTERN { ACTION }' [file...]
//!   qel -f program.qel [file...]
//!   qel -e 'PROGRAM' [file...]

pub(crate) mod completion;
pub(crate) mod engine;
pub(crate) mod help;

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use anyhow::Result;

use crate::output::print_error;
use crate::shell::commands::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use crate::shell::stdin;
use crate::t;

use engine::{execute, render_error, ErrorKind, InputFormat, QelError, RunOptions, Source, Value};

#[derive(Debug, Clone)]
pub(crate) struct QelArgs {
    pub programs: Vec<String>,
    pub program_files: Vec<String>,
    pub files: Vec<String>,
    pub initial: Vec<(String, Value)>,
    pub format: InputFormat,
    pub header: bool,
    pub awk: bool,
    pub hash_order: bool,
    pub allow_system: bool,
    pub help: bool,
}

impl Default for QelArgs {
    fn default() -> Self {
        Self {
            programs: Vec::new(),
            program_files: Vec::new(),
            files: Vec::new(),
            initial: Vec::new(),
            format: InputFormat::Text,
            header: false,
            awk: false,
            hash_order: false,
            allow_system: false,
            help: false,
        }
    }
}

/// Split qel's command line, respecting quotes. Single quotes are literal;
/// double quotes allow `\"` and `\\`; outside quotes a backslash escapes the
/// next character. This preserves program text for the qel lexer.
pub(crate) fn tokenize_qel_args(args: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = args.chars().peekable();
    let mut token_started = false;
    while let Some(c) = chars.next() {
        match quote {
            Some('"') => match c {
                '"' => quote = None,
                '\\' => match chars.next() {
                    Some('"') => current.push('"'),
                    Some('\\') => current.push('\\'),
                    Some(other) => {
                        current.push('\\');
                        current.push(other);
                    }
                    None => current.push('\\'),
                },
                _ => current.push(c),
            },
            Some(q) => {
                if c == q {
                    quote = None;
                } else {
                    current.push(c);
                }
            }
            None => match c {
                '"' | '\'' => {
                    quote = Some(c);
                    token_started = true;
                }
                '\\' => {
                    if let Some(next) = chars.next() {
                        current.push(next);
                        token_started = true;
                    }
                }
                ' ' | '\t' => {
                    if token_started {
                        parts.push(std::mem::take(&mut current));
                        token_started = false;
                    }
                }
                _ => {
                    current.push(c);
                    token_started = true;
                }
            },
        }
    }
    if token_started {
        parts.push(current);
    }
    parts
}

fn expand_escapes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Parse qel's arguments. Errors are translation keys, except file reading
/// failures which the command reports with the path attached.
pub(crate) fn parse_qel_args(args: &str) -> std::result::Result<QelArgs, String> {
    let parts = tokenize_qel_args(args);
    let mut parsed = QelArgs::default();
    let mut positionals = Vec::new();
    let mut i = 0usize;
    let mut flags_done = false;

    while i < parts.len() {
        let token = parts[i].clone();
        if flags_done {
            positionals.push(token);
            i += 1;
            continue;
        }
        if token == "--" {
            flags_done = true;
            i += 1;
            continue;
        }
        let split_inline =
            token.starts_with("--") || matches!(token.as_str(), "-F" | "-v" | "-f" | "-e" | "-h");
        let (flag, inline) = match token.split_once('=') {
            Some((flag, value)) if split_inline => (flag.to_string(), Some(value.to_string())),
            _ => (token.clone(), None),
        };
        let mut value = |name: &str| -> std::result::Result<String, String> {
            if let Some(value) = inline.clone() {
                return Ok(value);
            }
            if let Some(next) = parts.get(i + 1) {
                i += 1;
                Ok(next.clone())
            } else {
                Err(format!("{name}_needs_value"))
            }
        };
        match flag.as_str() {
            "-h" | "--help" => parsed.help = true,
            "-F" | "--field-separator" | "--fs" => {
                parsed.initial.push((
                    "FS".into(),
                    Value::Str(expand_escapes(&value("field_separator")?)),
                ));
            }
            "-v" | "--assign" => {
                let assignment = value("variable")?;
                let Some((name, value)) = assignment.split_once('=') else {
                    return Err("bad_variable".into());
                };
                if name.is_empty() {
                    return Err("bad_variable".into());
                }
                parsed
                    .initial
                    .push((name.to_string(), Value::input_string(expand_escapes(value))));
            }
            "-f" | "--file" => parsed.program_files.push(value("program_file")?),
            "-e" | "--program" => parsed.programs.push(value("program")?),
            "--csv" => parsed.format = InputFormat::Csv,
            "--tsv" => parsed.format = InputFormat::Tsv,
            "--json" => parsed.format = InputFormat::Json,
            "--json-lines" | "--jsonl" => parsed.format = InputFormat::JsonLines,
            "--header" => parsed.header = true,
            "--no-header" => parsed.header = false,
            "--awk" | "--awk-coercion" => parsed.awk = true,
            "--hash-order" => parsed.hash_order = true,
            "--allow-system" => parsed.allow_system = true,
            _ => {
                // Short flags with attached values: -F,, -vx=1, -fprog, -eprog.
                if let Some(rest) = token.strip_prefix("-F").filter(|r| !r.is_empty()) {
                    parsed
                        .initial
                        .push(("FS".into(), Value::Str(expand_escapes(rest))));
                } else if let Some(rest) = token.strip_prefix("-v").filter(|r| !r.is_empty()) {
                    let Some((name, value)) = rest.split_once('=') else {
                        return Err("bad_variable".into());
                    };
                    parsed
                        .initial
                        .push((name.to_string(), Value::input_string(expand_escapes(value))));
                } else if let Some(rest) = token.strip_prefix("-f").filter(|r| !r.is_empty()) {
                    parsed.program_files.push(rest.to_string());
                } else if let Some(rest) = token.strip_prefix("-e").filter(|r| !r.is_empty()) {
                    parsed.programs.push(rest.to_string());
                } else if token.starts_with('-') && token.len() > 1 {
                    return Err("unknown_flag".into());
                } else {
                    positionals.push(token);
                }
            }
        }
        i += 1;
    }

    if parsed.programs.is_empty() && parsed.program_files.is_empty() {
        if positionals.is_empty() {
            if !parsed.help {
                return Err("no_program".into());
            }
        } else {
            parsed.programs.push(positionals.remove(0));
        }
    }
    parsed.files = positionals;
    if !parsed.help {
        if parsed.programs.iter().all(|p| p.trim().is_empty()) && parsed.program_files.is_empty() {
            return Err("no_program".into());
        }
    }
    Ok(parsed)
}

fn print_qel_usage() {
    print_error(&t!("misc.qel.usage"));
    println!("  {}", t!("misc.qel.example1"));
    println!("  {}", t!("misc.qel.example2"));
    println!("  {}", t!("misc.qel.example3"));
    println!("  {}", t!("misc.qel.example4"));
}

fn load_sources(files: &[String]) -> Result<Vec<Source>, String> {
    if files.is_empty() {
        return Ok(match stdin::read_to_string() {
            Some(text) => vec![Source {
                name: "-".into(),
                text,
            }],
            // No files and no pipe: still run BEGIN/END, like an awk program
            // over an empty input stream.
            None => Vec::new(),
        });
    }
    let mut sources = Vec::new();
    let mut stdin_text: Option<String> = None;
    for file in files {
        if file == "-" {
            let text = if let Some(text) = stdin_text.clone() {
                text
            } else if let Some(text) = stdin::read_to_string() {
                stdin_text = Some(text.clone());
                text
            } else {
                String::new()
            };
            sources.push(Source {
                name: "-".into(),
                text,
            });
            continue;
        }
        let path = Path::new(file);
        let text = fs::read_to_string(path).map_err(|e| format!("{file}: {e}"))?;
        sources.push(Source {
            name: file.clone(),
            text,
        });
    }
    Ok(sources)
}

fn report_engine_error(source: &str, error: &QelError) {
    let detail = render_error(source, error);
    let key = match error.kind {
        ErrorKind::Parse => "misc.qel.parse_error",
        ErrorKind::Runtime => "misc.qel.runtime_error",
        ErrorKind::Input => "misc.qel.input_error",
    };
    print_error(&t!(key, detail));
}

pub fn cmd_qel(args: &str, _nav: &mut crate::navigator::Navigator) -> Result<bool> {
    let parsed = match parse_qel_args(args) {
        Ok(parsed) => parsed,
        Err(key) => {
            if key == "no_program" || key.ends_with("_needs_value") || key == "bad_variable" {
                print_qel_usage();
            } else if key == "unknown_flag" {
                print_error(&t!("misc.qel.unknown_flag"));
                print_qel_usage();
            } else {
                print_error(&t!("misc.qel.no_program"));
            }
            return Ok(false);
        }
    };
    if parsed.help {
        print_qel_usage();
        return Ok(false);
    }

    let mut program_text = parsed.programs.join("\n");
    for file in &parsed.program_files {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) => {
                print_error(&t!("misc.qel.program_file_error", file, e));
                return Ok(false);
            }
        };
        if !program_text.is_empty() {
            program_text.push('\n');
        }
        program_text.push_str(&text);
    }

    let program = match engine::parser::parse(&program_text, parsed.awk) {
        Ok(program) => program,
        Err(error) => {
            report_engine_error(&program_text, &error);
            return Ok(false);
        }
    };

    let sources = match load_sources(&parsed.files) {
        Ok(sources) => sources,
        Err(key) => {
            if key == "no_input" {
                print_error(&t!("misc.qel.no_input"));
            } else {
                print_error(&t!("misc.qel.input_file_error", key));
            }
            return Ok(false);
        }
    };

    let options = RunOptions {
        awk: parsed.awk,
        hash_order: parsed.hash_order,
        allow_system: parsed.allow_system,
        header: parsed.header,
        format: parsed.format,
        initial: parsed.initial,
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    match execute(program, &sources, options, &mut out) {
        Ok(code) => {
            let _ = out.flush();
            if code != 0 {
                crate::shell::pipeline::mark_failed();
            }
        }
        Err(error) => {
            let _ = out.flush();
            report_engine_error(&program_text, &error);
            crate::shell::pipeline::mark_failed();
        }
    }
    Ok(false)
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "qel",
    aliases: &[],
    help_topic: Some("qel"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_qel),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_program_and_files() {
        let parsed = parse_qel_args(r#"'$2 > 1 { print $1 }' a.txt b.txt"#).unwrap();
        assert_eq!(parsed.programs, vec!["$2 > 1 { print $1 }"]);
        assert_eq!(parsed.files, vec!["a.txt", "b.txt"]);
    }

    #[test]
    fn parses_program_flags_and_formats() {
        let parsed =
            parse_qel_args("-F, -v x=1 -e 'BEGIN { print x }' --csv --header data.csv").unwrap();
        assert_eq!(parsed.programs, vec!["BEGIN { print x }"]);
        assert_eq!(parsed.files, vec!["data.csv"]);
        assert_eq!(parsed.format, InputFormat::Csv);
        assert!(parsed.header);
        assert_eq!(parsed.initial[0].0, "FS");
        assert_eq!(parsed.initial[1].0, "x");
    }

    #[test]
    fn supports_attached_short_values() {
        let parsed = parse_qel_args("-F, -vx=2 -eBEGIN").unwrap();
        assert_eq!(parsed.programs, vec!["BEGIN"]);
        assert_eq!(parsed.initial[0].1.string(), ",");
        assert_eq!(parsed.initial[1].1.string(), "2");
    }

    #[test]
    fn double_quotes_keep_inner_quotes() {
        let parts = tokenize_qel_args(r#"'BEGIN { print "a b" }'"#);
        assert_eq!(parts, vec![r#"BEGIN { print "a b" }"#]);
        let parts = tokenize_qel_args(r#""BEGIN { print \"x\" }" test"#);
        assert_eq!(parts[0], r#"BEGIN { print "x" }"#);
        assert_eq!(parts[1], "test");
    }

    #[test]
    fn help_is_recognized_without_a_program() {
        assert!(parse_qel_args("--help").unwrap().help);
        assert_eq!(parse_qel_args("").unwrap_err(), "no_program");
    }
}
