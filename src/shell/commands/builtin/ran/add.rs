//! `ran add <target> [-c <cmd>] [-d <deps>] [-os <platforms>] [-g <cmd>] [-b <cmd>] [-m <comment>]`
//! `ran edit <target> [-c <cmd>] [-d <deps>] [-os <platforms>] [-g <cmd>] [-b <cmd>] [-m <comment>]`
//!
//! `add` creates a target or updates the fields that were passed; `edit` does
//! the same but the target must already exist. The TOML file is edited in
//! place with `toml_edit`, so the comments written by `ran init` (and any the
//! user added) survive; JSON and YAML are re-rendered from the parsed ranfile,
//! exactly like `ran fmt`.

use crate::navigator::Navigator;
use crate::output::{print_error, print_success};
use crate::t;
use anyhow::{anyhow, bail, Result};
use std::path::Path;
use toml_edit::{DocumentMut, Item, Table};

use super::ranfile::parser;
use super::ranfile::platform;
use super::ranfile::types::{RanFormat, RanTarget};

/// Parsed `ran add` / `ran edit` command line. `None` means "not passed",
/// which is what makes updates keep the fields the user did not mention.
#[derive(Debug, Default, PartialEq)]
struct AddArgs {
    name: String,
    cmd: Option<String>,
    deps: Option<Vec<String>>,
    os: Option<Vec<String>>,
    good: Option<String>,
    bad: Option<String>,
    comment: Option<String>,
}

impl AddArgs {
    /// True when the line carries at least one field to write.
    fn changes_something(&self) -> bool {
        self.cmd.is_some()
            || self.deps.is_some()
            || self.os.is_some()
            || self.good.is_some()
            || self.bad.is_some()
            || self.comment.is_some()
    }
}

/// Which subcommand is running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Create the target when it is missing.
    Add,
    /// Refuse a target that does not exist yet.
    Edit,
}

pub(super) fn cmd_ran_add(args: &str, nav: &mut Navigator) -> Result<bool> {
    run(args, nav, Mode::Add)
}

pub(super) fn cmd_ran_edit(args: &str, nav: &mut Navigator) -> Result<bool> {
    run(args, nav, Mode::Edit)
}

fn run(args: &str, nav: &mut Navigator, mode: Mode) -> Result<bool> {
    let cwd = nav.current_path().to_path_buf();
    let parsed = match parse_target_args(args, mode) {
        Ok(parsed) => parsed,
        Err(e) => {
            print_error(&e.to_string());
            return Ok(false);
        }
    };

    let Some((path, fmt)) = parser::resolve(&cwd) else {
        print_error(&t!(
            "ran.add_no_file",
            parser::ranfile_names(),
            cwd.display()
        ));
        return Ok(false);
    };

    let mut ranfile = parser::parse_file(&path)?;
    let existing = ranfile.targets.get(&parsed.name).cloned();
    match mode {
        Mode::Add => {
            if existing.is_none() && parsed.cmd.is_none() {
                print_error(&t!("ran.add_cmd_required", parsed.name));
                return Ok(false);
            }
        }
        Mode::Edit => {
            if existing.is_none() {
                print_error(&t!("ran.edit_no_target", parsed.name, parsed.name));
                return Ok(false);
            }
            if !parsed.changes_something() {
                print_error(&t!("ran.edit_no_flags"));
                return Ok(false);
            }
        }
    }

    let mut target = existing.clone().unwrap_or_default();
    apply_target(&mut target, &parsed);
    let is_new = existing.is_none();
    ranfile.targets.insert(parsed.name.clone(), target);

    match fmt {
        RanFormat::Toml => write_toml(&path, &parsed, is_new)?,
        RanFormat::Json | RanFormat::Yaml => {
            let body = parser::render(&ranfile, fmt)?;
            crate::utils::atomic_write::write_atomic_str(&path, &body)?;
        }
    }

    let key = match (mode, is_new) {
        (Mode::Edit, _) => "ran.edited",
        (Mode::Add, true) => "ran.added",
        (Mode::Add, false) => "ran.updated",
    };
    print_success(&t!(key, parsed.name));
    Ok(false)
}

/// Copy the fields that were passed onto `target`; fields that were not
/// passed keep their current value. Split out so updates are testable
/// without a ranfile or a navigator.
fn apply_target(target: &mut RanTarget, parsed: &AddArgs) {
    if let Some(ref cmd) = parsed.cmd {
        target.cmd = cmd.clone();
    }
    if let Some(ref deps) = parsed.deps {
        target.deps = deps.clone();
    }
    if let Some(ref os) = parsed.os {
        target.os = os.clone();
    }
    if let Some(ref good) = parsed.good {
        target.good = good.clone();
    }
    if let Some(ref bad) = parsed.bad {
        target.bad = bad.clone();
    }
    if let Some(ref comment) = parsed.comment {
        target.comment = comment.clone();
    }
}

