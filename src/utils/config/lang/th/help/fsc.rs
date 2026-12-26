use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fsc.title".into(), "FSC คำสั่ง:".into());

    m.insert(
        "help.fsc.usage".into(),
        "fsc <pattern> [-d <n>] [-c|--care] [--no-fuzzy] ## ค้นหาไฟล์ เลือกหนึ่งเพื่อแสดงและคัดลอกได้"
            .into(),
    );

    m.insert(
        "help.fsc.example1".into(),
        "fsc config ## ค้นหาไฟล์ที่ตรงและแสดง".into(),
    );
    m.insert("help.fsc.example2".into(), "fsc main.rs -d 3 ## ค้นหาและแสดงผลการแข่งขัน".into());
    m.insert("help.fsc.example3".into(), "fsc main --no-fuzzy ## แน่นอน/บางส่วนเท่านั้น".into());
}
