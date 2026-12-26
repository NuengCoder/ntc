use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.tail.title".into(), "TAIL คำสั่ง:".into());

    m.insert(
        "help.tail.usage".into(),
        "tail [N] [file] ## แสดง N บรรทัดสุดท้าย (ค่าเริ่มต้น 10)".into(),
    );

    m.insert(
        "help.tail.example1".into(),
        "tail 20 app.log ## 20 บรรทัดสุดท้ายของ app.log".into(),
    );
    m.insert("help.tail.note".into(), "อาร์กิวเมนต์ไฟล์ที่ชัดเจนชนะเหนืออินพุตแบบไพพ์ ค่าเริ่มต้นคือ 10 บรรทัด".into());
    m.insert("help.tail.example2".into(), "tail app.log ## 10 บรรทัดสุดท้ายของไฟล์".into());
    m.insert("help.tail.example3".into(), "gs error | tail 10 ## 10 นัดหลังสุดจากไปป์".into());
    m.insert("help.tail.example4".into(), "tail 5 < app.log ## 5 บรรทัดสุดท้ายจากอินพุตที่เปลี่ยนเส้นทาง".into());
}
