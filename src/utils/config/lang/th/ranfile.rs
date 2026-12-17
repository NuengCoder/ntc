use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("ranfile.available_title".into(), "target ที่มี:".into());

    m.insert("ranfile.depends_on".into(), " ─> ขึ้นอยู่กับ: ".into());

    m.insert("ranfile.env_title".into(), "ตัวแปรสภาพแวดล้อม:".into());

    m.insert("ranfile.on_good".into(), "    เมื่อสำเร็จ: {}".into());

    m.insert("ranfile.on_bad".into(), "    เมื่อล้มเหลว: {}".into());

    m.insert(
        "ranfile.runner.hint".into(),
        "เรียก {} เพื่อดู target ที่มี.".into(),
    );

    m.insert(
        "ranfile.hidden_targets".into(),
        "  ไม่ใช้กับ {}: {}".into(),
    );
}
