//! Help sections owned by the `time` command module: the `time` reference and `time` contextual help.

use crate::shell::help::format::*;
use crate::shell::help::outln;
use crate::shell::help::print_cr;
use crate::t;

pub(crate) fn print_time_help_section() {
    print_section(
        "help.time.title",
        &[
            "help.time.run",
            "help.time.compare",
            "help.time.bench",
            "help.time.count",
            "help.time.help",
        ],
        &[
            "help.time.note",
        ],
        &[
            "help.time.example1",
            "help.time.example2",
            "help.time.example3",
            "help.time.example4",
            "help.time.example5",
        ],
    );
}

pub(crate) fn print_time_context_help(parts: &[&str], lowers: &[String]) -> bool {
    let last = lowers.last().map(|s| s.as_str()).unwrap_or("");
    match last {
        "--count" => {
            outln!("{}", t!("help.time.count"));
            return true;
        }
        "--bench" => {
            outln!("{}", t!("help.time.bench"));
            return true;
        }
        "--compare" | "--with" => {
            outln!("{}", t!("help.time.compare"));
            return true;
        }
        _ => {}
    }
    if parts.len() == 1 {
        for flag in ["--count", "--bench", "--compare", "--help"] {
            outln!("{}", flag);
        }
        return true;
    }
    print_cr();
    true
}
