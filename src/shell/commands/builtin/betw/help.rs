//! Help sections owned by the `betw` command module: the `betw` reference and
//! the `pipe` / shell-expansion operator documentation topics.

use crate::shell::help::format::print_section;

/// `expansion` documents shell syntax and readline shortcuts, like `pipe`.
pub(crate) fn print_expansion_help_section() {
    print_section(
        "help.expansion.title",
        &[
            "help.expansion.history",
            "help.expansion.range",
            "help.expansion.step",
            "help.expansion.chars",
            "help.expansion.list",
            "help.expansion.lastarg",
            "help.expansion.lastargref",
            "help.expansion.substitution",
            "help.expansion.cdback",
            "help.expansion.hints",
        ],
        &["help.expansion.preview", "help.expansion.note"],
        &[
            "help.expansion.example1",
            "help.expansion.example2",
            "help.expansion.example3",
            "help.expansion.example4",
            "help.expansion.example5",
            "help.expansion.example6",
            "help.expansion.example7",
        ],
    );
}

/// `pipe` is operator documentation, not a registry command.
pub(crate) fn print_pipe_help_section() {
    print_section(
        "help.pipe.title",
        &[
            "help.pipe.pipe",
            "help.pipe.and",
            "help.pipe.or",
            "help.pipe.seq",
            "help.pipe.in",
            "help.pipe.out",
            "help.pipe.append",
            "help.pipe.heredoc",
            "help.pipe.herestring",
            "help.pipe.filters",
        ],
        &["help.pipe.note", "help.pipe.hint"],
        &[
            "help.pipe.example1",
            "help.pipe.example2",
            "help.pipe.example3",
            "help.pipe.example4",
            "help.pipe.example5",
            "help.pipe.example6",
        ],
    );
}

pub(crate) fn print_betw_help_section() {
    print_section(
        "help.betw.title",
        &[
            "help.betw.usage",
        ],
        &[],
        &[
            "help.betw.example1",
            "help.betw.example2",
            "help.betw.example3",
            "help.betw.example4",
            "help.betw.example5",
            "help.betw.example6",
        ],
    );
}
