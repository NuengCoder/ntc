use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmf.title".into(), "RNMF คำสั่ง:".into());

    m.insert(
        "help.rnmf.usage".into(),
        "rnmf <ชื่อเดิม|รูปแบบ> <ชื่อใหม่|รูปแบบ> [-f] ## เปลี่ยนชื่อไฟล์ (เดิมเป็นรูปแบบ ใหม่ต้องเป็นรูปแบบด้วย)"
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
