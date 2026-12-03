//! Help section owned by the `user` command module.

use crate::shell::help::format::*;
use crate::shell::help::outln;
use crate::t;
use crate::utils::theme::style::ThemeColorize;

pub(crate) fn print_user_help_section() {
    section_header("help.user.title");
    usage("help.user.create");
    usage("help.user.list");
    usage("help.user.login");
    usage("help.user.delete");
    usage("help.user.supow");
    usage("help.user.lock");
    usage("help.user.migrate");
    usage("help.user.help");
    outln!();
    outln!("{}", t!("help.user.note").dimmed());
    outln!();
    outln!("{}", t!("help.examples_header").green());
    example_row("help.user.example1");
    example_row("help.user.example2");
}
