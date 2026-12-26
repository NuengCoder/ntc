use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.py_devenv.title".into(),
        "PY_DEACTIVATE COMMAND:".into(),
    );

    m.insert(
        "help.py_devenv.usage".into(),
        "py_devenv ## Deactivate current virtual environment".into(),
    );

    m.insert(
        "help.py_devenv.example1".into(),
        "py_devenv ## Deactivate venv".into(),
    );
}
