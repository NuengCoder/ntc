use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.size.care".into(),
        "size --care ## คำนวณขนาดรวมทุกอย่าง (โหมด care)".into(),
    );

    m.insert(
        "help.size.example1".into(),
        "size ## แสดงขนาดไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "help.size.example2".into(),
        "size ../src ## แสดงขนาดของไดเรกทอรีอื่น".into(),
    );

    m.insert(
        "help.size.example3".into(),
        "size Cargo.toml ## แสดงขนาดของไฟล์".into(),
    );

    m.insert(
        "help.size.example4".into(),
        "size @web --care -t ## โหมด care พร้อมเวลาที่ใช้สำหรับจุดเทเลพอร์ต".into(),
    );

    m.insert(
        "help.size.path".into(),
        "size -p, --path <path|@tp> ## แสดงขนาดของไฟล์ เส้นทาง หรือจุดเทเลพอร์ตที่ระบุ".into(),
    );

    m.insert(
        "help.size.size".into(),
        "size ## แสดงขนาดไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "help.size.time".into(),
        "size -t, --time ## แสดงเวลาที่ใช้".into(),
    );

    m.insert("help.size.title".into(), "คำสั่งขนาด (SIZE):".into());

    m.insert(
        "help.size.ignore".into(),
        "size -i, --ignore <file|dir/> ## ซ่อนไฟล์ตามชื่อ/glob; / ต่อท้ายหมายถึงไดเรกทอรี".into(),
    );

    m.insert(
        "help.size.ignore_dir".into(),
        "size -id, --ignore-dir <name|glob,...> ## ซ่อนไดเรกทอรีตามชื่อหรือ glob (node_*, build/)".into(),
    );

    m.insert(
        "help.size.ignore_ext".into(),
        "size -ie, --ignore-ext <ext,...> ## ซ่อนไฟล์ตามนามสกุล (log, .tmp, *.bak)".into(),
    );

    m.insert(
        "help.size.ignore_file".into(),
        "size -if, --ignore-file <name|glob,...> ## ซ่อนไฟล์ตามชื่อหรือ glob (*.log, Makefile)".into(),
    );
    m.insert("help.size.example5".into(), "size -ie log,tmp -id node_modules,build/ ## ซ่อนส่วนขยายและโฟลเดอร์".into());
}
