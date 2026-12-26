use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rmf.title".into(), "RMF คำสั่ง:".into());

    m.insert(
        "help.rmf.usage".into(),
        "rmf <file|pattern>[, ...] ## ลบไฟล์ ('*' ถามยืนยันสองครั้ง)".into(),
    );

    m.insert("help.rmf.example1".into(), "rmf old.log ## ลบไฟล์".into());
    m.insert("help.rmf.note".into(), "จับคู่เฉพาะไฟล์เท่านั้น; ใช้ rmd สำหรับไดเร็กทอรี ไวด์การ์ดจะถามสองครั้งก่อนลบ".into());
    m.insert("help.rmf.example2".into(), "rmf temp.csv notes.md ## ลบหลายไฟล์".into());
    m.insert("help.rmf.example3".into(), "rmf *.log ## แสดงรายการที่ตรงกัน จากนั้นถามสองครั้งก่อนที่จะลบ".into());
    m.insert("help.rmf.example4".into(), "rmf \"my notes.txt\" ## ลบไฟล์ที่มีช่องว่างในชื่อ".into());
    m.insert("help.rmf.example5".into(), "rmf @web/tmp.txt ## ลบไฟล์ภายในจุดบันทึก".into());
}
