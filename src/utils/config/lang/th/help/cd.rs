use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cd.title".into(), "CD คำสั่ง:".into());

    m.insert(
        "help.cd.usage".into(),
        "cd <path|file> ## นำทางไปยังไดเรกทอรี (ไฟล์จะไปยังไดเรกทอรีหลัก)".into(),
    );

    m.insert(
        "help.cd.cd_tp".into(),
        "cd to <tp_name> ## เทเลพอร์ตไปยังจุดบันทึกที่บันทึกไว้".into(),
    );

    m.insert(
        "help.cd.example1".into(),
        "cd src ## นำทางไปยังไดเรกทอรี src".into(),
    );

    m.insert(
        "help.cd.example2".into(),
        "cd to web ## เทเลพอร์ตไปยังจุดบันทึก 'web'".into(),
    );
    m.insert("help.cd.usage_home".into(), "cd ## ไปที่โฮมไดเร็กตอรี่".into());
    m.insert("help.cd.usage_prev".into(), "cd - ## สลับกลับไปยังไดเร็กทอรีก่อนหน้า".into());
    m.insert("help.cd.note".into(), "cd จำไดเร็กทอรีก่อนหน้าสำหรับ cd - และเพิ่มไดเร็กทอรีเก่าลงในประวัติการ teleport".into());
    m.insert("help.cd.example3".into(), "cd ## ไปที่โฮมไดเร็กตอรี่".into());
    m.insert("help.cd.example4".into(), "cd src/main.rs ## ไปที่ src ซึ่งเป็นพาเรนต์ของไฟล์".into());
    m.insert("help.cd.example5".into(), "cd - ## กลับไปยังไดเร็กทอรีก่อนหน้า".into());
    m.insert("help.cd.example6".into(), "cd src ; cd - ## ไปที่ src แล้วย้อนกลับ".into());
}
