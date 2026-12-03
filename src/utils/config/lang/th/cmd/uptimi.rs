use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.uptimi.line".into(),
        " {} ทำงานมา {} แล้ว, ค่าโหลดเฉลี่ย: {}, {}, {}".into(),
    );

    m.insert("cmd.uptimi.line_no_load".into(), " {} ทำงานมา {}".into());
}
