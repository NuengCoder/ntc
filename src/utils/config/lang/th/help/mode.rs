use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.mode.admin".into(),
        "mode admin ## ออกและเปิด ntc ใหม่ในฐานะ Administrator".into(),
    );

    m.insert(
        "help.mode.example1".into(),
        "mode hp ## เปิดโหมดประสิทธิภาพสูง".into(),
    );

    m.insert(
        "help.mode.example2".into(),
        "mode admin ## เปิดใหม่ในฐานะ Administrator".into(),
    );

    m.insert(
        "help.mode.hp".into(),
        "mode hp ## เปิดโหมดประสิทธิภาพสูง (ไม่มีข้อความต้อนรับ ป้ายสั้น ไม่มีคำแนะนำขณะไม่ได้ใช้งาน)".into(),
    );

    m.insert(
        "help.mode.normal".into(),
        "mode normal ## ปิดโหมดประสิทธิภาพสูง (Windows: เปิดใหม่โดยไม่ยกระดับสิทธิ์)".into(),
    );

    m.insert("help.mode.title".into(), "โหมด:".into());
    m.insert("help.mode.note".into(), "hp ใช้ได้เฉพาะขณะรัน; ค่า git/datetime ที่บันทึกไว้จะกลับมาเมื่อใช้ normal. admin จะเปิด ntc ใหม่ด้วยสิทธิ์ผู้ดูแลระบบบน Windows.".into());
    m.insert("help.mode.example3".into(), "mode normal ## กลับสู่โหมดปกติ".into());
}
