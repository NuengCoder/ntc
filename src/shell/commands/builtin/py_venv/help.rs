//! Help section owned by the `py_venv` command module.

use crate::shell::help::format::print_section;

pub(crate) fn print_py_venv_help_section() {
    print_section(
        "help.py_venv.title",
        &[
            "help.py_venv.activate",
            "help.py_venv.activate_path",
        ],
        &[
            "help.py_venv.note",
        ],
        &[
            "help.py_venv.example1",
            "help.py_venv.example2",
        ],
    );
}