/// Split on whitespace outside single/double quotes. Quotes are dropped, so
/// `-c="echo hi"` becomes `-c=echo hi` and stays one token.
fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut has = false;
    for ch in input.chars() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                } else {
                    current.push(ch);
                    has = true;
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                    has = true;
                } else if ch.is_whitespace() {
                    if has {
                        tokens.push(std::mem::take(&mut current));
                        has = false;
                    }
                } else {
                    current.push(ch);
                    has = true;
                }
            }
        }
    }
    if has {
        tokens.push(current);
    }
    tokens
}

#[cfg(test)]
fn parse_add(input: &str) -> Result<AddArgs> {
    parse_target_args(input, Mode::Add)
}

fn parse_target_args(input: &str, mode: Mode) -> Result<AddArgs> {
    let usage = match mode {
        Mode::Add => "ran.add_usage",
        Mode::Edit => "ran.edit_usage",
    };
    let tokens = tokenize(input);
    if tokens.is_empty() {
        bail!("{}", t!(usage));
    }

    let mut out = AddArgs::default();
    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];
        let (flag, inline) = match token.split_once('=') {
            Some((flag, value)) if flag.starts_with('-') => (flag, Some(value.to_string())),
            _ => (token.as_str(), None),
        };

        match flag {
            "-c" | "--cmd" => out.cmd = Some(value_for(&tokens, &mut i, inline, usage)?),
            "-d" | "--deps" => out.deps = Some(list(&value_for(&tokens, &mut i, inline, usage)?)),
            "-os" | "--os" => {
                out.os = Some(os_list(&value_for(&tokens, &mut i, inline, usage)?)?);
            }
            "-g" | "--good" => out.good = Some(value_for(&tokens, &mut i, inline, usage)?),
            "-b" | "--bad" => out.bad = Some(value_for(&tokens, &mut i, inline, usage)?),
            "-m" | "--comment" | "--message" => {
                out.comment = Some(value_for(&tokens, &mut i, inline, usage)?)
            }
            _ if flag.starts_with('-') => bail!("{}", t!("ran.add_unknown_flag", flag)),
            _ => {
                if !out.name.is_empty() {
                    bail!("{}", t!("ran.add_unexpected", token));
                }
                out.name = token.clone();
            }
        }
        i += 1;
    }

    if out.name.is_empty() {
        bail!("{}", t!(usage));
    }
    if parser::RESERVED_TARGET_NAMES.contains(&out.name.as_str()) {
        bail!("{}", t!("ran.add_reserved_name", out.name));
    }
    if let Some(ref cmd) = out.cmd {
        if cmd.trim().is_empty() {
            bail!("{}", t!(usage));
        }
    }
    Ok(out)
}

/// Inline `--flag=value`, or the next token.
fn value_for(
    tokens: &[String],
    i: &mut usize,
    inline: Option<String>,
    usage: &str,
) -> Result<String> {
    if let Some(value) = inline {
        return Ok(value);
    }
    if *i + 1 >= tokens.len() {
        bail!("{}", t!(usage));
    }
    *i += 1;
    Ok(tokens[*i].clone())
}

/// Comma-separated list, trimmed and de-duplicated in the order given.
fn list(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if !out.iter().any(|seen| seen == item) {
            out.push(item.to_string());
        }
    }
    out
}

/// `os` list with every platform spelling canonicalized. `any` clears the
/// restriction (empty list), a typo is refused with the accepted spellings.
fn os_list(raw: &str) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for tag in list(raw) {
        match platform::canonical(&tag) {
            Some(name) => {
                if !out.contains(&name) {
                    out.push(name);
                }
            }
            None if platform::is_any(&tag) => return Ok(Vec::new()),
            None => bail!("{}", t!("ran.add_unknown_os", tag, platform::accepted())),
        }
    }
    Ok(out)
}

