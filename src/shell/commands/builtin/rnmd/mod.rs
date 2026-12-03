//! `rnmd` — rename a directory, including `*` patterns.

pub(crate) mod help;

use crate::navigator::Navigator;
use crate::output::{print_error, print_success};
use crate::t;
use anyhow::Result;
use std::path::Path;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use super::super::support::file_ops::{
    expand_rename_pairs, parse_mv_args, same_file, RenamePatternError,
};

/// `rnmd <old> <new> [-f]` — rename one directory, or every directory matched
/// by an `<old>` pattern when `<new>` is a pattern too
/// (`rnmd *.old *.new`). The text the `*` captured in the old name is placed
/// where `*` sits in the new name. Without `-f` an existing target cancels
/// the operation before anything is renamed; `-f`/`--force` overwrites it.
pub(crate) fn cmd_rnmd(args: &str, nav: &mut Navigator) -> Result<bool> {
    let (operands, force) = parse_mv_args(args);
    if operands.len() < 2 {
        print_error(&t!("misc.rnmd.missing"));
        println!("{}", t!("misc.rnmd.usage"));
        return Ok(false);
    }
    let old = operands[0].as_str();
    let new = operands[1].as_str();
    if old.contains('*') {
        rename_pattern(old, new, force, nav);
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
        if !force {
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
    if !force {
        // A pair that maps onto itself is a no-op, so it is not a conflict.
        if let Some((_, dst)) = pairs
            .iter()
            .find(|(src, dst)| !same_file(src, dst) && dst.exists())
        {
            print_error(&t!("misc.rnmd.pattern_exists", dst.display(), old));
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
        print_success(&t!("misc.rnmd.pattern_done", done, old));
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
}
