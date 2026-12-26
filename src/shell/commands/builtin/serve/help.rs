//! Help section owned by the `serve` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_serve_help_section() {
    print_section(
        "help.serve.title",
        &[
            "help.serve.service",
            "help.serve.service_help",
            "help.serve.files",
            "help.serve.http_server",
            "help.serve.chess",
            "help.serve.xo",
            "help.serve.nsheet",
            "help.serve.ndoc",
            "help.serve.nppt",
            "help.serve.git",
            "help.serve.arc",
            "help.serve.ndb",
            "help.serve.theme",
            "help.serve.fake",
            "help.serve.config",
            "help.serve.backup",
            "help.serve.mdview",
            "help.serve.ral",
            "help.serve.ran",
            "help.serve.mycom",
            "help.serve.calmath",
            "help.serve.igcare",
            "help.serve.deadlock",
            "help.serve.tutorial",
            "help.serve.network",
            "help.serve.editor",
        ],
        &[],
        &[
            "help.serve.example1",
            "help.serve.example2",
            "help.serve.example3",
            "help.serve.example4",
            "help.serve.example5",
            "help.serve.example6",
            "help.serve.example7",
            "help.serve.example8",
            "help.serve.example9",
            "help.serve.example10",
            "help.serve.example11",
            "help.serve.example12",
            "help.serve.example13",
            "help.serve.example14",
        ],
    );
}
