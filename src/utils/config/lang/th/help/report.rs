use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.report.title".into(), "คำสั่งรายงาน (REPORT):".into());

    m.insert(
        "help.report.project".into(),
        "report project <fmt> [path] --name <file> ## บันทึกรายงานโปรเจกต์ไว้ที่ <file>".into(),
    );

    m.insert(
        "help.report.clip".into(),
        "report clip <n> ## แสดงเนื้อหาคลิปบอร์ดทั้งหมด".into(),
    );

    m.insert(
        "help.report.example1".into(),
        "report project html . --name docs/project ## รายงาน HTML พร้อมต้นไม้ที่พับ/ขยายได้ บันทึกเป็น docs/project.html".into(),
    );

    m.insert("help.report.example2".into(), "report clip 1".into());
    m.insert("help.report.note".into(), "รูปแบบ: txt, json, md, html, pdf, docx, xlsx; รองรับแฟล็กละเว้น (-if/-ie/-id/-i)".into());
    m.insert("help.report.example3".into(), "report project json . --name docs/project ## รายงาน JSON".into());
    m.insert("help.report.example4".into(), "report project md src --name reports/src ## รายงานมาร์กดาวน์".into());
    m.insert("help.report.example5".into(), "report clip 2 ## แสดงรายการคลิปบอร์ด 2 แบบเต็ม".into());
}
