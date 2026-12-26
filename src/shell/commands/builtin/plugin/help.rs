//! Help section owned by the `plugin` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_plugin_help_section() {
    print_section(
        "help.plugin.title",
        &[
            "help.plugin.usage1",
            "help.plugin.usage2",
            "help.plugin.usage3",
            "help.plugin.usage4",
            "help.plugin.usage5",
            "help.plugin.usage6",
            "help.plugin.usage7",
            "help.plugin.usage8",
            "help.plugin.usage9",
        ],
        &[
            "help.plugin.note1",
            "help.plugin.note2",
        ],
        &[
            "help.plugin.example1",
            "help.plugin.example2",
            "help.plugin.example3",
            "help.plugin.example4",
            "help.plugin.example5",
            "help.plugin.example6",
            "help.plugin.example7",
            "help.plugin.example8",
            "help.plugin.example9",
            "help.plugin.example10",
            "help.plugin.example11",
        ],
    );
}
