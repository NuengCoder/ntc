//! Static subcommand/flag completions for the `enhash` command.

use super::ALGORITHMS;
use crate::shell::commands::core::completion::{CompletionNode, CompletionSpec};

pub(crate) static COMPLETION: CompletionSpec = CompletionSpec {
    root: ALGORITHMS,
    flat: false,
    nodes: &[CompletionNode::at(&[], &["-o", "--output"])],
};
