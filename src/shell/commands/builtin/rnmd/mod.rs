//! `rnmd` — rename a directory, including `*` patterns.

pub(crate) mod help;

use crate::navigator::Navigator;
use crate::output::{print_error, print_success};
use crate::shell::helpers::resolve_file_operand;
use crate::t;
use anyhow::Result;
use std::path::{Path, PathBuf};

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use super::super::support::file_ops::{
    expand_rename_pairs, parse_rename_args, rename_substitute_pairs, same_file, RenameArgs,
    RenamePatternError,
};

/// `rnmd <old> <new> [-f]` — rename one directory, or every directory matched
/// by an `<old>` pattern when `<new>` is a pattern too
/// (`rnmd *.old *.new`). The text the `*` captured in the old name is placed
/// where `*` sits in the new name, so `rnmd "* *" "*_*"` can rename folder
/// names that contain spaces. The flag form replaces text instead:
/// `rnmd -s " " -rp "_"` renames every folder in the current directory.
/// Without `-f` an existing target cancels the operation before anything is
/// renamed; `-f`/`--force` overwrites it.
pub(crate) fn cmd_rnmd(args: &str, nav: &mut Navigator) -> Result<bool> {
    let parsed = parse_rename_args(args);
    if let Some(search) = parsed.search.as_deref().filter(|text| !text.is_empty()) {
        rename_substitute(search, &parsed, nav);
        return Ok(false);
    }
    if parsed.operands.len() < 2 {
        print_error(&t!("misc.rnmd.missing"));
        println!("{}", t!("misc.rnmd.usage"));
        return Ok(false);
    }
    let old = parsed.operands[0].as_str();
    let new = parsed.operands[1].as_str();
    if old.contains('*') {
        rename_pattern(old, new, parsed.force, nav);
        return Ok(false);
    }

    let old_path = Path::new(old);
    let new_path = Path::new(new);
    if !old_path.exists() {
        print_error(&t!("misc.rnmd.not_exist", old));
        return Ok(false);
    }
    if !old_path.is_dir() {
        print_error(&t!("misc.rnmd.not_dir", old));
        return Ok(false);
    }
    if same_file(old_path, new_path) {
        print_error(&t!("misc.rnmd.same", old));
        return Ok(false);
    }
    if new_path.exists() {
        if !parsed.force {
            print_error(&t!("misc.rnmd.exists", new));
            return Ok(false);
        }
        if std::fs::remove_dir_all(new_path).is_err() {
            print_error(&t!("misc.rnmd.clear_failed", new));
            return Ok(false);
        }
    }
    match std::fs::rename(old_path, new_path) {
        Ok(()) => print_success(&t!("misc.rnmd.renamed", old, new)),
        Err(e) => print_error(&t!("misc.rnmd.error", e)),
    }
    Ok(false)
}

/// `rnmd -s <text> [-rp <text>] [dir]`: replace `search` in every folder name
/// under `dir` (the current folder by default).
fn rename_substitute(search: &str, parsed: &RenameArgs, nav: &Navigator) {
    if parsed.operands.len() > 1 {
        println!("{}", t!("misc.rnmd.usage"));
        return;
    }
    let dir = match parsed.operands.first() {
        Some(operand) => match resolve_file_operand(operand, nav) {
            Ok(path) => path,
            Err(_) => {
                print_error(&t!("misc.rnmd.not_exist", operand));
                return;
            }
        },
        None => nav.current_path().to_path_buf(),
    };
    if !dir.is_dir() {
        print_error(&t!("misc.rnmd.not_exist", dir.display()));
        return;
    }
    let replace = parsed.replace.clone().unwrap_or_default();
    match rename_substitute_pairs(&dir, true, search, &replace, &parsed.exts) {
        Ok(pairs) => apply_pairs(pairs, parsed.force, search, Some(&replace)),
        Err(RenamePatternError::NoMatch) => print_error(&t!("misc.rnmd.no_match", search)),
        Err(RenamePatternError::BadPattern) => {
            print_error(&t!("misc.rnmd.bad_pattern", search, replace))
        }
    }
}

