use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.theme.add".into(),
        "theme add <name> ## สร้างธีมใหม่ (เปิดในตัวแก้ไข)".into(),
    );

    m.insert(
        "help.theme.current".into(),
        "theme current ## แสดงชื่อและรายละเอียดธีมปัจจุบัน".into(),
    );

    m.insert(
        "help.theme.edit".into(),
        "theme edit [name] ## แก้ไขธีม (หรือเปิดไดเรกทอรีธีม)".into(),
    );

    m.insert(
        "help.theme.example1".into(),
        "theme list ## แสดงธีมทั้งหมด".into(),
    );

    m.insert(
        "help.theme.example2".into(),
        "theme dark ## สลับไปใช้ธีม 'dark'".into(),
    );

    m.insert(
        "help.theme.example3".into(),
        "theme current ## แสดงข้อมูลธีมปัจจุบัน".into(),
    );

    m.insert(
        "help.theme.example4".into(),
        "theme add mytheme ## สร้างธีมใหม่".into(),
    );

    m.insert(
        "help.theme.export".into(),
        "theme export <name> ## ส่งออกธีมไปยังไฟล์ .ntc_theme".into(),
    );

    m.insert(
        "help.theme.import".into(),
        "theme import <file> ## นำเข้าธีมจากไฟล์ .ntc_theme".into(),
    );

    m.insert(
        "help.theme.info".into(),
        "theme info <name> ## แสดงข้อมูลเมตาและจำนวนสีของธีม".into(),
    );

    m.insert(
        "help.theme.interactive".into(),
        "theme ## ตัวจัดการธีมแบบโต้ตอบ (เมนู)".into(),
    );

    m.insert("help.theme.list".into(), "theme list ## แสดงธีมทั้งหมด".into());

    m.insert(
        "help.theme.make".into(),
        "theme make [name] ## สร้างเทมเพลตธีมใน CWD".into(),
    );

    m.insert(
        "help.theme.reload".into(),
        "theme reload ## โหลดธีมจากดิสก์ใหม่".into(),
    );

    m.insert(
        "help.theme.rm".into(),
        "theme rm <name...> [-f|--force] ## ลบธีม".into(),
    );

    m.insert(
        "help.theme.rnm".into(),
        "theme rnm <old> to <new> ## เปลี่ยนชื่อธีม".into(),
    );

    m.insert(
        "help.theme.switch".into(),
        "theme use <name> ## สลับไปใช้ธีมตามชื่อ".into(),
    );

    m.insert("help.theme.title".into(), "คำสั่งธีม (THEME):".into());

    m.insert(
        "help.theme.update".into(),
        "theme update <name> ## เพิ่มฟิลด์ที่ขาดให้ธีมที่มีอยู่".into(),
    );

    m.insert(
        "help.theme.where".into(),
        "theme where ## แสดงตำแหน่งไดเรกทอรีธีม".into(),
    );

    m.insert(
        "help.theme.install".into(),
        "theme install ## ติดตั้งธีมจากแคตตาล็อก GitHub ของ ntc".into(),
    );
    m.insert("help.theme.check".into(), "theme check <file> ## ตรวจสอบไฟล์ .ntc_theme".into());
    m.insert("help.theme.example5".into(), "theme info aura ## แสดงข้อมูลเมตาและจำนวนสี".into());
    m.insert("help.theme.example6".into(), "theme where ## แสดงโฟลเดอร์ธีม".into());
    m.insert("help.theme.example7".into(), "theme make mytheme ## สร้างเทมเพลตธีมที่นี่".into());
    m.insert("help.theme.example8".into(), "theme edit aura ## แก้ไขธีมที่มีอยู่".into());
    m.insert("help.theme.example9".into(), "theme export aura ## ส่งออกเป็น .ntc_theme".into());
    m.insert("help.theme.example10".into(), "theme import aura.ntc_theme ## นำเข้าไฟล์ธีม".into());
    m.insert("help.theme.example11".into(), "theme install ## ติดตั้งธีมจากแค็ตตาล็อก".into());
    m.insert("help.theme.example12".into(), "theme rnm aura to aurora ## เปลี่ยนชื่อธีม".into());
    m.insert("help.theme.example13".into(), "theme rm oldtheme -f ## ลบโดยไม่มีการยืนยัน".into());
    m.insert("help.theme.example14".into(), "theme reload ## โหลดธีมจากดิสก์อีกครั้ง".into());
    m.insert("help.theme.example15".into(), "theme update aura ## เพิ่มฟิลด์ที่ขาดหายไปจากธีมที่มีอยู่".into());
    m.insert("help.theme.example16".into(), "theme check mytheme.ntc_theme ## ตรวจสอบไฟล์ธีม".into());
}
