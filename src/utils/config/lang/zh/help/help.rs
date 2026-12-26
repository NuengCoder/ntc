use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.help.title".into(), "HELP 命令：".into());

    m.insert("help.help.usage".into(), "help ## 显示此帮助".into());

    m.insert(
        "help.help.example1".into(),
        "help cd ## 显示单个命令的帮助".into(),
    );
    m.insert(
        "help.help.command".into(),
        "help <命令> ## 显示单个命令的说明".into(),
    );
    m.insert(
        "help.help.category".into(),
        "help --category ## 按分类显示命令".into(),
    );
    m.insert(
        "help.help.all".into(),
        "help --all ## 打印所有命令的说明".into(),
    );
    m.insert("help.help.example2".into(), "help --category ## 显示按类别分组的命令".into());
    m.insert("help.help.example3".into(), "help --all ## 打印每个命令部分".into());
    m.insert("help.help.example4".into(), "help --all > help.txt ## 保存对文件的完整引用".into());
}
