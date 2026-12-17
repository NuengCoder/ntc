use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.open.usage".into(),
        "วิธีใช้: open [-e|--edit] <path>".into(),
    );

    m.insert(
        "cmd.open.not_found".into(),
        "ไม่มีไฟล์หรือไดเรกทอรีนี้: {}".into(),
    );

    m.insert(
        "cmd.open.opened_folder".into(),
        "เปิด {} ในตัวจัดการไฟล์แล้ว".into(),
    );

    m.insert(
        "cmd.open.opened_external".into(),
        "เปิด {} ด้วยโปรแกรมเริ่มต้นแล้ว".into(),
    );

    m.insert(
        "cmd.open.launch_failed".into(),
        "เริ่ม {} สำหรับไฟล์นี้ไม่ได้: {}".into(),
    );
}
