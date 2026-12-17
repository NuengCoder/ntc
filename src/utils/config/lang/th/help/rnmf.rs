use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmf.title".into(), "RNMF คำสั่ง:".into());

    m.insert(
        "help.rnmf.usage".into(),
        "rnmf <ชื่อเดิม|รูปแบบ> <ชื่อใหม่|รูปแบบ> [-f] | rnmf -s \" \" -rp \"_\" [-e|--ext mp3,mp4] ## เปลี่ยนชื่อไฟล์หนึ่งไฟล์หรือหลายไฟล์ ('*' เก็บข้อความที่จับได้; flags แทนข้อความในชื่อ)"
            .into(),
    );

    m.insert(
        "help.rnmf.example1".into(),
        "rnmf a.txt b.txt ## เปลี่ยนชื่อไฟล์".into(),
    );

    m.insert(
        "help.rnmf.example2".into(),
        "rnmf *.ntc.ral *.ntc_ral ## เปลี่ยนชื่อหลายไฟล์พร้อมกัน".into(),
    );
}
