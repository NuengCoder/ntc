use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.say.title".into(), "SAY คำสั่ง:".into());

    m.insert(
        "help.say.usage".into(),
        "say <text> [--loop N] [-n|-t] ## พิมพ์ข้อความ (ไม่จัดเส้นทางไฟล์ใหม่)".into(),
    );

    m.insert(
        "help.say.example1".into(),
        "say \"hello\" ## พิมพ์ข้อความ".into(),
    );
    m.insert("help.say.note".into(), "การทำซ้ำตามค่าเริ่มต้นจะแยกบรรทัดกัน -t ทำการทำซ้ำในหนึ่งบรรทัด --loop สูงสุดคือ 10,000".into());
    m.insert("help.say.example2".into(), "say warning --loop 3 ## พิมพ์บรรทัดสามครั้ง".into());
    m.insert("help.say.example3".into(), "say ready --loop 3 -t ## ทำซ้ำในบรรทัดเดียว: พร้อม พร้อม พร้อม พร้อม".into());
    m.insert("help.say.example4".into(), "gs TODO | say ## อินพุตแบบท่อ Echo".into());
}
