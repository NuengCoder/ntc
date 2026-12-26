use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.back.title".into(), "BACK คำสั่ง:".into());

    m.insert(
        "help.back.usage".into(),
        "back [n] ## กลับไปยังไดเรกทอรีหลัก (หรือ n ระดับ)".into(),
    );

    m.insert(
        "help.back.example1".into(),
        "back ## กลับไปยังไดเรกทอรีหลัก".into(),
    );
    m.insert("help.back.usage_n".into(), "back <n> ## ขึ้นไป n ระดับไดเร็กทอรี".into());
    m.insert("help.back.note".into(), "back ย้ายไปยังโฟลเดอร์แม่ของระบบไฟล์; tpb กลับไปยังตำแหน่ง teleport ก่อนหน้า".into());
    m.insert("help.back.example2".into(), "back 2 ## ขึ้นไปสองระดับไดเรกทอรี".into());
}
