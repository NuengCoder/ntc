//! `rnmf` — rename a file, including `*` patterns.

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

/// `rnmf <old> <new> [-f]` — rename one file, or every file matched by an
/// `<old>` pattern when `<new>` is a pattern too (`rnmf *.ntc.ral *.ntc_ral`).
/// The text the `*` captured in the old name is placed where `*` sits in the
/// new name. Without `-f` an existing target cancels the operation before
/// anything is renamed; `-f`/`--force` overwrites it.
pub(crate) fn cmd_rnmf(args: &str, nav: &mut Navigator) -> Result<bool> {
    let (operands, force) = parse_mv_args(args);
    if operands.len() < 2 {
        print_error(&t!("misc.rnmf.missing"));
        println!("{}", t!("misc.rnmf.usage"));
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
        print_error(&t!("misc.rnmf.not_exist", old));
        return Ok(false);
    }
    if old_path.is_dir() {
        print_error(&t!("misc.rnmf.is_dir", old));
        return Ok(false);
    }
    if same_file(old_path, new_path) {
        print_error(&t!("misc.rnmf.same", old));
        return Ok(false);
    }
    if new_path.exists() {
        if !force {
            print_error(&t!("misc.rnmf.exists", new));
            return Ok(false);
        }
        if new_path.is_dir() {
            print_error(&t!("misc.rnmf.cannot_overwrite_dir", new));
            return Ok(false);
        }
        if std::fs::remove_file(new_path).is_err() {
            print_error(&t!("misc.rnmf.clear_failed", new));
            return Ok(false);
        }
    }
    match std::fs::rename(old_path, new_path) {
        Ok(()) => print_success(&t!("misc.rnmf.renamed", old, new)),
        Err(e) => print_error(&t!("misc.rnmf.error", e)),
    }
    Ok(false)
}

/// `rnmf <pattern> <pattern> [-f]`: expand `<old>` into a batch, refuse the
/// whole batch when any target exists and `-f` was not given, then rename.
fn rename_pattern(old: &str, new: &str, force: bool, nav: &Navigator) {
    if !new.contains('*') {
        print_error(&t!("misc.rnmf.pattern_new", old, new));
        return;
    }
    let pairs = match expand_rename_pairs(old, new, false, nav) {
        Ok(pairs) => pairs,
        Err(RenamePatternError::NoMatch) => {
            print_error(&t!("misc.rnmf.no_match", old));
            return;
        }
        Err(RenamePatternError::BadPattern) => {
            print_error(&t!("misc.rnmf.bad_pattern", old, new));
            return;
        }
    };
    if !force {
        // A pair that maps onto itself is a no-op, so it is not a conflict.
        if let Some((_, dst)) = pairs
            .iter()
            .find(|(src, dst)| !same_file(src, dst) && dst.exists())
        {
            print_error(&t!("misc.rnmf.pattern_exists", dst.display(), old));
            return;
        }
    }
    let mut done = 0usize;
    for (src, dst) in &pairs {
        if same_file(src, dst) {
            continue;
        }
        if dst.exists() {
            if dst.is_dir() {
                print_error(&t!("misc.rnmf.cannot_overwrite_dir", dst.display()));
                continue;
            }
            if std::fs::remove_file(dst).is_err() {
                print_error(&t!("misc.rnmf.clear_failed", dst.display()));
                continue;
            }
        }
        match std::fs::rename(src, dst) {
            Ok(()) => done += 1,
            Err(e) => print_error(&t!("misc.rnmf.error", e)),
        }
    }
    if done > 0 {
        print_success(&t!("misc.rnmf.pattern_done", done, old));
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "rnmf",
    aliases: &[],
    help_topic: Some("rnmf"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_rnmf),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rnmf_pattern_renames_every_match() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[
                ("one.ntc.ral", "1"),
                ("two.ntc.ral", "2"),
                ("keep.txt", "k"),
            ],
            &[],
        );
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmf("*.ntc.ral *.ntc_ral", &mut nav).is_ok());
        assert_eq!(std::fs::read("one.ntc_ral").unwrap(), b"1");
        assert_eq!(std::fs::read("two.ntc_ral").unwrap(), b"2");
        assert!(!Path::new("one.ntc.ral").exists());
        assert!(!Path::new("two.ntc.ral").exists());
        assert!(Path::new("keep.txt").exists());
    }

    #[test]
    fn rnmf_pattern_cancels_whole_batch_on_existing_target() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[
                ("one.ntc.ral", "1"),
                ("two.ntc.ral", "2"),
                ("two.ntc_ral", "old"),
            ],
            &[],
        );
        let mut nav = Navigator::new().unwrap();
        // `two.ntc_ral` already exists → nothing at all is renamed.
        assert!(cmd_rnmf("*.ntc.ral *.ntc_ral", &mut nav).is_ok());
        assert!(Path::new("one.ntc.ral").exists());
        assert!(Path::new("two.ntc.ral").exists());
        assert!(!Path::new("one.ntc_ral").exists());
        assert_eq!(std::fs::read("two.ntc_ral").unwrap(), b"old");
        // `-f` overwrites the target and finishes the batch.
        assert!(cmd_rnmf("*.ntc.ral *.ntc_ral -f", &mut nav).is_ok());
        assert_eq!(std::fs::read("one.ntc_ral").unwrap(), b"1");
        assert_eq!(std::fs::read("two.ntc_ral").unwrap(), b"2");
    }

    #[test]
    fn rnmf_pattern_requires_a_pattern_new_name() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(&[("a.ntc.ral", "a")], &[]);
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmf("*.ntc.ral fixed.ral", &mut nav).is_ok());
        assert!(Path::new("a.ntc.ral").exists());
        assert!(!Path::new("fixed.ral").exists());
    }

    #[test]
    fn rnmf_force_overwrites_single_target() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[("a.txt", "new"), ("b.txt", "old")],
            &[],
        );
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmf("a.txt b.txt", &mut nav).is_ok());
        assert_eq!(std::fs::read("b.txt").unwrap(), b"old");
        assert!(cmd_rnmf("a.txt b.txt -f", &mut nav).is_ok());
        assert_eq!(std::fs::read("b.txt").unwrap(), b"new");
        assert!(!Path::new("a.txt").exists());
    }
}
