use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.mode.admin_relaunch".into(),
        "กำลังเปิด ntc ใหม่ในฐานะ Administrator...".into(),
    );

    m.insert(
        "cmd.mode.elevate_fail".into(),
        "ไม่สามารถเปิดโพรเซสที่ยกระดับสิทธิ์: {}".into(),
    );

    m.insert(
        "cmd.mode.exe_fail".into(),
        "ไม่สามารถรับเส้นทางไฟล์ปฏิบัติการ: {}".into(),
    );

    m.insert(
        "cmd.mode.launch_fail".into(),
        "ไม่สามารถเปิดโพรเซส: {}".into(),
    );

    m.insert(
        "cmd.mode.normal_relaunch".into(),
        "กำลังเปิด ntc ใหม่ในโหมดปกติ...".into(),
    );

    m.insert(
        "cmd.mode.hp_enabled".into(),
        "เปิดโหมดประสิทธิภาพสูงแล้ว ปิดข้อความต้อนรับและคำแนะนำขณะไม่ได้ใช้งาน".into(),
    );

    m.insert(
        "cmd.mode.hp_already".into(),
        "โหมดประสิทธิภาพสูงเปิดอยู่แล้ว".into(),
    );

    m.insert("cmd.mode.hp_disabled".into(), "ปิดโหมดประสิทธิภาพสูงแล้ว".into());

    m.insert(
        "cmd.mode.hp_already_disabled".into(),
        "โหมดประสิทธิภาพสูงปิดอยู่แล้ว".into(),
    );

    m.insert(
        "cmd.mode.windows_only".into(),
        "mode เป็นคุณสมบัติเฉพาะของ Windows.".into(),
    );
    m.insert("cmd.mode.hp_enabled".into(), "เปิดโหมดประสิทธิภาพสูงแล้ว (ระงับ git integration และวันที่เวลาในพรอมป์ชั่วคราวโดยไม่แก้ config.toml)".into());
}
