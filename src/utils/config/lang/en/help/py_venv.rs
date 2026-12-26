use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.py_venv.title".into(), "PYTHON COMMANDS:".into());

    m.insert(
        "help.py_venv.activate".into(),
        "py_venv ## Activate Python virtual environment (auto-detect)".into(),
    );

    m.insert(
        "help.py_venv.activate_path".into(),
        "py_venv <path> ## Activate specific venv path".into(),
    );

    m.insert(
        "help.py_venv.example1".into(),
        "py_venv ## Auto-activate Python venv".into(),
    );

    m.insert(
        "help.py_venv.example2".into(),
        "py_venv .venv ## Activate specific venv".into(),
    );
    m.insert("help.py_venv.note".into(), "Auto-detect looks for a virtual environment in the current folder; <path> selects a specific one.".into());
}
