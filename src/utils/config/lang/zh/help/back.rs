use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.back.title".into(), "BACK 命令：".into());

    m.insert(
        "help.back.usage".into(),
        "back [n] ## 返回父目录（或n层）".into(),
    );

    m.insert("help.back.example1".into(), "back ## 返回父目录".into());
    m.insert("help.back.usage_n".into(), "back <n> ## 向上n层目录".into());
    m.insert("help.back.note".into(), "back 移到文件系统的父目录；tpb 返回之前的 teleport 位置。".into());
    m.insert("help.back.example2".into(), "back 2 ## 上两层目录".into());
}
