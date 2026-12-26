use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.igcared.title".into(), "IGCARED 命令：".into());

    m.insert(
        "help.igcared.usage".into(),
        "igcared ## 显示所有忽略/关注设置".into(),
    );

    m.insert(
        "help.igcared.example1".into(),
        "igcared ## 显示所有忽略/关注设置".into(),
    );
    m.insert("help.igcared.note".into(), "同时显示 ignore 和 care 列表；只查看一个列表时使用 ignore show 或 care show。".into());
}
