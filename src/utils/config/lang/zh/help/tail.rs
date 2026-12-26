use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.tail.title".into(), "TAIL 命令：".into());

    m.insert(
        "help.tail.usage".into(),
        "tail [N] [file] ## 打印后 N 行（默认 10）".into(),
    );

    m.insert(
        "help.tail.example1".into(),
        "tail 20 app.log ## app.log 最后 20 行".into(),
    );
    m.insert("help.tail.note".into(), "显式文件参数胜过管道输入；默认为 10 行。".into());
    m.insert("help.tail.example2".into(), "tail app.log ## 文件的最后 10 行".into());
    m.insert("help.tail.example3".into(), "gs error | tail 10 ## 管道的最后 10 场比赛".into());
    m.insert("help.tail.example4".into(), "tail 5 < app.log ## 重定向输入的最后 5 行".into());
}
