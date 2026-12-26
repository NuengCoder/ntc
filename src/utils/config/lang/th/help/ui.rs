use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ui.title".into(), "UI คำสั่ง:".into());

    m.insert(
        "help.ui.usage".into(),
        "ui [normal|modern] ## แสดงหรือตั้งโหมด UI (normal ใช้ ASCII อย่างง่าย; modern ใช้อักขระวาดกรอบ)"
            .into(),
    );

    m.insert(
        "help.ui.example1".into(),
        "ui normal ## เปลี่ยนเป็น UI แบบ ASCII อย่างง่าย".into(),
    );

    m.insert(
        "help.ui.example2".into(),
        "ui modern ## เปลี่ยนเป็น UI แบบวาดกรอบเต็มรูปแบบ".into(),
    );
    m.insert("help.ui.example3".into(), "ui ## แสดงโหมด UI ปัจจุบัน".into());
}
