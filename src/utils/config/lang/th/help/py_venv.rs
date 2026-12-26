use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.py_venv.title".into(),
        "คำสั่ง Python (PYTHON):".into(),
    );

    m.insert(
        "help.py_venv.activate".into(),
        "py_venv ## เปิดใช้งานสภาพแวดล้อม virtual Python (ตรวจจับอัตโนมัติ)".into(),
    );

    m.insert(
        "help.py_venv.activate_path".into(),
        "py_venv <path> ## เปิดใช้งานเส้นทาง venv เฉพาะ".into(),
    );

    m.insert(
        "help.py_venv.example1".into(),
        "py_venv ## เปิดใช้งาน Python venv อัตโนมัติ".into(),
    );

    m.insert(
        "help.py_venv.example2".into(),
        "py_venv .venv ## เปิดใช้งาน venv เฉพาะ".into(),
    );
    m.insert("help.py_venv.note".into(), "ตรวจหาสภาพแวดล้อมเสมือนในโฟลเดอร์ปัจจุบันโดยอัตโนมัติ <path> เลือกอันที่เจาะจง".into());
}
