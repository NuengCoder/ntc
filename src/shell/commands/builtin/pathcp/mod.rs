//! `pathcp` — copy the current directory path to the clipboard.

pub(crate) mod help;

use crate::navigator::Navigator;
use crate::output::print_success;
use crate::t;
use anyhow::Result;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

pub(crate) fn cmd_pathcp(_args: &str, nav: &mut Navigator) -> Result<bool> {
    let path = nav.current_path().to_string_lossy().to_string();
    // A missing clipboard (headless Linux, a locked Windows clipboard, a
    // denied Termux permission) must not fail the command: print the path
    // itself, exactly like `pwd`, so `cd "$(ntc pathcp)"` still works.
    let copied = crate::output::copy_to_clipboard(&path, "path").is_ok();
    report_path(&path, copied);
    Ok(false)
}

/// Print the copy result. Split out so the fallback can be tested without a
/// clipboard: when `copied` is false the only output is the bare path.
fn report_path(path: &str, copied: bool) {
    match copy_report(path, copied) {
        Some(line) => println!("{}", line),
        None => print_success(&t!("misc.pathcp.copied", path)),
    }
}

/// The fallback line: `None` when the clipboard accepted the path (the
/// success message is used), otherwise the bare path and nothing else.
fn copy_report(path: &str, copied: bool) -> Option<String> {
    if copied {
        None
    } else {
        Some(path.to_string())
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "pathcp",
    aliases: &[],
    help_topic: Some("pathcp"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_pathcp),
};

#[cfg(test)]
mod tests {
    use super::copy_report;
    #[cfg(unix)]
    use super::report_path;
    #[cfg(unix)]
    use crate::output::with_captured_output;

    #[test]
    fn failed_copy_reports_only_the_path() {
        assert_eq!(
            copy_report("C:\\work\\repo", false).as_deref(),
            Some("C:\\work\\repo")
        );
        assert_eq!(copy_report("C:\\work\\repo", true), None);
    }

    /// Windows `SetStdHandle` does not affect the handle Rust cached for
    /// `println!`, so the byte-capture check only runs where fd 1 is redirected.
    #[cfg(unix)]
    #[test]
    fn failed_copy_prints_only_the_path() {
        let out = with_captured_output(|| report_path("C:\\work\\repo", false));
        assert_eq!(out.lines().collect::<Vec<_>>(), vec!["C:\\work\\repo"]);
    }
}
