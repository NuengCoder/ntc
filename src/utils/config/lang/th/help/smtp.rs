use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.smtp.title".into(), "SMTP คำสั่ง:".into());

    m.insert(
        "help.smtp.usage".into(),
        "smtp ## ไคลเอนต์อีเมล SMTP (--id, -i, -u, -pwd, -s, -b, -f, --to)".into(),
    );

    m.insert(
        "help.smtp.example1".into(),
        "smtp --id 1 ## เปิดโปรไฟล์ไคลเอนต์ SMTP 1".into(),
    );
    m.insert("help.smtp.usage_init".into(), "smtp -i ## สร้างโปรไฟล์แบบโต้ตอบ".into());
    m.insert("help.smtp.usage_profile".into(), "smtp -i <server> -p <port> -u <user> -pwd <password> ## สร้างโปรไฟล์โดยตรง".into());
    m.insert("help.smtp.usage_ls".into(), "smtp --id-ls ## แสดงรายการโปรไฟล์ที่บันทึกไว้".into());
    m.insert("help.smtp.usage_send".into(), "smtp --id <id> --to <email> -s <subject> -b <body> ## ส่งจดหมาย".into());
    m.insert("help.smtp.usage_attach".into(), "smtp --id <id> --to <email> -f report.pdf,images/ ## ส่งพร้อมไฟล์แนบ".into());
    m.insert("help.smtp.usage_info".into(), "smtp --id-info <id> [--deadlock] ## แสดงรายละเอียดโปรไฟล์หรือเปิดเผยรหัสผ่าน".into());
    m.insert("help.smtp.usage_rm".into(), "smtp --id-rm <id> ## ลบโปรไฟล์".into());
    m.insert("help.smtp.usage_template".into(), "smtp init [file] ## สร้างเทมเพลตการกำหนดค่า SMTP".into());
    m.insert("help.smtp.note".into(), "smtp --help แสดงรายการแฟล็กทั้งหมด; --deadlock สามารถแสดงหรือใช้รหัสผ่านที่บันทึกไว้ได้".into());
    m.insert("help.smtp.example2".into(), "smtp -i ## สร้างโปรไฟล์แบบโต้ตอบ".into());
    m.insert("help.smtp.example3".into(), "smtp --id-ls ## รายชื่อโปรไฟล์".into());
    m.insert("help.smtp.example4".into(), "smtp --id 1 --to someone@example.com -s \"Hello\" -b \"Body text\" ## ส่งข้อความ".into());
    m.insert("help.smtp.example5".into(), "smtp --id 1 --to a@b.c -f report.pdf -s \"Report\" -b \"See attached\" ## ส่งพร้อมแนบครับ".into());
    m.insert("help.smtp.example6".into(), "smtp --id-info 1 ## แสดงรายละเอียดโปรไฟล์".into());
    m.insert("help.smtp.example7".into(), "smtp --id-rm 1 ## ลบโปรไฟล์ 1".into());
}
