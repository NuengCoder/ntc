//! `explorer` / `nfe` — open the graphical file explorer.

pub(crate) mod help;
#[allow(clippy::module_inception)] // engine submodule keeps its name for grep-ability
pub(crate) mod nfe;

use crate::navigator::Navigator;
use crate::output::print_error;
use crate::t;
use anyhow::Result;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

pub(crate) fn cmd_explorer(args: &str, _nav: &mut Navigator) -> Result<bool> {
    // `nfe env` / `nfe --env`: print the adapter table without opening
    // the TUI — the equivalent of Yazi's `ya env`.
    let trimmed = args.trim();
    if trimmed == "env" || trimmed == "--env" {
        for line in nfe::drivers::report_lines() {
            println!("{}", line);
        }
        return Ok(false);
    }
    if crate::utils::terminal::legacy_windows_os() {
        print_error(&t!("misc.nfe.legacy_windows_unsupported"));
        return Ok(false);
    }
    let path = if args.is_empty() {
        None
    } else {
        Some(std::path::Path::new(args))
    };
    crate::shell::commands::builtin::nfe::nfe::run_explorer(path)?;
    Ok(false)
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "explorer",
    aliases: &["nfe"],
    help_topic: Some("explorer"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_explorer),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_windows_refuses_explorer_but_env_still_works() {
        let _g = crate::utils::test_support::lock_globals();
        let _legacy = crate::utils::terminal::legacy_windows_guard(true);
        let mut nav = Navigator::new().expect("nav");
        assert!(!cmd_explorer("", &mut nav).unwrap());
        assert!(!cmd_explorer("env", &mut nav).unwrap());
        assert!(!cmd_explorer("--env", &mut nav).unwrap());
        // Defensive guard for direct callers (`open <dir>`).
        assert!(nfe::run_explorer(None).is_ok());
    }
}
