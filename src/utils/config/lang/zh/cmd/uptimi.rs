use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.uptimi.line".into(),
        " {} 已运行 {}，平均负载：{}, {}, {}".into(),
    );

    m.insert("cmd.uptimi.line_no_load".into(), " {} 已运行 {}".into());
}
