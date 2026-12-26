use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cd.title".into(), "CD 命令：".into());

    m.insert(
        "help.cd.usage".into(),
        "cd <路径|文件> ## 导航到目录（文件会打开其父目录）".into(),
    );

    m.insert(
        "help.cd.cd_tp".into(),
        "cd to <tp名称> ## 传送到已保存的传送点".into(),
    );

    m.insert(
        "help.cd.example1".into(),
        "cd src ## 导航到 src 目录".into(),
    );

    m.insert(
        "help.cd.example2".into(),
        "cd to web ## 传送到 'web' 保存点".into(),
    );
    m.insert("help.cd.usage_home".into(), "cd ## 进入主目录".into());
    m.insert("help.cd.usage_prev".into(), "cd - ## 切换回上一个目录".into());
    m.insert("help.cd.note".into(), "cd 会为 cd - 记住上一个目录，并将旧目录添加到 teleport 历史记录中。".into());
    m.insert("help.cd.example3".into(), "cd ## 进入主目录".into());
    m.insert("help.cd.example4".into(), "cd src/main.rs ## 转到 src，文件的父级".into());
    m.insert("help.cd.example5".into(), "cd - ## 返回上一级目录".into());
    m.insert("help.cd.example6".into(), "cd src ; cd - ## 转到src，然后返回".into());
}