fn write_toml(path: &Path, parsed: &AddArgs, is_new: bool) -> Result<()> {
    let text = std::fs::read_to_string(path)?;
    let mut doc: DocumentMut = text
        .parse()
        .map_err(|e: toml_edit::TomlError| anyhow!("{}", t!("ran.add_invalid_toml", e)))?;

    if !doc.contains_key("targets") {
        doc.insert("targets", Item::Table(Table::new()));
    }
    let targets = doc["targets"]
        .as_table_mut()
        .ok_or_else(|| anyhow!("{}", t!("ran.add_targets_not_table")))?;
    targets.set_implicit(false);

    let item = targets
        .entry(&parsed.name)
        .or_insert(Item::Table(Table::new()));
    let table = item
        .as_table_mut()
        .ok_or_else(|| anyhow!("{}", t!("ran.add_target_not_table", parsed.name)))?;
    table.set_implicit(false);

    match parsed.deps {
        Some(ref deps) => set_list(table, "deps", deps),
        None if is_new => set_list(table, "deps", &[]),
        None => {}
    }
    if let Some(ref cmd) = parsed.cmd {
        table.insert("cmd", toml_edit::value(cmd.as_str()));
    }
    if let Some(ref os) = parsed.os {
        if os.is_empty() {
            table.remove("os");
        } else {
            set_list(table, "os", os);
        }
    }
    set_hook(table, "good", &parsed.good);
    set_hook(table, "bad", &parsed.bad);
    set_hook(table, "comment", &parsed.comment);

    crate::utils::atomic_write::write_atomic_str(path, &doc.to_string())?;
    Ok(())
}

fn set_list(table: &mut Table, key: &str, values: &[String]) {
    let mut array = toml_edit::Array::new();
    for value in values {
        array.push(value.as_str());
    }
    table.insert(key, toml_edit::value(array));
}

