//! Help section owned by the `open` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_open_help_section() {
    print_section(
        "help.open.title",
        &[
            "help.open.usage",
            "help.open.folder",
            "help.open.text",
            "help.open.other",
            "help.open.plain",
            "help.open.edit",
            "help.open.bare",
        ],
        &[],
        &[
            "help.open.example1",
            "help.open.example2",
            "help.open.example3",
            "help.open.example4",
            "help.open.example5",
            "help.open.example6",
            "help.open.example7",
        ],
    );
}
