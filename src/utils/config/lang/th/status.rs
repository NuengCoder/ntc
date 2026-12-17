use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("status.none".into(), "none".into());

    m.insert("status.none".into(), "ไม่มี".into());

    m.insert("status.off".into(), "ปิด".into());

    m.insert("status.on".into(), "เปิด".into());
}
