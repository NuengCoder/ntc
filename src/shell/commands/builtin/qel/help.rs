//! Help sections owned by the `qel` command module.

use crate::shell::help::format::print_section;
use crate::shell::help::outln;
use crate::t;

pub(crate) fn print_qel_help_section() {
    print_section(
        "help.qel.title",
        &[
            "help.qel.usage",
        ],
        &[
            "help.qel.section.syntax",
            "help.qel.section.model",
            "help.qel.section.rules",
            "help.qel.section.fields",
            "help.qel.section.vars",
            "help.qel.section.flags",
            "help.qel.section.control",
            "help.qel.section.functions",
            "help.qel.section.walkthrough",
        ],
        &[
            "help.qel.example1",
            "help.qel.example2",
            "help.qel.example3",
            "help.qel.example4",
            "help.qel.example5",
            "help.qel.example6",
            "help.qel.example7",
            "help.qel.example8",
            "help.qel.example9",
        ],
    );
}

pub(crate) fn print_qel_context_help(parts: &[&str], lowers: &[String]) -> bool {
    if parts.len() == 1 {
        outln!("{}", t!("help.context.qel.program"));
        return true;
    }
    if let Some(last) = lowers.last().map(|s| s.as_str()) {
        let base = last.split('=').next().unwrap_or(last);
        match base {
            "-F" | "--field-separator" => {
                outln!("{}", t!("help.context.qel.separator"));
                return true;
            }
            "-v" => {
                outln!("{}", t!("help.context.qel.variable"));
                return true;
            }
            "-f" | "--file" => {
                outln!("{}", t!("help.context.qel.program_file"));
                return true;
            }
            "-e" | "--program" => {
                outln!("{}", t!("help.context.qel.program_value"));
                return true;
            }
            _ => {}
        }
    }
    outln!("{}", t!("help.context.qel.run"));
    true
}
