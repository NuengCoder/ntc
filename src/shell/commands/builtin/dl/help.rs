//! Help section owned by the `dl` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_dl_help_section() {
    print_section(
        "help.dl.title",
        &[
            "help.dl.usage",
            "help.dl.usage_resume",
            "help.dl.usage_resume_pick",
            "help.dl.usage_stop",
            "help.dl.usage_history",
            "help.dl.usage_cancel",
        ],
        &[],
        &[
            "help.dl.example1",
            "help.dl.example2",
            "help.dl.example3",
            "help.dl.example4",
            "help.dl.example5",
            "help.dl.example6",
            "help.dl.example7",
        ],
    );
}
