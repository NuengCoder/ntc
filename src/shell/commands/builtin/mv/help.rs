//! Help section owned by the `mv` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_mv_help_section() {
    print_section(
        "help.mv.title",
        &[
            "help.mv.usage",
            "help.mv.usage_dir",
            "help.mv.usage_pattern",
        ],
        &[
            "help.mv.note",
        ],
        &[
            "help.mv.example1",
            "help.mv.example2",
            "help.mv.example3",
            "help.mv.example4",
            "help.mv.example5",
        ],
    );
}
