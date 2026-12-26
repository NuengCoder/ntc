//! Help section owned by the `py_devenv` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_py_devenv_help_section() {
    print_section(
        "help.py_devenv.title",
        &["help.py_devenv.usage"],
        &[],
        &["help.py_devenv.example1"],
    );
}
