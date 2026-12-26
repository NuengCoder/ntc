use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.txtc.title".into(), "TXTC 命令：".into());

    m.insert(
        "help.txtc.usage".into(),
        "txtc [--head N|--tail N|--betw A[:B]] [--line|--no-line] <文件> ## 将文件内容复制到剪贴板（--betw 与 betw 使用相同格式；行号开关）".into(),
    );

    m.insert(
        "help.txtc.example1".into(),
        "txtc main.rs ## 将 main.rs 复制到剪贴板".into(),
    );
    m.insert("help.txtc.example2".into(), "txtc main.rs --head 30 ## 复制前 30 行".into());
    m.insert("help.txtc.example3".into(), "txtc --betw 10:20 main.rs ## 复制第 10-20 行".into());
    m.insert("help.txtc.example4".into(), "txtc main.rs --no-line ## 复制不带行号".into());
}
