use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rmd.title".into(), "RMD คำสั่ง:".into());

    m.insert(
        "help.rmd.usage".into(),
        "rmd <dir>[, ...] ## ลบไดเรกทอรี; wildcard ลบทุกที่ตรงกันหลังยืนยัน".into(),
    );

    m.insert(
        "help.rmd.example1".into(),
        "rmd build ## ลบไดเรกทอรี build".into(),
    );
    m.insert("help.rmd.note".into(), "เฉพาะไดเรกทอรีที่ตรงกันเท่านั้น ไวด์การ์ดจะถามก่อนที่จะลบสิ่งใดๆ".into());
    m.insert("help.rmd.example2".into(), "rmd dist coverage ## ลบหลายโฟลเดอร์".into());
    m.insert("help.rmd.example3".into(), "rmd old_* ## แสดงรายการโฟลเดอร์ที่ตรงกัน จากนั้นขอการยืนยัน".into());
    m.insert("help.rmd.example4".into(), "rmd @web/cache ## ลบโฟลเดอร์ในจุดบันทึก".into());
}
