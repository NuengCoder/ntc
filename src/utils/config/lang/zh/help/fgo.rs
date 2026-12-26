use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fgo.title".into(), "FGO 命令：".into());

    m.insert(
        "help.fgo.usage".into(),
        "fgo <模式> [-d <n>] [-c|--care] [--no-fuzzy] ## 查找文件，导航到所选文件的父目录".into(),
    );

    m.insert(
        "help.fgo.example1".into(),
        "fgo *.rs ## 查找 Rust 文件并跳转".into(),
    );
    m.insert("help.fgo.example2".into(), "fgo notes.md -c ## 包括忽略的条目".into());
    m.insert("help.fgo.example3".into(), "fgo notes --no-fuzzy ## 仅精确/部分".into());
}
