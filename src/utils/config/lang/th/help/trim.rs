use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.trim.title".into(), "TRIM คำสั่ง:".into());

    m.insert(
        "help.trim.usage".into(),
        "trim <pattern> [ข้อความ] ## ลบทุกครั้งที่พบ <pattern> (จากข้อความหรืออินพุตไปป์)".into(),
    );

    m.insert(
        "help.trim.example1".into(),
        "echo nice ... bro ... | trim \" ...\" ## ตัดแพตเทิร์นออกจากข้อความที่ส่งผ่านไปป์ (แบบอินไลน์: trim \" ...\" \"nice ... bro ...\")".into(),
    );
    m.insert("help.trim.note".into(), "แบบฟอร์มอินไลน์: ตัด <pattern> <text> รูปแบบไปป์: ทุกอาร์กิวเมนต์เป็นรูปแบบ การจับคู่เป็นสตริงย่อยธรรมดาและคำนึงถึงขนาดตัวพิมพ์ การหลบหนีของ ANSI จะถูกถอดออกก่อน".into());
    m.insert("help.trim.example2".into(), "trim \" (copy)\" \"report (copy).pdf\" ## ลบข้อความในบรรทัด".into());
    m.insert("help.trim.example3".into(), "gs TODO | trim \"- \" \"[ ]\" ## โหมดไปป์: อาร์กิวเมนต์ทั้งหมดเป็นรูปแบบ".into());
    m.insert("help.trim.example4".into(), "echo \"[info] ready\" | trim \"[info] \" ## ตัดคำนำหน้าออกจากข้อความไปป์".into());
}
