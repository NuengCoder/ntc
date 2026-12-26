//! Help sections owned by the `ran` command module: `print_ran_help`.

use crate::shell::help::format::*;
use crate::shell::help::outln;
use crate::t;
use crate::utils::theme::style::ThemeColorize;

pub(crate) fn print_ran_help_section() {
    section_header("help.ran.title");
    usage("help.ran.run");
    usage("help.ran.target");
    usage("help.ran.dry_run");
    usage("help.ran.add");
    usage("help.ran.edit");
    usage("help.ran.init");
    usage("help.ran.deinit");
    usage("help.ran.list");
    usage("help.ran.info");
    usage("help.ran.check");
    usage("help.ran.fmt");
    usage("help.ran.help");
    if crate::shell::entry::in_interactive_shell() {
        usable_note("help.ran.shell_note");
    }
    usable_note("help.ran.hooks");
    usable_note("help.ran.platforms");
    outln!("{}", t!("help.examples_header").green());
    example_row("help.ran.example1");
    example_row("help.ran.example2");
    example_row("help.ran.example3");
    example_row("help.ran.example4");
    example_row("help.ran.example5");
    example_row("help.ran.example6");
    example_row("help.ran.example7");
    example_row("help.ran.example8");
    example_row("help.ran.example9");
    example_row("help.ran.example10");
}
