//! Help section owned by the `enhash` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_enhash_help_section() {
    print_section(
        "help.enhash.title",
        &["help.enhash.usage", "help.enhash.algorithms"],
        &["help.enhash.target"],
        &["help.enhash.example1", "help.enhash.example2"],
    );
}
