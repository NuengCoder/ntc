//! Help section owned by the `smtp` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_smtp_help_section() {
    print_section(
        "help.smtp.title",
        &[
            "help.smtp.usage",
            "help.smtp.usage_init",
            "help.smtp.usage_profile",
            "help.smtp.usage_ls",
            "help.smtp.usage_send",
            "help.smtp.usage_attach",
            "help.smtp.usage_info",
            "help.smtp.usage_rm",
            "help.smtp.usage_template",
        ],
        &[
            "help.smtp.note",
        ],
        &[
            "help.smtp.example1",
            "help.smtp.example2",
            "help.smtp.example3",
            "help.smtp.example4",
            "help.smtp.example5",
            "help.smtp.example6",
            "help.smtp.example7",
        ],
    );
}
