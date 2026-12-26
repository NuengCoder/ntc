use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.py_devenv.title".into(),
        "PY_DEACTIVATE ຄຳສັ່ງ:".into(),
    );

    m.insert(
        "help.py_devenv.usage".into(),
        "py_devenv ## ປິດໃຊ້ງານ virtual environment ປັດຈຸບັນ".into(),
    );

    m.insert(
        "help.py_devenv.example1".into(),
        "py_devenv ## ປິດໃຊ້ງານ venv".into(),
    );
}
