//! Help section owned by the `cp` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_cp_help_section() {
    print_section(
        "help.cp.title",
        &[
            "help.cp.usage",
            "help.cp.usage_dir",
            "help.cp.usage_pattern",
        ],
        &[
            "help.cp.note",
        ],
        &[
            "help.cp.example1",
            "help.cp.example2",
            "help.cp.example3",
            "help.cp.example4",
            "help.cp.example5",
        ],
    );
}
