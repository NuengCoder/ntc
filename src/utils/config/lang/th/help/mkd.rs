use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mkd.title".into(), "MKD คำสั่ง:".into());

    m.insert(
        "help.mkd.usage".into(),
        "mkd <dir>[, ...] ## สร้างไดเรกทอรีใหม่".into(),
    );

    m.insert(
        "help.mkd.example1".into(),
        "mkd src/components ## สร้างไดเรกทอรี".into(),
    );
    m.insert("help.mkd.note".into(), "โฟลเดอร์พาเรนต์ที่ซ้อนกันจะถูกสร้างขึ้นโดยอัตโนมัติ ยอมรับไดเร็กทอรีที่มีอยู่แล้ว".into());
    m.insert("help.mkd.example2".into(), "mkd assets/images assets/icons ## สร้างหลายโฟลเดอร์".into());
    m.insert("help.mkd.example3".into(), "mkd @web/build ## สร้างโฟลเดอร์ในจุดบันทึก".into());
    m.insert("help.mkd.example4".into(), "mkd \"my project\" ## สร้างโฟลเดอร์ที่มีช่องว่างในชื่อ".into());
}
