//! Help section owned by the `up` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_up_help_section() {
    print_section(
        "help.up.title",
        &[
            "help.up.usage",
        ],
        &[],
        &[
            "help.up.example1",
            "help.up.example2",
            "help.up.example3",
            "help.up.example4",
            "help.up.example5",
            "help.up.example6",
        ],
    );
}
