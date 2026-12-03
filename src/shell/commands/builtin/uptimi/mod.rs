//! `uptimi` — show the current time, system uptime and (on Unix) load average.
//!
//! Named `uptimi` (not `uptime`) so it never collides with the system
//! `uptime` command or with user aliases that shell out to it.

pub(crate) mod help;

use crate::navigator::Navigator;
use crate::t;
use anyhow::Result;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

pub(crate) fn cmd_uptimi(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let args = args.trim();
    if matches!(args, "help" | "--help" | "-h") {
        let _ = crate::shell::help::print_topic_help("uptimi");
        return Ok(false);
    }
    print_uptimi();
    Ok(false)
}

fn print_uptimi() {
    let now = chrono::Local::now().format("%H:%M:%S");
    let up = format_uptime(sysinfo::System::uptime());
    #[cfg(unix)]
    {
        let load = sysinfo::System::load_average();
        println!(
            "{}",
            t!(
                "cmd.uptimi.line",
                now,
                up,
                format!("{:.2}", load.one),
                format!("{:.2}", load.five),
                format!("{:.2}", load.fifteen)
            )
        );
    }
    #[cfg(not(unix))]
    {
        println!("{}", t!("cmd.uptimi.line_no_load", now, up));
    }
}

fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!(
            "{} day{}, {:2}:{:02}",
            days,
            if days == 1 { "" } else { "s" },
            hours,
            mins
        )
    } else if hours > 0 {
        format!("{:2}:{:02}", hours, mins)
    } else {
        format!("{} min", mins)
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "uptimi",
    aliases: &[],
    help_topic: None,
    flags: FlagPolicy::CommandOwnsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &crate::shell::commands::core::completion::EMPTY,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_uptimi),
};

#[cfg(test)]
mod tests {
    use super::format_uptime;

    #[test]
    fn formats_uptime_like_linux() {
        assert_eq!(format_uptime(0), "0 min");
        assert_eq!(format_uptime(59), "0 min");
        assert_eq!(format_uptime(60), "1 min");
        assert_eq!(format_uptime(3_600), " 1:00");
        assert_eq!(format_uptime(5_400), " 1:30");
        assert_eq!(format_uptime(90_061), "1 day,  1:01");
        assert_eq!(format_uptime(172_800), "2 days,  0:00");
    }
}
