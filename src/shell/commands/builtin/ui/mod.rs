//! `ui` — switch between the normal and simple ASCII UI modes.

pub(crate) mod help;

pub(crate) mod completion;

use crate::config::Config;
use crate::navigator::Navigator;
use crate::output::{print_error, print_success};
use crate::shell::helpers::show_nav_view;
use crate::t;
use crate::utils::terminal;
use anyhow::Result;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

pub(crate) fn cmd_ui(args: &str, nav: &mut Navigator) -> Result<bool> {
    match args.trim().to_lowercase().as_str() {
        "" => {
            let mode = if Config::global_get_ui_modern() {
                t!("cmd.ui.mode_modern")
            } else {
                t!("cmd.ui.mode_normal")
            };
            println!("{}", t!("cmd.ui.status", mode));
        }
        "normal" => {
            Config::global_set_ui_modern(false);
            terminal::set_ui_modern(false);
            print_success(&t!("cmd.ui.set_normal"));
            // Redraw now so the ASCII characters show without another command.
            show_nav_view(nav);
        }
        "modern" => {
            Config::global_set_ui_modern(true);
            terminal::set_ui_modern(true);
            print_success(&t!("cmd.ui.set_modern"));
            // Redraw now so the box-drawing characters show without another command.
            show_nav_view(nav);
        }
        other => {
            print_error(&t!("cmd.ui.error", other));
            println!("{}", t!("help.ui.usage"));
        }
    }
    Ok(false)
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "ui",
    aliases: &[],
    help_topic: Some("ui"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: false,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_ui),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_command_switches_and_reports_modes() {
        let _g = crate::utils::test_support::lock_globals();
        let mut nav = Navigator::new().unwrap();
        Config::with_test_config(Config::new(), || {
            assert!(cmd_ui("", &mut nav).is_ok());
            cmd_ui("modern", &mut nav).unwrap();
            assert!(Config::global_get_ui_modern());
            assert!(terminal::is_ui_modern());
            cmd_ui("normal", &mut nav).unwrap();
            assert!(!Config::global_get_ui_modern());
            assert!(!terminal::is_ui_modern());
            cmd_ui("bogus", &mut nav).unwrap();
            assert!(!Config::global_get_ui_modern());
        });
    }
}
