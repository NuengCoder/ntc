use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mkf.title".into(), "MKF 命令：".into());

    m.insert(
        "help.mkf.usage".into(),
        "mkf <文件>[, ...] ## 创建新文件".into(),
    );

    m.insert(
        "help.mkf.example1".into(),
        "mkf index.html ## 创建新文件".into(),
    );
    m.insert("help.mkf.note".into(), "项目可以用逗号或空格分隔；现有文件仅打印警告。".into());
    m.insert("help.mkf.example2".into(), "mkf src/main.rs src/lib.rs ## 创建多个文件".into());
    m.insert("help.mkf.example3".into(), "mkf docs/notes/todo.md ## 也创建缺失的父文件夹".into());
    m.insert("help.mkf.example4".into(), "mkf @web/todo.txt ## 在保存点中创建文件".into());
    m.insert("help.mkf.example5".into(), "mkf \"my notes.txt\" ## 创建一个名称中包含空格的文件".into());
}
