//! `rnmf` — rename a file, including `*` patterns.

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

/// `rnmf <old> <new> [-f]` — rename one file, or every file matched by an
/// `<old>` pattern when `<new>` is a pattern too (`rnmf *.ntc.ral *.ntc_ral`).
/// The text the `*` captured in the old name is placed where `*` sits in the
/// new name, so `rnmf "* *.mp3" "*_*.mp3"` can rename names that contain
/// spaces. The flag form replaces text instead: `rnmf -s " " -rp "_" -e mp3`
/// renames every matching file in the current folder. Without `-f` an existing
/// target cancels the operation before anything is renamed; `-f`/`--force`
/// overwrites it.
pub(crate) fn cmd_rnmf(args: &str, nav: &mut Navigator) -> Result<bool> {
    let parsed = parse_rename_args(args);
    if let Some(search) = parsed.search.as_deref().filter(|text| !text.is_empty()) {
        rename_substitute(search, &parsed, nav);
        return Ok(false);
    }
    if parsed.operands.len() < 2 {
        print_error(&t!("misc.rnmf.missing"));
        println!("{}", t!("misc.rnmf.usage"));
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
        if !parsed.force {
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

/// `rnmf -s <text> [-rp <text>] [-e <ext,...>] [dir]`: replace `search` in the
/// name of every matching file, leaving each extension untouched.
fn rename_substitute(search: &str, parsed: &RenameArgs, nav: &Navigator) {
    if parsed.operands.len() > 1 {
        println!("{}", t!("misc.rnmf.usage"));
        return;
    }
    let dir = match parsed.operands.first() {
        Some(operand) => match resolve_file_operand(operand, nav) {
            Ok(path) => path,
            Err(_) => {
                print_error(&t!("misc.rnmf.not_exist", operand));
                return;
            }
        },
        None => nav.current_path().to_path_buf(),
    };
    if !dir.is_dir() {
        print_error(&t!("misc.rnmf.not_exist", dir.display()));
        return;
    }
    let replace = parsed.replace.clone().unwrap_or_default();
    match rename_substitute_pairs(&dir, false, search, &replace, &parsed.exts) {
        Ok(pairs) => apply_pairs(pairs, parsed.force, search, Some(&replace)),
        Err(RenamePatternError::NoMatch) => print_error(&t!("misc.rnmf.no_match", search)),
        Err(RenamePatternError::BadPattern) => {
            print_error(&t!("misc.rnmf.bad_pattern", search, replace))
        }
    }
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
            print_error(&t!("misc.rnmf.pattern_exists", dst.display(), pattern));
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
        match replace {
            Some(replace) => print_success(&t!("misc.rnmf.sub_done", done, pattern, replace)),
            None => print_success(&t!("misc.rnmf.pattern_done", done, pattern)),
        }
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

    #[test]
    fn rnmf_pattern_handles_names_with_spaces() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[
                ("good old day.mp3", "1"),
                ("music meme.mp3", "2"),
                ("music meme.mp4", "3"),
                ("keep.txt", "k"),
            ],
            &[],
        );
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmf(r#""* *.{mp3,mp4}" "*_*.{mp3,mp4}""#, &mut nav).is_ok());
        assert_eq!(std::fs::read("good_old day.mp3").unwrap(), b"1");
        assert_eq!(std::fs::read("music_meme.mp3").unwrap(), b"2");
        assert_eq!(std::fs::read("music_meme.mp4").unwrap(), b"3");
        assert!(!Path::new("good old day.mp3").exists());
        assert!(Path::new("keep.txt").exists());
    }

    #[test]
    fn rnmf_quoted_names_with_spaces_rename_one_file() {
        let _cwd =
            crate::utils::test_support::TempCwd::with_fixture(&[("good old day.mp3", "1")], &[]);
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmf(r#""good old day.mp3" "good_old_day.mp3""#, &mut nav).is_ok());
        assert_eq!(std::fs::read("good_old_day.mp3").unwrap(), b"1");
    }

    #[test]
    fn rnmf_flag_form_replaces_every_space_for_listed_extensions() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[
                ("good old day.mp3", "1"),
                ("music meme.mp3", "2"),
                ("notes about music.mp4", "3"),
                ("keep me.txt", "k"),
            ],
            &[],
        );
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmf(r#"-s " " -rp "_" -e "{mp3,mp4}""#, &mut nav).is_ok());
        assert_eq!(std::fs::read("good_old_day.mp3").unwrap(), b"1");
        assert_eq!(std::fs::read("music_meme.mp3").unwrap(), b"2");
        assert_eq!(std::fs::read("notes_about_music.mp4").unwrap(), b"3");
        assert!(Path::new("keep me.txt").exists());
    }

    #[test]
    fn rnmf_flag_form_accepts_a_target_directory() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[("Music/good old day.mp3", "1")],
            &["Music"],
        );
        let mut nav = Navigator::new().unwrap();
        assert!(cmd_rnmf(r#"-s " " -rp "_" Music"#, &mut nav).is_ok());
        assert_eq!(std::fs::read("Music/good_old_day.mp3").unwrap(), b"1");
    }
}
