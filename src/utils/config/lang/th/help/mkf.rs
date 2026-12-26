use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mkf.title".into(), "MKF คำสั่ง:".into());

    m.insert(
        "help.mkf.usage".into(),
        "mkf <file>[, ...] ## สร้างไฟล์ใหม่".into(),
    );

    m.insert(
        "help.mkf.example1".into(),
        "mkf index.html ## สร้างไฟล์ใหม่".into(),
    );
    m.insert("help.mkf.note".into(), "รายการสามารถคั่นด้วยเครื่องหมายจุลภาคหรือช่องว่าง ไฟล์ที่มีอยู่จะพิมพ์เฉพาะคำเตือนเท่านั้น".into());
    m.insert("help.mkf.example2".into(), "mkf src/main.rs src/lib.rs ## สร้างไฟล์หลายไฟล์".into());
    m.insert("help.mkf.example3".into(), "mkf docs/notes/todo.md ## สร้างโฟลเดอร์หลักที่ขาดหายไปด้วย".into());
    m.insert("help.mkf.example4".into(), "mkf @web/todo.txt ## สร้างไฟล์ในจุดบันทึก".into());
    m.insert("help.mkf.example5".into(), "mkf \"my notes.txt\" ## สร้างไฟล์ที่มีช่องว่างในชื่อ".into());
}
