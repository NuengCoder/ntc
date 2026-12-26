use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.head.title".into(), "HEAD คำสั่ง:".into());

    m.insert(
        "help.head.usage".into(),
        "head [N] [file] ## แสดง N บรรทัดแรก (ค่าเริ่มต้น 10)".into(),
    );

    m.insert(
        "help.head.example1".into(),
        "head 20 app.log ## 20 บรรทัดแรกของไฟล์ (หรืออินพุตที่ pipe เข้ามา)".into(),
    );
    m.insert("help.head.note".into(), "อาร์กิวเมนต์ไฟล์ที่ชัดเจนชนะเหนืออินพุตแบบไพพ์ ค่าเริ่มต้นคือ 10 บรรทัด".into());
    m.insert("help.head.example2".into(), "head app.log ## 10 บรรทัดแรกของไฟล์".into());
    m.insert("help.head.example3".into(), "gs TODO | head 5 ## 5 นัดแรกจากไปป์".into());
    m.insert("help.head.example4".into(), "head 3 < app.log ## 3 บรรทัดแรกจากอินพุตที่เปลี่ยนเส้นทาง".into());
}
