//! Help section owned by the `rmf` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_rmf_help_section() {
    print_section(
        "help.rmf.title",
        &[
            "help.rmf.usage",
        ],
        &[
            "help.rmf.note",
        ],
        &[
            "help.rmf.example1",
            "help.rmf.example2",
            "help.rmf.example3",
            "help.rmf.example4",
            "help.rmf.example5",
        ],
    );
}
