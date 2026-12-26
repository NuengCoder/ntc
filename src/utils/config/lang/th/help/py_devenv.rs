use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.py_devenv.title".into(),
        "PY_DEACTIVATE คำสั่ง:".into(),
    );

    m.insert(
        "help.py_devenv.usage".into(),
        "py_devenv ## ปิดใช้งานสภาพแวดล้อม virtual ปัจจุบัน".into(),
    );

    m.insert(
        "help.py_devenv.example1".into(),
        "py_devenv ## ปิดใช้งาน venv".into(),
    );
}
