use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.open.usage".into(),
        "用法：open [-e|--edit] <path>".into(),
    );

    m.insert("cmd.open.not_found".into(), "没有此文件或目录：{}".into());

    m.insert(
        "cmd.open.opened_folder".into(),
        "已在文件管理器中打开 {}".into(),
    );

    m.insert(
        "cmd.open.opened_external".into(),
        "已用默认程序打开 {}".into(),
    );

    m.insert(
        "cmd.open.launch_failed".into(),
        "无法为此文件启动 {}：{}".into(),
    );
}
