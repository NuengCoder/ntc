use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.head.title".into(), "HEAD 命令：".into());

    m.insert(
        "help.head.usage".into(),
        "head [N] [file] ## 打印前 N 行（默认 10）".into(),
    );

    m.insert(
        "help.head.example1".into(),
        "head 20 app.log ## 文件（或管道输入）的前 20 行".into(),
    );
    m.insert("help.head.note".into(), "显式文件参数胜过管道输入；默认为 10 行。".into());
    m.insert("help.head.example2".into(), "head app.log ## 文件的前 10 行".into());
    m.insert("help.head.example3".into(), "gs TODO | head 5 ## 管道中的前 5 个匹配项".into());
    m.insert("help.head.example4".into(), "head 3 < app.log ## 重定向输入的前 3 行".into());
}
