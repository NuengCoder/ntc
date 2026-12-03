//! Static subcommand completions for the `plugin` command.

use crate::shell::commands::core::completion::CompletionSpec;

pub(crate) static COMPLETION: CompletionSpec = CompletionSpec {
    root: &[
        "list", "ls", "info", "install", "remove", "rm", "trust", "untrust", "enable", "disable",
        "run", "help",
    ],
    flat: false,
    nodes: &[],
};
