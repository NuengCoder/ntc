pub(crate) mod completion;
pub(crate) mod help;
use crate::config::Config;
use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_success};
use crate::shell::helpers::show_nav_view;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModeAction {
    HighPerformance,
    Normal,
    Admin,
    Usage,
}

fn parse_mode_action(args: &str) -> ModeAction {
    match args.trim().to_lowercase().as_str() {
        "hp" | "highperformence" | "highperformance" => ModeAction::HighPerformance,
        "normal" => ModeAction::Normal,
        "admin" => ModeAction::Admin,
        _ => ModeAction::Usage,
    }
}

pub fn cmd_mode(args: &str, nav: &mut Navigator) -> Result<bool> {
    match parse_mode_action(args) {
        ModeAction::HighPerformance => enable_high_performance(nav),
        ModeAction::Normal => disable_high_performance(nav),
        ModeAction::Admin => admin_mode(nav),
        ModeAction::Usage => {
            print_usage();
            Ok(false)
        }
    }
}

fn enable_high_performance(nav: &mut Navigator) -> Result<bool> {
    if Config::global_get_high_performance_mode() {
        print_info(&t!("cmd.mode.hp_already"));
        return Ok(false);
    }
    Config::global_set_high_performance_mode(true);
    // High-performance mode suppresses git integration and the prompt
    // timestamp at runtime (like idle hints); config.toml is not changed.
    // Erase a teaching hint that may already be animating.
    crate::shell::idle::stop();
    print_success(&t!("cmd.mode.hp_enabled"));
    // Redraw now so the compact labels are visible without another command.
    show_nav_view(nav);
    Ok(false)
}

fn disable_high_performance(nav: &mut Navigator) -> Result<bool> {
    #[allow(unused_variables)]
    let was_enabled = Config::global_get_high_performance_mode();
    Config::global_set_high_performance_mode(false);
    // Leaving high-performance mode just clears the runtime override; the
    // stored git/datetime settings take effect again.
    crate::shell::idle::stop();

    #[cfg(windows)]
    {
        // Keep the existing Windows behaviour: leave this process and start a
        // normal one. `--here` pins the relaunch to the current directory.
        relaunch_normal(nav)
    }
    #[cfg(not(windows))]
    {
        if was_enabled {
            print_success(&t!("cmd.mode.hp_disabled"));
        } else {
            print_info(&t!("cmd.mode.hp_already_disabled"));
        }
        show_nav_view(nav);
        Ok(false)
    }
}

#[cfg(windows)]
fn admin_mode(nav: &mut Navigator) -> Result<bool> {
    // `Start-Process` otherwise lets the new shell restore its last session
    // directory, which can leave a project's ntconfig.toml (and its ral/igcare
    // hints) behind. Pin the relaunch to this directory.
    let cwd = nav.current_path().to_string_lossy().replace('\'', "''");
    let exe =
        std::env::current_exe().map_err(|e| anyhow::anyhow!("{}", t!("cmd.mode.exe_fail", e)))?;
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let status = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "Start-Process -Verb RunAs -FilePath '{exe_str}' -ArgumentList '--here' -WorkingDirectory '{cwd}' -Wait"
            ),
        ])
        .spawn();
    match status {
        Ok(_) => {
            print_info(&t!("cmd.mode.admin_relaunch"));
            Ok(true)
        }
        Err(e) => {
            print_error(&t!("cmd.mode.elevate_fail", e));
            Ok(false)
        }
    }
}

#[cfg(not(windows))]
fn admin_mode(_nav: &mut Navigator) -> Result<bool> {
    print_error(&t!("cmd.mode.windows_only"));
    Ok(false)
}

#[cfg(windows)]
fn relaunch_normal(nav: &mut Navigator) -> Result<bool> {
    let cwd = nav.current_path().to_string_lossy().replace('\'', "''");
    let exe =
        std::env::current_exe().map_err(|e| anyhow::anyhow!("{}", t!("cmd.mode.exe_fail", e)))?;
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let status = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "Start-Process -FilePath '{exe_str}' -ArgumentList '--here' -WorkingDirectory '{cwd}'"
            ),
        ])
        .spawn();
    match status {
        Ok(_) => {
            print_info(&t!("cmd.mode.normal_relaunch"));
            Ok(true)
        }
        Err(e) => {
            print_error(&t!("cmd.mode.launch_fail", e));
            Ok(false)
        }
    }
}

fn print_usage() {
    println!("{}", t!("mode.help_usage").cyan().bold());
    #[cfg(windows)]
    println!("  {}", t!("mode.help_admin"));
    println!("  {}", t!("mode.help_hp"));
    println!("  {}", t!("mode.help_normal"));
    println!();
    println!("{}", t!("mode.help_examples").green());
    println!("  {}", t!("mode.help_example_hp"));
    #[cfg(windows)]
    println!("  {}", t!("mode.help_example_admin"));
}

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hp_spellings_case_insensitively() {
        assert_eq!(parse_mode_action("hp"), ModeAction::HighPerformance);
        assert_eq!(parse_mode_action("HP"), ModeAction::HighPerformance);
        assert_eq!(
            parse_mode_action("highperformence"),
            ModeAction::HighPerformance
        );
        assert_eq!(
            parse_mode_action("HighPerformance"),
            ModeAction::HighPerformance
        );
        assert_eq!(parse_mode_action(" normal "), ModeAction::Normal);
        assert_eq!(parse_mode_action("admin"), ModeAction::Admin);
        assert_eq!(parse_mode_action(""), ModeAction::Usage);
        assert_eq!(parse_mode_action("nope"), ModeAction::Usage);
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "mode",
    aliases: &[],
    help_topic: Some("mode"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_mode),
};
