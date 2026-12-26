//! Help section owned by the `care` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_care_help_section() {
    print_section(
        "help.care.title",
        &[
            "help.care.care_dir",
            "help.care.care_ext",
            "help.care.care_file",
            "help.care.show",
        ],
        &[],
        &[
            "help.care.example1",
            "help.care.example2",
            "help.care.example3",
            "help.care.example4",
            "help.care.example5",
        ],
    );
}
