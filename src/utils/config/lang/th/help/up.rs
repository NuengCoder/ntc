use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.up.title".into(), "UP คำสั่ง:".into());

    m.insert(
        "help.up.usage".into(),
        "up <file> <url> ## อัปโหลดไฟล์ (multipart POST เป็นค่าเริ่มต้น; --put, --raw, -a, --bearer, -F, -H, -d)".into(),
    );

    m.insert(
        "help.up.example1".into(),
        "up ./file.zip https://example.com/upload ## อัปโหลดไฟล์".into(),
    );
    m.insert("help.up.example2".into(), "up ./file.zip https://example.com/upload --put ## ใช้ PUT".into());
    m.insert("help.up.example3".into(), "up ./file.zip https://example.com/upload --raw ## ส่งไบต์ไฟล์ดิบ".into());
    m.insert("help.up.example4".into(), "up ./file.zip https://example.com/upload -a user:pass ## การรับรองความถูกต้องขั้นพื้นฐาน".into());
    m.insert("help.up.example5".into(), "up ./file.zip https://example.com/upload --bearer TOKEN ## โทเค็นผู้ถือ".into());
    m.insert("help.up.example6".into(), "up ./file.zip https://example.com/upload -F key=value ## เพิ่มฟิลด์แบบฟอร์ม".into());
}
