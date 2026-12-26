//! Help section owned by the `rnmf` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_rnmf_help_section() {
    print_section(
        "help.rnmf.title",
        &[
            "help.rnmf.usage",
            "help.rnmf.usage_flags",
        ],
        &[
            "help.rnmf.note",
        ],
        &[
            "help.rnmf.example1",
            "help.rnmf.example2",
            "help.rnmf.example3",
            "help.rnmf.example4",
            "help.rnmf.example5",
        ],
    );
}
