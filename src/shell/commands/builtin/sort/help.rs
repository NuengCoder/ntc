//! Help section owned by the `sort` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_sort_help_section() {
    print_section(
        "help.sort.title",
        &[
            "help.sort.usage",
        ],
        &[
            "help.sort.note",
        ],
        &[
            "help.sort.example1",
            "help.sort.example2",
            "help.sort.example3",
            "help.sort.example4",
            "help.sort.example5",
            "help.sort.example6",
        ],
    );
}
