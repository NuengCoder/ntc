use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cp.title".into(), "CP คำสั่ง:".into());

    m.insert(
        "help.cp.usage".into(),
        "cp <src|@tp> <dst|@tp> [-f] ## คัดลอกไฟล์หรือไดเรกทอรี".into(),
    );

    m.insert(
        "help.cp.example1".into(),
        "cp file.txt backup.txt ## คัดลอกไฟล์".into(),
    );
    m.insert("help.cp.usage_dir".into(), "cp <src> <existing_dir>/ [-f] ## คัดลอกลงในโฟลเดอร์และเก็บชื่อแหล่งที่มาไว้".into());
    m.insert("help.cp.usage_pattern".into(), "cp <pattern> <dir> [-f] ## คัดลอกไฟล์ที่ตรงกัน (ไฟล์เท่านั้น สร้างโฟลเดอร์หากไม่มี)".into());
    m.insert("help.cp.note".into(), "ตัวถูกดำเนินการทั้งสองยอมรับเส้นทาง @tp -f เขียนทับเป้าหมายที่มีอยู่ แหล่งที่มาของไวด์การ์ดจะจับคู่ไฟล์เท่านั้นและต้องการปลายทางของไดเร็กทอรี".into());
    m.insert("help.cp.example2".into(), "cp report.pdf docs/ ## คัดลอกไฟล์หนึ่งไฟล์ไปยังโฟลเดอร์ที่มีอยู่".into());
    m.insert("help.cp.example3".into(), "cp src/ src-backup ## คัดลอกโฟลเดอร์และเนื้อหาในนั้น".into());
    m.insert("help.cp.example4".into(), "cp *.py out/ ## คัดลอกไฟล์ .py ทุกไฟล์ลงใน out/".into());
    m.insert("help.cp.example5".into(), "cp @web/index.html @docs -f ## คัดลอกจากจุดบันทึกและเขียนทับ".into());
}
