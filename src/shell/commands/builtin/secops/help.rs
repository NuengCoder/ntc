//! Help sections owned by the `secops` command module.

use crate::shell::help::format::*;
use crate::shell::help::outln;
use crate::t;
use crate::utils::theme::style::ThemeColorize;

/// The `secops` section of the interactive help.
pub(crate) fn print_secops_help_section() {
    print_section(
        "help.secops.title",
        &[
            "help.secops.launch",
            "help.secops.overview",
            "help.secops.firewall",
            "help.secops.hardening",
            "help.secops.ports",
            "help.secops.users",
            "help.secops.scan",
            "help.secops.audit",
            "help.secops.report",
            "help.secops.clear",
            "help.secops.exit",
        ],
        &["help.secops.note"],
        &[
            "help.secops.example1",
            "help.secops.example2",
            "help.secops.example3",
        ],
    );
}

/// The command list shown when the `secops` shell starts.
///
/// Rows go through the shared `usage()` formatter, so they carry the same
/// `- ` marker and muted description as every other help section.
pub(crate) fn print_shell_help() {
    outln!();
    outln!("{}", t!("help.secops.title").cyan().bold());
    for key in [
        "help.secops.overview",
        "help.secops.firewall",
        "help.secops.hardening",
        "help.secops.ports",
        "help.secops.users",
        "help.secops.scan",
        "help.secops.audit",
        "help.secops.report",
        "help.secops.clear",
        "help.secops.exit",
    ] {
        usage(key);
    }
    outln!();
    outln!("{}", t!("help.secops.note").dimmed());
}
