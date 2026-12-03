//! Static subcommand/flag completions for the `report` command.

use crate::shell::commands::core::completion::{CompletionNode, CompletionSpec};

pub(crate) static COMPLETION: CompletionSpec = CompletionSpec {
    root: &["project", "clip"],
    flat: false,
    nodes: &[
        CompletionNode::at_cs(&[&["clip"]], &[]),
        CompletionNode {
            path: &[&["project"]],
            case_sensitive: true,
            tokens: &[
                "txt",
                "json",
                "md",
                "html",
                "pdf",
                "docx",
                "xlsx",
                "--name",
                "-n",
                "-if",
                "--ignore-file",
                "-ie",
                "--ignore-ext",
                "-id",
                "--ignore-dir",
                "-i",
                "--ignore",
            ],
            deeper: Some(&["--name", "-n"]),
            beyond: None,
            value_slots: &[],
            suppress_after: &[
                "-if",
                "--ignore-file",
                "-ie",
                "--ignore-ext",
                "-id",
                "--ignore-dir",
                "-i",
                "--ignore",
            ],
            scope_flags: false,
        },
    ],
};
