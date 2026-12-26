//! Help section owned by the `help` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_help_help_section() {
    print_section(
        "help.help.title",
        &[
            "help.help.usage",
            "help.help.command",
            "help.help.category",
            "help.help.all",
        ],
        &[],
        &[
            "help.help.example1",
            "help.help.example2",
            "help.help.example3",
            "help.help.example4",
        ],
    );
}
