use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ipcfg.title".into(), "IPCFG คำสั่ง:".into());

    m.insert(
        "help.ipcfg.usage".into(),
        "ipcfg [ชื่อ] ## แสดงอะแดปเตอร์เครือข่ายแบบ ipconfig/ifconfig".into(),
    );

    m.insert(
        "help.ipcfg.example1".into(),
        "ipcfg ## แสดงอะแดปเตอร์เครือข่าย".into(),
    );
    m.insert("help.ipcfg.note".into(), "ตัวกรองชื่อไม่คำนึงถึงขนาดตัวพิมพ์และตรงกับส่วนหนึ่งของชื่ออะแด็ปเตอร์".into());
    m.insert("help.ipcfg.example2".into(), "ipcfg Wi-Fi ## แสดงอะแดปเตอร์ที่มีชื่อมี Wi-Fi".into());
}
