use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.local.title".into(), "LOCAL คำสั่ง:".into());

    m.insert(
        "help.local.init".into(),
        "local init ## สร้างเทมเพลต ntconfig.toml (แบบ comment)".into(),
    );

    m.insert(
        "help.local.help".into(),
        "local help ## แสดงการใช้งานคำสั่ง local".into(),
    );

    m.insert(
        "help.local.deinit".into(),
        "local deinit ## ลบ ntconfig.toml จากไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "help.local.example1".into(),
        "local init ## สร้างเทมเพลต ntconfig.toml ที่นี่".into(),
    );
    m.insert("help.local.note".into(), "ntconfig.toml ในเครื่องจะแทนที่การตั้งค่าส่วนกลางสำหรับโฟลเดอร์ปัจจุบัน".into());
    m.insert("help.local.example2".into(), "local help ## แสดงการใช้คำสั่งในเครื่อง".into());
    m.insert("help.local.example3".into(), "local deinit ## ลบ ntconfig.toml".into());
}
