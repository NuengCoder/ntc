//! `secops` — security operations shell.
//!
//! ```text
//! secops                 # open the security operations shell
//! secops> overview       # system security overview
//! secops> firewall ...   # firewall management
//! secops> hardening      # secure OS hardening checks
//! secops> ports          # local port enumeration and analysis
//! secops> users          # user and privilege audit
//! secops> scan <host>    # host/port scan (nmap, else built-in)
//! secops> audit [n]      # audit log query
//! secops> report [csv]   # write a Markdown, JSON or CSV report (default: Markdown)
//! secops> exit
//! ```
//!
//! Every check reads the OS tools the platform already ships: `netsh` and
//! PowerShell on Windows, `ufw`/`ss`/`/etc/passwd` on Linux, and
//! `socketfilterfw`/`lsof` on macOS. Firewall changes need administrator or
//! root rights and report the OS refusal when they are missing.

pub(crate) mod audit;
pub(crate) mod completion;
pub(crate) mod firewall;
pub(crate) mod hardening;
pub(crate) mod help;
pub(crate) mod hinter;
pub(crate) mod overview;
pub(crate) mod ports;
pub(crate) mod report;
pub(crate) mod scan;
pub(crate) mod shell;
pub(crate) mod users;
pub(crate) mod util;

use crate::navigator::Navigator;
use anyhow::Result;

/// One titled block of output. The shell prints it; the report embeds it.
pub(crate) struct Section {
    pub(crate) title: String,
    pub(crate) lines: Vec<String>,
}

impl Section {
    pub(crate) fn new(title: impl Into<String>, lines: Vec<String>) -> Self {
        Self {
            title: title.into(),
            lines,
        }
    }
}

/// `secops` — open the security operations shell, or run one of its commands.
///
/// ```text
/// secops                        # the interactive secops> shell
/// secops overview               # the same commands without the shell
/// secops firewall add 8080 tcp
/// secops report json
/// ```
pub fn cmd_secops(args: &str, nav: &mut Navigator) -> Result<bool> {
    let args = args.trim();

    // `secops help` is the reference; inside the shell `help` lists the
    // commands instead, because there the prompt is already secops.
    if args == "--help" || args == "-h" || args == "help" {
        help::print_secops_help_section();
        return Ok(false);
    }

    if args.is_empty() {
        shell::run_secops_shell(nav)?;
        return Ok(false);
    }

    // One command, no shell: the same dispatcher the prompt uses, so
    // `secops firewall status` and `secops> firewall status` never drift.
    if shell::run_line(args, nav) == shell::LineOutcome::Exit {
        // `secops exit` has no shell to leave; nothing to do.
        return Ok(false);
    }
    Ok(false)
}

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "secops",
    aliases: &[],
    help_topic: Some("secops"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: true,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_secops),
};
