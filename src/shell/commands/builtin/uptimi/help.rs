//! Help section owned by the `uptimi` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_uptimi_help_section() {
    print_section(
        "help.uptimi.title",
        &[
            "help.uptimi.usage",
        ],
        &[
            "help.uptimi.note",
        ],
        &[
            "help.uptimi.example1",
        ],
    );
}
