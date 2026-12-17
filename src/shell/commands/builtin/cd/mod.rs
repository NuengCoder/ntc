//! `cd` — change directory, including teleport savepoints.

pub(crate) mod help;

use crate::navigator::{clear_screen_if_auto, Navigator};
use crate::output::{print_error, print_info, print_success};
use crate::shell::helpers::show_nav_view;
use crate::t;
use crate::teleport::TeleportManager;
use anyhow::Result;
use std::path::PathBuf;
use std::sync::Mutex;

/// Directory visited before the current one, for `cd -` (bash-style toggle).
static PREVIOUS_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

pub(crate) fn cmd_cd(args: &str, nav: &mut Navigator) -> Result<bool> {
    let args = args.trim();
    if args.is_empty() {
        match crate::utils::paths::home_dir() {
            Some(home) => cd_to(nav, home)?,
            None => print_error(&t!("cmd.nav.cd.home_unavailable")),
        }
    } else if args == "-" {
        // Bash `cd -`: jump back to the previous directory (and toggle again
        // when repeated).
        let previous = PREVIOUS_DIR.lock().ok().and_then(|slot| slot.clone());
        match previous {
            Some(dir) => cd_to(nav, dir)?,
            None => print_error("cd: no previous directory"),
        }
    } else {
        let parts: Vec<&str> = args.split_whitespace().collect();
        if parts.len() >= 2 && parts[0].to_lowercase() == "to" {
            let tp_name = parts[1];
            if TeleportManager::get_all().contains_key(&tp_name.to_lowercase()) {
                TeleportManager::jump_by_name(nav, tp_name)?;
            } else {
                print_error(&t!("cmd.nav.cd.tp_not_found", tp_name));
                println!("{}", t!("cmd.nav.cd.tp_list"));
            }
        } else {
            let expanded = crate::utils::paths::expand_path_str(args);
            let target = PathBuf::from(expanded);
            let target = if target.is_absolute() {
                target
            } else {
                nav.current_path().join(target)
            };
            let (target, file) = resolve_cd_target(nav, target);
            if let Some(file) = file {
                print_info(&t!(
                    "cmd.nav.cd.file_parent",
                    file.display(),
                    target.display()
                ));
            }
            cd_to(nav, target)?;
        }
    }
    Ok(false)
}

/// A `cd` target that is an existing file falls back to its containing
/// directory, but only when that would actually move somewhere. `cd main.rs`
/// in the current directory keeps the normal not-a-directory error instead of
/// pretending to navigate and pushing a pointless teleport entry.
fn resolve_cd_target(nav: &Navigator, target: PathBuf) -> (PathBuf, Option<PathBuf>) {
    if !target.is_file() {
        return (target, None);
    }
    let Some(parent) = target.parent() else {
        return (target, None);
    };
    if !parent.is_dir() {
        return (target, None);
    }
    let current = nav
        .current_path()
        .canonicalize()
        .unwrap_or_else(|_| nav.current_path().to_path_buf());
    let same_dir = parent
        .canonicalize()
        .map(|path| path == current)
        .unwrap_or_else(|_| parent == nav.current_path());
    if same_dir {
        return (target, None);
    }
    (parent.to_path_buf(), Some(target))
}

/// Navigate, then remember the old directory in the teleport history stack so
/// `cd` participates in `tpb` like every `tp` jump does.
fn cd_to(nav: &mut Navigator, target: PathBuf) -> Result<()> {
    let previous = nav.current_path().to_path_buf();
    nav.go_to(&target)?;
    if let Ok(mut slot) = PREVIOUS_DIR.lock() {
        *slot = Some(previous.clone());
    }
    TeleportManager::remember_location(previous);
    clear_screen_if_auto();
    print_success(&t!("cmd.nav.cd.navigated", nav.display_path()));
    show_nav_view(nav);
    Ok(())
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "cd",
    aliases: &[],
    help_topic: Some("cd"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_cd),
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn navigator(dir: &std::path::Path) -> Navigator {
        Navigator::for_test(dir)
    }

    #[test]
    fn file_path_navigates_to_its_parent() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("sub")).unwrap();
        fs::write(tmp.path().join("sub").join("file.txt"), "x").unwrap();
        let nav = navigator(tmp.path());

        let (target, file) = resolve_cd_target(&nav, tmp.path().join("sub").join("file.txt"));
        assert_eq!(target, tmp.path().join("sub"));
        assert_eq!(file, Some(tmp.path().join("sub").join("file.txt")));
    }

    #[test]
    fn file_in_current_directory_does_not_fall_back() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("file.txt"), "x").unwrap();
        let nav = navigator(tmp.path());

        let path = tmp.path().join("file.txt");
        assert_eq!(resolve_cd_target(&nav, path.clone()), (path, None));
    }

    #[test]
    fn directory_with_an_extension_wins_over_file_fallback() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("notes.txt")).unwrap();
        let nav = navigator(tmp.path());

        let path = tmp.path().join("notes.txt");
        assert_eq!(resolve_cd_target(&nav, path.clone()), (path, None));
    }

    #[test]
    fn missing_file_still_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let nav = navigator(tmp.path());

        let path = tmp.path().join("missing.txt");
        assert_eq!(resolve_cd_target(&nav, path.clone()), (path, None));
    }
}
