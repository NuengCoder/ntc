use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmd.title".into(), "RNMD คำสั่ง:".into());

    m.insert(
        "help.rnmd.usage".into(),
        "rnmd <ชื่อเดิม|รูปแบบ> <ชื่อใหม่|รูปแบบ> [-f] | rnmd -s \" \" -rp \"_\" [-e|--ext mp3,mp4] ## เปลี่ยนชื่อโฟลเดอร์หนึ่งหรือหลายโฟลเดอร์ ('*' เก็บข้อความที่จับได้; flags แทนข้อความในชื่อ)"
            .into(),
    );

    m.insert(
        "help.rnmd.example1".into(),
        "rnmd src lib ## เปลี่ยนชื่อไดเรกทอรี".into(),
    );

    m.insert(
        "help.rnmd.example2".into(),
        "rnmd *.old *.new ## เปลี่ยนชื่อหลายไดเรกทอรีด้วยรูปแบบ".into(),
    );
    m.insert("help.rnmd.usage_flags".into(), "rnmd -s <text> -rp <text> [-f] ## แทนที่ข้อความในชื่อโฟลเดอร์ที่ตรงกัน".into());
    m.insert("help.rnmd.note".into(), "-s คือข้อความค้นหา, -rp เป็นการแทนที่, -f เขียนทับ การเปลี่ยนชื่อรูปแบบต้องใช้ '*' ในชื่อใหม่".into());
    m.insert("help.rnmd.example3".into(), "rnmd *.old *.new -f ## เปลี่ยนชื่อเป็นกลุ่มและเขียนทับเป้าหมาย".into());
    m.insert("help.rnmd.example4".into(), "rnmd -s \" \" -rp \"_\" ## แทนที่ช่องว่างในชื่อโฟลเดอร์".into());
    m.insert("help.rnmd.example5".into(), "rnmd @web/build @web/dist ## เปลี่ยนชื่อโฟลเดอร์ในจุดบันทึก".into());
}
