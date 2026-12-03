//! Static subcommand/flag completions for the `nms` command.

use crate::shell::commands::core::completion::{CompletionNode, CompletionSpec};

pub(crate) static COMPLETION: CompletionSpec = CompletionSpec {
    root: &["scan", "help"],
    flat: false,
    nodes: &[CompletionNode::at(
        &[&["scan"]],
        &["-d", "--depth", "-s", "--size", "-l", "--long", "--care"],
    )],
};
