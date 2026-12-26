use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mv.title".into(), "MV คำสั่ง:".into());

    m.insert(
        "help.mv.usage".into(),
        "mv <src|@tp> <dst|@tp> [-f] ## ย้าย/เปลี่ยนชื่อไฟล์หรือไดเรกทอรี".into(),
    );

    m.insert(
        "help.mv.example1".into(),
        "mv old.txt new.txt ## เปลี่ยนชื่อไฟล์".into(),
    );
    m.insert("help.mv.usage_dir".into(), "mv <src> <existing_dir>/ [-f] ## ย้ายไปยังโฟลเดอร์และเก็บชื่อแหล่งที่มาไว้".into());
    m.insert("help.mv.usage_pattern".into(), "mv <pattern> <dir> [-f] ## ย้ายไฟล์ที่ตรงกัน (ไฟล์เท่านั้น สร้างโฟลเดอร์หากไม่มี)".into());
    m.insert("help.mv.note".into(), "ตัวถูกดำเนินการทั้งสองยอมรับเส้นทาง @tp -f เขียนทับเป้าหมายที่มีอยู่ ข้ามอุปกรณ์จะย้ายการคัดลอกแล้วลบ".into());
    m.insert("help.mv.example2".into(), "mv report.pdf docs/ ## ย้ายไฟล์ไปไว้ในโฟลเดอร์".into());
    m.insert("help.mv.example3".into(), "mv src/ archive/ ## ย้ายโฟลเดอร์".into());
    m.insert("help.mv.example4".into(), "mv *.log logs/ ## ย้ายไฟล์ .log ทุกไฟล์ไปที่ logs/".into());
    m.insert("help.mv.example5".into(), "mv @web/index.html @docs -f ## ย้ายจากจุดบันทึกและเขียนทับ".into());
}
