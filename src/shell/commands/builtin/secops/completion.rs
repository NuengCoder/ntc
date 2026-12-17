//! Static subcommand/flag completions for the `secops` command.

use crate::shell::commands::core::completion::{CompletionNode, CompletionSpec};

pub(crate) static COMPLETION: CompletionSpec = CompletionSpec {
    root: &[
        "overview",
        "firewall",
        "hardening",
        "seos",
        "ports",
        "users",
        "scan",
        "audit",
        "report",
        "clear",
        "help",
        "exit",
    ],
    flat: false,
    nodes: &[
        CompletionNode::at(
            &[&["firewall", "fw"]],
            &[
                "status", "rules", "on", "off", "enable", "disable", "policy", "add", "remove",
                "block", "unblock", "program", "log", "profile", "reset", "export", "import",
            ],
        ),
        CompletionNode::at(&[&["firewall", "fw", "policy"]], &["allow", "block"]),
        CompletionNode::at(&[&["firewall", "fw", "log"]], &["on", "off"]),
        CompletionNode::at(
            &[&["firewall", "fw", "profile"]],
            &["domain", "private", "public", "on", "off"],
        ),
        CompletionNode::at(&[&["firewall", "fw", "add"]], &["tcp", "udp", "any"]),
        CompletionNode::at(
            &[&["firewall", "fw", "add"]],
            &["allow", "block", "in", "out"],
        ),
        CompletionNode::at(&[&["scan"]], &["--top"]),
        CompletionNode::at(&[&["report", "export"]], &["markdown", "json", "csv", "both", "all"]),
        CompletionNode::at(&[&["audit", "logs"]], &[]),
    ],
};
