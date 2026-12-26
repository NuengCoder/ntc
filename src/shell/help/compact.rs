//! Default `help`, plus the full reference behind `help --all`.

use crate::t;
use crate::utils::theme::style::ThemeColorize;

/// Default `help`: one line per command area (what it is), no subcommands or
/// examples. `help --all` still prints the full reference.
pub(crate) fn print_compact_help() {
    let a = |s: &str| crate::utils::terminal::asciify(s);
    outln!("{}", a("╔══════════════════════════════════════════════════════════════════╗"));
    outln!(
        "{}",
        a(&format!(
            "║{}║",
            format!(
                "{:^66}",
                format!(
                    "ntc {} - {}",
                    env!("CARGO_PKG_VERSION"),
                    t!("help.compact.title")
                )
            )
        ))
    );
    outln!("{}", a("╚══════════════════════════════════════════════════════════════════╝"));
    // Same convention as every other help page: a real entry starts with
    // `- ` and its description is muted, so the area name reads first.
    for (_, label, key) in crate::shell::commands::core::help::compact_entries() {
        outln!("  - {:<14} {}", label, t!(key).dimmed());
    }
    outln!();
    outln!("{}", t!("help.compact.footer").dimmed());
}

/// The full reference behind `help --all` (and `help <topic>` sections).
pub(crate) fn print_interactive_help() {
    let a = |s: &str| crate::utils::terminal::asciify(s);
    outln!("{}", a("╔══════════════════════════════════════════════════════════════════╗"));
    outln!(
        "{}",
        a(&format!(
            "║                     ntc {} - Interactive Help                 ║",
            env!("CARGO_PKG_VERSION")
        ))
    );
    outln!("{}", a("╚══════════════════════════════════════════════════════════════════╝"));
    outln!();

    let mut sections = crate::shell::commands::core::help::topics_in_order().peekable();
    while let Some(section) = sections.next() {
        (section.render)();
        if sections.peek().is_some() {
            crate::shell::help::format::section_gap();
        }
    }
}
