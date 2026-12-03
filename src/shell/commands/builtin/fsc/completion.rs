//! Static flag completions for the `fsc` command.

use crate::shell::commands::core::completion::{CompletionNode, CompletionSpec};

const FLAGS: &[&str] = &["-d", "--depth", "-c", "--care", "--no-fuzzy", "-no-fz"];

pub(crate) static COMPLETION: CompletionSpec = CompletionSpec {
    root: FLAGS,
    flat: false,
    nodes: &[CompletionNode {
        path: &[],
        case_sensitive: false,
        tokens: FLAGS,
        deeper: None,
        beyond: None,
        value_slots: &[],
        suppress_after: &["-d", "--depth"],
        scope_flags: false,
    }],
};
