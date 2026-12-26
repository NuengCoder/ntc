use std::collections::HashMap;

pub(crate) fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.user.create".into(),
        "user create <username> [password] ## สร้างบัญชีของระบบปฏิบัติการ ถ้าไม่ระบุรหัสผ่านจะถาม และจะยืนยันก่อนสร้างบัญชีที่ไม่มีรหัสผ่าน (ล้มเหลวถ้ามีอยู่แล้ว)".into(),
    );
    m.insert(
        "help.user.delete".into(),
        "user delete|rm|remove <username> [--purge] ## ลบบัญชี OS หลังยืนยัน [y/N] และ --purge จะลบโฮมไดเรกทอรีด้วย".into(),
    );
    m.insert(
        "help.user.example1".into(),
        "user create alice ## สร้าง alice แล้วป้อนรหัสผ่านตามที่ระบบถาม".into(),
    );
    m.insert(
        "help.user.example2".into(),
        "user ls ## แสดงบัญชีทั้งหมดพร้อม UID การเข้าสู่ระบบล่าสุด สิทธิ์ผู้ดูแล และสถานะล็อก".into(),
    );
    m.insert(
        "help.user.help".into(),
        "user help ## แสดงความช่วยเหลือนี้".into(),
    );
    m.insert(
        "help.user.list".into(),
        "user ls | list [--all] ## แสดงชื่อผู้ใช้ UID เข้าสู่ระบบล่าสุด sudo การล็อก และโฮม (--all รวมบัญชีระบบ)".into(),
    );
    m.insert(
        "help.user.lock".into(),
        "user lock <username> on|off ## ปิดหรือเปิดการเข้าสู่ระบบของบัญชี".into(),
    );
    m.insert(
        "help.user.login".into(),
        "user login <username> ## ตรวจสอบรหัสผ่านกับระบบปฏิบัติการ (รหัสผ่านของบัญชีอื่นต้องใช้สิทธิ์ root)".into(),
    );
    m.insert(
        "help.user.migrate".into(),
        "user migrate [--dry-run] ## สร้างบัญชี OS จาก users.toml เดิม แล้วเก็บไฟล์เดิม".into(),
    );
    m.insert(
        "help.user.note".into(),
        "บัญชีของระบบปฏิบัติการจริง - การจัดการต้องใช้สิทธิ์ root/Administrator ส่วน login ไม่ต้องยกระดับสิทธิ์"
            .into(),
    );
    m.insert(
        "help.user.supow".into(),
        "user supow <username> on|off ## เพิ่มหรือถอดสมาชิกกลุ่มผู้ดูแลระบบ".into(),
    );
    m.insert("help.user.title".into(), "ผู้ใช้:".into());
    m.insert("help.user.example3".into(), "user login alice ## ตรวจสอบรหัสผ่านด้วย OS".into());
    m.insert("help.user.example4".into(), "user delete alice --purge ## ลบบัญชีและโฮมโฟลเดอร์".into());
    m.insert("help.user.example5".into(), "user supow alice on ## เพิ่มอลิซให้กับผู้ดูแลระบบ".into());
    m.insert("help.user.example6".into(), "user lock alice on ## ปิดการใช้งานการเข้าสู่ระบบสำหรับอลิซ".into());
    m.insert("help.user.example7".into(), "user migrate --dry-run ## ดูตัวอย่างการย้ายจาก users.toml".into());
}
