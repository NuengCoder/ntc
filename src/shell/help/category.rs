//! `help --category`: the compact index grouped by command area.

use crate::t;
use crate::utils::theme::style::ThemeColorize;

pub(crate) fn print_category_help() {
    let a = |s: &str| crate::utils::terminal::asciify(s);
    outln!("{}", a("╔══════════════════════════════════════════════════════════════════╗"));
    outln!(
        "{}",
        a(&format!(
            "║{:^66}║",
            format!(
                "ntc {} - {}",
                env!("CARGO_PKG_VERSION"),
                t!("help.category.title")
            )
        ))
    );
    outln!("{}", a("╚══════════════════════════════════════════════════════════════════╝"));
    for category in crate::shell::commands::core::help::categories() {
        outln!();
        outln!("{}", t!(category.key));
        for topic in category.commands {
            if let Some((_, label, key)) = crate::shell::commands::core::help::compact_entry(topic) {
                outln!("  - {:<14} {}", label, t!(key).dimmed());
            }
        }
    }
    outln!();
    outln!("{}", t!("help.category.footer").dimmed());
}