/// Optional string fields (`good`, `bad`, `comment`) are omitted when empty;
/// passing an empty value removes the key.
fn set_hook(table: &mut Table, key: &str, value: &Option<String>) {
    match value {
        Some(v) if !v.trim().is_empty() => {
            table.insert(key, toml_edit::value(v.as_str()));
        }
        Some(_) => {
            table.remove(key);
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_values_stay_one_token() {
        assert_eq!(
            tokenize(r#"build -c="cargo build" -d="lint, test""#),
            vec!["build", "-c=cargo build", "-d=lint, test"]
        );
        assert_eq!(
            tokenize(r#"build --cmd "echo hi" -os windows,linux"#),
            vec!["build", "--cmd", "echo hi", "-os", "windows,linux"]
        );
    }

    #[test]
    fn update_touches_only_the_flags_that_were_passed() {
        let mut target = RanTarget {
            cmd: "old".into(),
            deps: vec!["lint".into()],
            os: vec!["linux".into()],
            good: "ok".into(),
            bad: "fail".into(),
            ..RanTarget::default()
        };
        let parsed = parse_add("build -d=\"test, lint\"").unwrap();
        apply_target(&mut target, &parsed);
        assert_eq!(target.cmd, "old");
        assert_eq!(target.deps, vec!["test".to_string(), "lint".to_string()]);
        assert_eq!(target.os, vec!["linux".to_string()]);
        assert_eq!(target.good, "ok");
        assert_eq!(target.bad, "fail");

        let parsed = parse_add("build -c=\"cargo build\"").unwrap();
        apply_target(&mut target, &parsed);
        assert_eq!(target.cmd, "cargo build");
        assert_eq!(target.deps, vec!["test".to_string(), "lint".to_string()]);
    }

    #[test]
    fn toml_edit_keeps_user_comments() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("NTCRANFILE.toml");
        std::fs::write(
            &path,
            "# my project\n[targets.build]\n# build me\ndeps = []\ncmd = \"old\"\n\n[targets.other]\n# keep me\ncmd = \"echo hi\"\n",
        )
        .unwrap();
        let parsed = parse_add("build -c=\"new\" -d=\"other\"").unwrap();
        write_toml(&path, &parsed, false).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("# my project"), "{text}");
        assert!(text.contains("# keep me"), "{text}");
        let back = parser::parse_file(&path).unwrap();
        assert_eq!(back.targets["build"].cmd, "new");
        assert_eq!(back.targets["build"].deps, vec!["other".to_string()]);
    }

    #[test]
    fn every_flag_is_parsed_in_any_order() {
        let parsed = parse_add(
            r#"build -d="lint,test" --os="windows,linux" -g="echo ok" -b="echo bad" -c="cargo build" -m="release build""#,
        )
        .unwrap();
        assert_eq!(parsed.name, "build");
        assert_eq!(parsed.cmd.as_deref(), Some("cargo build"));
        assert_eq!(parsed.deps, Some(vec!["lint".into(), "test".into()]));
        assert_eq!(parsed.os, Some(vec!["windows".into(), "linux".into()]));
        assert_eq!(parsed.good.as_deref(), Some("echo ok"));
        assert_eq!(parsed.bad.as_deref(), Some("echo bad"));
        assert_eq!(parsed.comment.as_deref(), Some("release build"));
    }

    #[test]
    fn comment_accepts_both_spellings_and_is_a_change() {
        assert_eq!(
            parse_add(r#"build -c=x -m "compile everything""#)
                .unwrap()
                .comment
                .as_deref(),
            Some("compile everything")
        );
        assert_eq!(
            parse_add(r#"build --comment="two words""#)
                .unwrap()
                .comment
                .as_deref(),
            Some("two words")
        );
        assert_eq!(
            parse_add(r#"build --message "via message""#)
                .unwrap()
                .comment
                .as_deref(),
            Some("via message")
        );
        // A comment alone is a reason to edit.
        let parsed = parse_target_args(r#"build -m "just a note""#, Mode::Edit).unwrap();
        assert!(parsed.changes_something());
    }

    #[test]
    fn comment_round_trips_and_an_empty_value_removes_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("NTCRANFILE.toml");
        std::fs::write(&path, "[targets.build]\ncmd = \"old\"\n").unwrap();

        let parsed = parse_add(r#"build -m "release build""#).unwrap();
        write_toml(&path, &parsed, false).unwrap();
        assert_eq!(
            parser::parse_file(&path).unwrap().targets["build"].comment,
            "release build"
        );
        // The other fields are untouched by a comment-only update.
        assert_eq!(
            parser::parse_file(&path).unwrap().targets["build"].cmd,
            "old"
        );

        let parsed = parse_target_args("build -m \"\"", Mode::Edit).unwrap();
        write_toml(&path, &parsed, false).unwrap();
        assert!(parser::parse_file(&path).unwrap().targets["build"]
            .comment
            .is_empty());
        assert!(!std::fs::read_to_string(&path).unwrap().contains("comment"));
    }

    #[test]
    fn short_flags_and_inline_values_work() {
        let parsed = parse_add(r#"b -c=cargo -d=lint -os=linux"#).unwrap();
        assert_eq!(parsed.name, "b");
        assert_eq!(parsed.cmd.as_deref(), Some("cargo"));
        assert_eq!(parsed.deps, Some(vec!["lint".into()]));
        assert_eq!(parsed.os, Some(vec!["linux".into()]));
    }

    #[test]
    fn lists_are_trimmed_and_deduplicated() {
        assert_eq!(
            list(" a, b ,a, ,c "),
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
    }

    #[test]
    fn os_spellings_are_canonicalized_and_typos_refused() {
        assert_eq!(os_list("win,osx,win64").unwrap(), vec!["windows", "mac"]);
        assert!(os_list("any").unwrap().is_empty());
        assert!(os_list("plan9").is_err());
    }

    #[test]
    fn edit_reports_the_edit_usage_for_an_empty_line() {
        let err = parse_target_args("", Mode::Edit).unwrap_err().to_string();
        assert!(err.contains("ran edit"), "{err}");
    }

    #[test]
    fn a_target_edit_without_flags_changes_nothing() {
        let parsed = parse_target_args("build", Mode::Edit).unwrap();
        assert!(!parsed.changes_something());
        let parsed = parse_target_args(r#"build -g="echo ok""#, Mode::Edit).unwrap();
        assert!(parsed.changes_something());
        let parsed = parse_add("build").unwrap();
        assert!(!parsed.changes_something());
    }

    #[test]
    fn edit_keeps_the_fields_it_did_not_receive() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("NTCRANFILE.toml");
        std::fs::write(
            &path,
            "[targets.build]\ndeps = [\"lint\"]\ncmd = \"old\"\ngood = \"ok\"\n\n[targets.lint]\ncmd = \"true\"\n\n[targets.test]\ncmd = \"true\"\n",
        )
        .unwrap();
        let parsed = parse_target_args(r#"build -d="test""#, Mode::Edit).unwrap();
        write_toml(&path, &parsed, false).unwrap();

        let back = parser::parse_file(&path).unwrap();
        assert_eq!(back.targets["build"].cmd, "old");
        assert_eq!(back.targets["build"].deps, vec!["test".to_string()]);
        assert_eq!(back.targets["build"].good, "ok");
    }

    #[test]
    fn reserved_and_missing_names_are_refused() {
        assert!(parse_add("add -c=x").is_err());
        assert!(parse_add("-c=x").is_err());
        assert!(parse_add("").is_err());
    }

    #[test]
    fn unknown_flags_and_extra_arguments_are_refused() {
        assert!(parse_add("build --wat=1").is_err());
        assert!(parse_add("build extra").is_err());
        assert!(parse_add("build -c").is_err());
        assert!(parse_add("build -c=  ").is_err());
    }
}