/// `rnmd <pattern> <pattern> [-f]`: expand `<old>` into a batch, refuse the
/// whole batch when any target exists and `-f` was not given, then rename.
fn rename_pattern(old: &str, new: &str, force: bool, nav: &Navigator) {
    if !new.contains('*') {
        print_error(&t!("misc.rnmd.pattern_new", old, new));
        return;
    }
    let pairs = match expand_rename_pairs(old, new, true, nav) {
        Ok(pairs) => pairs,
        Err(RenamePatternError::NoMatch) => {
            print_error(&t!("misc.rnmd.no_match", old));
            return;
        }
        Err(RenamePatternError::BadPattern) => {
            print_error(&t!("misc.rnmd.bad_pattern", old, new));
            return;
        }
    };
    apply_pairs(pairs, force, old, None);
}

/// Rename one expanded batch. `pattern` labels the operation in messages; when
/// `replace` is set the batch came from the substitution form.
fn apply_pairs(pairs: Vec<(PathBuf, PathBuf)>, force: bool, pattern: &str, replace: Option<&str>) {
    if !force {
        // A pair that maps onto itself is a no-op, so it is not a conflict.
        if let Some((_, dst)) = pairs
            .iter()
            .find(|(src, dst)| !same_file(src, dst) && dst.exists())
        {
            print_error(&t!("misc.rnmd.pattern_exists", dst.display(), pattern));
            return;
        }
    }
    let mut done = 0usize;
    for (src, dst) in &pairs {
        if same_file(src, dst) {
            continue;
        }
        if dst.exists() && std::fs::remove_dir_all(dst).is_err() {
            print_error(&t!("misc.rnmd.clear_failed", dst.display()));
            continue;
        }
        match std::fs::rename(src, dst) {
            Ok(()) => done += 1,
            Err(e) => print_error(&t!("misc.rnmd.error", e)),
        }
    }
    if done > 0 {
        match replace {
            Some(replace) => print_success(&t!("misc.rnmd.sub_done", done, pattern, replace)),
            None => print_success(&t!("misc.rnmd.pattern_done", done, pattern)),
        }
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "rnmd",
    aliases: &[],
    help_topic: Some("rnmd"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_rnmd),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rnmd_pattern_renames_every_match() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[("one.old/keep.txt", "1"), ("note.txt", "n")],
            &["one.old", "two.old"],
        );
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmd("*.old *.new", &mut nav).is_ok());
        assert_eq!(std::fs::read("one.new/keep.txt").unwrap(), b"1");
        assert!(Path::new("two.new").is_dir());
        assert!(!Path::new("one.old").exists());
        assert!(Path::new("note.txt").exists());
    }

    #[test]
    fn rnmd_pattern_cancels_whole_batch_on_existing_target() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[("one.old/keep.txt", "1")],
            &["one.old", "two.old", "two.new"],
        );
        let mut nav = Navigator::new().unwrap();
        // `two.new` already exists → nothing at all is renamed.
        assert!(cmd_rnmd("*.old *.new", &mut nav).is_ok());
        assert!(Path::new("one.old/keep.txt").exists());
        assert!(!Path::new("one.new").exists());
        // `-f` replaces the existing directory and finishes the batch.
        assert!(cmd_rnmd("*.old *.new -f", &mut nav).is_ok());
        assert_eq!(std::fs::read("one.new/keep.txt").unwrap(), b"1");
        assert!(Path::new("two.new").is_dir());
        assert!(!Path::new("one.old").exists());
    }

    #[test]
    fn rnmd_pattern_requires_a_pattern_new_name() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(&[], &["one.old"]);
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmd("*.old fixed", &mut nav).is_ok());
        assert!(Path::new("one.old").is_dir());
        assert!(!Path::new("fixed").exists());
    }

    #[test]
    fn rnmd_pattern_handles_names_with_spaces() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[],
            &["my music", "old photos", "keep"],
        );
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmd(r#""* *" "*_*""#, &mut nav).is_ok());
        assert!(Path::new("my_music").is_dir());
        assert!(Path::new("old_photos").is_dir());
        assert!(Path::new("keep").is_dir());
    }

    #[test]
    fn rnmd_flag_form_replaces_every_space() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[("my music/track one.mp3", "1")],
            &["my music", "old photos", "keep"],
        );
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmd(r#"-s " " -rp "_""#, &mut nav).is_ok());
        assert_eq!(std::fs::read("my_music/track one.mp3").unwrap(), b"1");
        assert!(Path::new("old_photos").is_dir());
        assert!(Path::new("keep").is_dir());
    }
}
