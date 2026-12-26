use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.gos.title".into(), "GOS คำสั่ง:".into());

    m.insert(
        "help.gos.usage".into(),
        "gos ## แสดงรายการไดเรกทอรีย่อยและเลือกหนึ่ง".into(),
    );

    m.insert(
        "help.gos.example1".into(),
        "gos ## เลือกไดเรกทอรีย่อยแบบโต้ตอบ".into(),
    );
    m.insert("help.gos.note".into(), "ป้อนตัวเลขเพื่อเข้าสู่โฟลเดอร์นั้น 0 ยังคงอยู่ในไดเร็กทอรีปัจจุบัน".into());
}
