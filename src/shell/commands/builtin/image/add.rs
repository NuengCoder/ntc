//! `image add` — copy image files into the shell's current directory.

use super::is_image_file;
use crate::navigator::Navigator;
use crate::output::{print_error, print_success};
use crate::shell::commands::support::file_ops::{
    copy_path, expand_operand_pattern, same_file, split_args,
};
use crate::shell::helpers::resolve_file_operand;
use crate::t;
use anyhow::Result;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// `image add <images|@tp/images ...>` copies each image to the current
/// directory. Operands may be separated by spaces, commas or both, and quoted
/// paths keep their spaces; `*` patterns expand like `cp`/`mv` sources. A
/// source already directly inside the current directory is a no-op. Existing
/// target names are never overwritten.
pub(crate) fn cmd_image_add(args: &str, nav: &mut Navigator) -> Result<bool> {
    let mut inputs = parse_image_inputs(args);
    // `cat list.txt | image add` and `ls *.png | image add`: the piped text is
    // an operand list, exactly as if it had been typed after the command.
    if let Some(piped) = crate::shell::stdin::read_to_string() {
        inputs.extend(parse_image_inputs(&piped));
    }
    if inputs.is_empty() {
        print_error(&t!("cmd.image.add_missing"));
        println!("{}", t!("cmd.image.usage"));
        return Ok(false);
    }

    let cwd = nav.current_path().to_path_buf();
    let mut sources = Vec::new();
    let mut seen = HashSet::new();
    for input in inputs {
        if input.contains('*') {
            let matches = expand_operand_pattern(&input, nav);
            if matches.is_empty() {
                print_error(&t!("cmd.image.add_no_match", &input));
                continue;
            }
            for src in matches {
                push_unique_source(&mut sources, &mut seen, &src);
            }
            continue;
        }

        let src = match resolve_file_operand(&input, nav) {
            Ok(path) => path,
            Err(_) => continue,
        };
        if !src.exists() {
            print_error(&t!("misc.cp.not_exist", &input));
            continue;
        }
        push_unique_source(&mut sources, &mut seen, &src);
    }

    for src in sources {
        try_add_image(&src, &cwd);
    }

    Ok(false)
}

/// Keep one entry per real file. Canonicalizing collapses `sub/a.png`,
/// `./sub/a.png` and an overlapping `sub/*.png` into the same source.
fn push_unique_source(sources: &mut Vec<PathBuf>, seen: &mut HashSet<PathBuf>, src: &Path) {
    let key = src.canonicalize().unwrap_or_else(|_| src.to_path_buf());
    if seen.insert(key) {
        sources.push(src.to_path_buf());
    }
}

fn try_add_image(src: &Path, cwd: &Path) {
    if !is_image_file(src) {
        print_error(&format!("Not an image: {}", src.display()));
        return;
    }

    let Some(name) = src.file_name() else {
        print_error(&format!("Invalid image path: {}", src.display()));
        return;
    };
    let dst = cwd.join(name);

    if same_file(src, &dst) || src.parent().is_some_and(|parent| same_file(parent, cwd)) {
        println!("the image is already in cwd!");
        return;
    }
    if dst.exists() {
        print_error(&t!("cmd.image.add_exists", dst.display()));
        return;
    }

    match copy_path(src, &dst) {
        Ok(()) => print_success(&t!(
            "cmd.image.added",
            src.file_name().unwrap_or_default().to_string_lossy()
        )),
        Err(error) => print_error(&format!("Could not add '{}': {}", src.display(), error)),
    }
}

/// Split operands on whitespace (including the newlines piped lists use),
/// respecting double quotes, then split each operand on commas. So
/// `a.png b.jpg,c.gif` and `a.png\nb.jpg\nc.gif` both yield three images.
pub(super) fn parse_image_inputs(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in args.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => flush_image_token(&mut current, &mut out),
            _ => current.push(ch),
        }
    }
    flush_image_token(&mut current, &mut out);
    out
}

