use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ui.title".into(), "UI 命令：".into());

    m.insert(
        "help.ui.usage".into(),
        "ui [normal|modern] ## 显示或设置 UI 模式（normal 使用简易 ASCII；modern 使用制表符字符）"
            .into(),
    );

    m.insert(
        "help.ui.example1".into(),
        "ui normal ## 切换到简易 ASCII UI".into(),
    );

    m.insert(
        "help.ui.example2".into(),
        "ui modern ## 切换到完整制表符 UI".into(),
    );
    m.insert("help.ui.example3".into(), "ui ## 显示当前UI模式".into());
}
