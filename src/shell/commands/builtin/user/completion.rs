//! Static subcommand/flag completions for the `user` command.
//!
//! Usernames come from the live backend through the hinter's dynamic
//! provider; the static value slots are `on`/`off` after `supow`/`lock` and
//! the management flags.

use crate::shell::commands::core::completion::{CompletionNode, CompletionSpec};

pub(crate) static COMPLETION: CompletionSpec = CompletionSpec {
    root: &[
        "create", "delete", "help", "list", "lock", "login", "ls", "migrate", "remove", "rm",
        "supow",
    ],
    flat: false,
    nodes: &[
        CompletionNode::at(&[&["lock"], &["*"]], &["on", "off"]),
        CompletionNode::at(&[&["supow"], &["*"]], &["on", "off"]),
        CompletionNode::at(&[&["delete"], &["*"]], &["--purge"]),
        CompletionNode::at(&[&["rm"], &["*"]], &["--purge"]),
        CompletionNode::at(&[&["remove"], &["*"]], &["--purge"]),
        CompletionNode::at(&[&["ls"], &["*"]], &["--all"]),
        CompletionNode::at(&[&["list"], &["*"]], &["--all"]),
        CompletionNode::at(&[&["migrate"], &["*"]], &["--dry-run"]),
    ],
};
