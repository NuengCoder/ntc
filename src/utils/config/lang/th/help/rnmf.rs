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
    m.insert("help.rnmf.usage_flags".into(), "rnmf -s <text> -rp <text> [-e|--ext mp3,mp4] [-f] ## แทนที่ข้อความในชื่อไฟล์ที่ตรงกัน".into());
    m.insert("help.rnmf.note".into(), "-s คือข้อความค้นหา, -rp เป็นการแทนที่, -e จำกัดส่วนขยาย, -f เขียนทับ การเปลี่ยนชื่อรูปแบบต้องใช้ '*' ในชื่อใหม่".into());
    m.insert("help.rnmf.example3".into(), "rnmf a.txt b.txt -f ## เขียนทับไฟล์ที่มีอยู่".into());
    m.insert("help.rnmf.example4".into(), "rnmf -s \" \" -rp \"_\" -e mp3,mp4 ## แทนที่ช่องว่างในชื่อสื่อ".into());
    m.insert("help.rnmf.example5".into(), "rnmf *.old *.new -f ## เปลี่ยนชื่อเป็นกลุ่มและเขียนทับเป้าหมาย".into());
}
