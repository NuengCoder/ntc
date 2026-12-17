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
}
