use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.open.title".into(), "คำสั่ง OPEN:".into());

    m.insert(
        "help.open.usage".into(),
        "open [-e|--edit] <path> ## เปิดไฟล์ในเอดิเตอร์หรือโปรแกรมที่เหมาะ".into(),
    );

    m.insert(
        "help.open.folder".into(),
        "ไดเรกทอรีเปิดใน nfe ตัวเรียกดูไฟล์ของ ntc (ใช้ตัวจัดการไฟล์ของระบบเมื่อไม่มีเทอร์มินัล)".into(),
    );

    m.insert(
        "help.open.text".into(),
        "ข้อความ ซอร์สโค้ด และไฟล์ที่ยังไม่รู้จักนามสกุลเปิดในเอดิเตอร์ ntc (ne)".into(),
    );

    m.insert(
        "help.open.other".into(),
        "หน้าเว็บ รูป เสียง วิดีโอ PDF ไฟล์สำนักงาน ไฟล์บีบอัด และโปรแกรมเปิดด้วยโปรแกรมเริ่มต้นของระบบ".into(),
    );

    m.insert(
        "help.open.plain".into(),
        "ไฟล์ที่ไบต์แรกเป็นไบนารี (ไบต์ NUL) เปิดด้วยโปรแกรมเริ่มต้น ไม่ใช่เอดิเตอร์".into(),
    );

    m.insert(
        "help.open.edit".into(),
        "-e / --edit เปิดไฟล์ใดก็ได้ในเอดิเตอร์ ntc รวมถึงหน้าเว็บหรือไฟล์สื่อ".into(),
    );

    m.insert(
        "help.open.bare".into(),
        "ใส่พาธได้โดยไม่ต้องมีคำสั่ง: `index.html` และ `src/` จะเปิดทันที".into(),
    );

    m.insert(
        "help.open.example1".into(),
        "open index.html ## เปิดหน้าในเบราว์เซอร์".into(),
    );

    m.insert(
        "help.open.example2".into(),
        "open src/ ## เรียกดูโฟลเดอร์ใน nfe".into(),
    );

    m.insert(
        "help.open.example3".into(),
        "open notes.md ## แก้ไข notes.md ในเอดิเตอร์ ntc".into(),
    );

    m.insert(
        "help.open.example4".into(),
        "open -e index.html ## แก้ไขหน้าในเอดิเตอร์ ntc".into(),
    );
    m.insert("help.open.example5".into(), "open report.pdf ## เปิดด้วยโปรแกรมเริ่มต้น OS".into());
    m.insert("help.open.example6".into(), "open data.bin ## ไฟล์ไบนารีเปิดขึ้นด้วยโปรแกรม OS".into());
    m.insert("help.open.example7".into(), "index.html ## เส้นทางเปล่าทำงานโดยไม่ต้อง 'เปิด'".into());
}
