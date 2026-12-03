use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.uptimi.title".into(), "คำสั่ง UPTIMI:".into());

    m.insert(
        "help.uptimi.usage".into(),
        "uptimi ## แสดงเวลาปัจจุบัน เวลาทำงานของระบบ และค่าโหลดเฉลี่ย".into(),
    );

    m.insert(
        "help.uptimi.example1".into(),
        "uptimi ## แสดงระยะเวลาที่ระบบทำงานมา".into(),
    );
}
