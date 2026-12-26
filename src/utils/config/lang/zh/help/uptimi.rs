use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.uptimi.title".into(), "UPTIMI 命令:".into());

    m.insert(
        "help.uptimi.usage".into(),
        "uptimi ## 显示当前时间、系统运行时间和平均负载".into(),
    );

    m.insert(
        "help.uptimi.example1".into(),
        "uptimi ## 显示系统已运行多长时间".into(),
    );
    m.insert("help.uptimi.note".into(), "命名为 uptimi，以免与系统的 uptime 命令冲突。".into());
}
