//! Static subcommand/flag completions for the `ran` command.

use crate::shell::commands::core::completion::{CompletionNode, CompletionSpec};

pub(crate) static COMPLETION: CompletionSpec = CompletionSpec {
    root: &[
        "add",
        "edit",
        "init",
        "deinit",
        "help",
        "list",
        "ls",
        "info",
        "check",
        "fmt",
        "--dry-run",
    ],
    flat: false,
    nodes: &[
        // `add` / `edit` take the same field flags; the target name itself is
        // offered by the hinter's dynamic ranfile provider.
        CompletionNode {
            path: &[&["add", "edit"]],
            case_sensitive: false,
            tokens: &["-c", "-d", "-os", "-g", "-b", "-m"],
            deeper: Some(&[]),
            beyond: Some(&[]),
            value_slots: &[],
            suppress_after: &["-c", "--cmd", "-d", "--deps", "-os", "--os", "-g", "--good", "-b", "--bad", "-m", "--comment", "--message"],
            scope_flags: false,
        },
    ],
};
