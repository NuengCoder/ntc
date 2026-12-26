//! Help section owned by the `cvcode` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_cvcode_help_section() {
    print_section(
        "help.cvcode.title",
        &[
            "help.cvcode.usage",
        ],
        &[
            "help.cvcode.note",
        ],
        &[
            "help.cvcode.example1",
            "help.cvcode.example2",
            "help.cvcode.example3",
            "help.cvcode.example4",
            "help.cvcode.example5",
            "help.cvcode.example6",
            "help.cvcode.example7",
        ],
    );
}