fn flush_image_token(current: &mut String, out: &mut Vec<String>) {
    if !current.is_empty() {
        out.extend(split_args(current));
        current.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::utils::test_support::TempCwd;
    use std::path::Path;

    #[test]
    fn add_copies_images_from_subdirectories() {
        let _cwd = TempCwd::with_fixture(
            &[
                ("sub/a.png", "a"),
                ("here.png", "h"),
                ("sub/notes.txt", "n"),
            ],
            &["sub"],
        );
        let mut nav = Navigator::new().unwrap();

        assert!(cmd_image_add("sub/a.png", &mut nav).is_ok());
        assert_eq!(std::fs::read("a.png").unwrap(), b"a");

        assert!(cmd_image_add("here.png", &mut nav).is_ok());
        assert_eq!(std::fs::read("here.png").unwrap(), b"h");

        assert!(cmd_image_add("sub/notes.txt", &mut nav).is_ok());
        assert!(!Path::new("notes.txt").exists());
    }

    #[test]
    fn duplicate_sources_are_collapsed_by_canonical_path() {
        let _cwd = TempCwd::with_fixture(&[("sub/a.png", "a")], &["sub"]);
        let mut sources = Vec::new();
        let mut seen = HashSet::new();

        push_unique_source(&mut sources, &mut seen, Path::new("sub/a.png"));
        push_unique_source(&mut sources, &mut seen, Path::new("./sub/a.png"));
        push_unique_source(&mut sources, &mut seen, Path::new("sub/../sub/a.png"));

        assert_eq!(sources, vec![PathBuf::from("sub/a.png")]);
    }

    #[test]
    fn add_dedupes_repeated_and_glob_overlapping_sources() {
        let _cwd = TempCwd::with_fixture(&[("sub/a.png", "a")], &["sub"]);
        let mut nav = Navigator::new().unwrap();

        assert!(cmd_image_add("sub/a.png sub/a.png ./sub/a.png sub/*.png", &mut nav).is_ok());
        assert_eq!(std::fs::read("a.png").unwrap(), b"a");
    }

    #[test]
    fn parses_spaces_commas_newlines_and_quoted_names() {
        assert_eq!(
            parse_image_inputs("a.png b.jpg,c.gif"),
            vec!["a.png", "b.jpg", "c.gif"]
        );
        assert_eq!(
            parse_image_inputs("a.png\nb.jpg\r\nc.gif"),
            vec!["a.png", "b.jpg", "c.gif"]
        );
        assert_eq!(
            parse_image_inputs("\"my pic.png\" sub/x.jpg"),
            vec!["my pic.png", "sub/x.jpg"]
        );
    }

    #[test]
    fn add_reads_piped_image_paths() {
        let _cwd = TempCwd::with_fixture(
            &[("sub/a.png", "a"), ("sub/b.jpg", "b"), ("sub/c.gif", "c")],
            &["sub"],
        );
        let mut nav = Navigator::new().unwrap();

        crate::shell::stdin::set_input(b"sub/a.png\nsub/b.jpg\n".to_vec());
        let result = cmd_image_add("", &mut nav);
        crate::shell::stdin::clear();
        assert!(result.is_ok());
        assert_eq!(std::fs::read("a.png").unwrap(), b"a");
        assert_eq!(std::fs::read("b.jpg").unwrap(), b"b");

        // Explicit operands and piped paths are combined.
        crate::shell::stdin::set_input(b"sub/b.jpg\n".to_vec());
        let result = cmd_image_add("sub/c.gif", &mut nav);
        crate::shell::stdin::clear();
        assert!(result.is_ok());
        assert_eq!(std::fs::read("c.gif").unwrap(), b"c");
    }

    #[test]
    fn add_accepts_space_separated_images() {
        let _cwd = TempCwd::with_fixture(
            &[("sub/a.png", "a"), ("sub/b.jpg", "b"), ("sub/c.gif", "c")],
            &["sub"],
        );
        let mut nav = Navigator::new().unwrap();

        assert!(cmd_image_add("sub/a.png sub/b.jpg,sub/c.gif", &mut nav).is_ok());
        assert_eq!(std::fs::read("a.png").unwrap(), b"a");
        assert_eq!(std::fs::read("b.jpg").unwrap(), b"b");
        assert_eq!(std::fs::read("c.gif").unwrap(), b"c");
    }

    #[test]
    fn add_expands_glob_patterns() {
        let _cwd = TempCwd::with_fixture(
            &[
                ("sub/a.png", "a"),
                ("sub/b.PNG", "b"),
                ("sub/c.jpg", "c"),
                ("sub/notes.txt", "n"),
            ],
            &["sub"],
        );
        let mut nav = Navigator::new().unwrap();

        assert!(cmd_image_add("sub/*.png sub/*.jpg", &mut nav).is_ok());
        assert_eq!(std::fs::read("a.png").unwrap(), b"a");
        assert_eq!(std::fs::read("b.PNG").unwrap(), b"b");
        assert_eq!(std::fs::read("c.jpg").unwrap(), b"c");
        assert!(!Path::new("notes.txt").exists());
    }

    #[test]
    fn add_expands_teleport_globs() {
        let _cwd = TempCwd::with_fixture(&[("tp1/a.png", "a"), ("tp1/b.jpg", "b")], &["tp1"]);
        let root = std::env::current_dir().unwrap();
        let mut cfg = Config::default();
        cfg.teleports.insert("tp1".to_string(), root.join("tp1"));

        Config::with_test_config(cfg, || {
            let mut nav = Navigator::new().unwrap();
            assert!(cmd_image_add("@tp1/*.png", &mut nav).is_ok());
            assert_eq!(std::fs::read("a.png").unwrap(), b"a");
            assert!(!Path::new("b.jpg").exists());
        });
    }

    #[test]
    fn add_accepts_comma_lists_and_teleports() {
        let _cwd =
            TempCwd::with_fixture(&[("tp1/a.png", "a"), ("sub/b.jpg", "b")], &["tp1", "sub"]);
        let root = std::env::current_dir().unwrap();
        let mut cfg = Config::default();
        cfg.teleports.insert("tp1".to_string(), root.join("tp1"));

        Config::with_test_config(cfg, || {
            let mut nav = Navigator::new().unwrap();
            assert!(cmd_image_add("@tp1/a.png, sub/b.jpg", &mut nav).is_ok());
            assert_eq!(std::fs::read("a.png").unwrap(), b"a");
            assert_eq!(std::fs::read("b.jpg").unwrap(), b"b");
            assert!(root.join("tp1/a.png").exists());
        });
    }
}
