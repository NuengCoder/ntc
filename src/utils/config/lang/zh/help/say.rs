use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.say.title".into(), "SAY 命令：".into());

    m.insert(
        "help.say.usage".into(),
        "say <文本> [--loop N] [-n|-t] ## 打印文本（无需文件重定向）".into(),
    );

    m.insert(
        "help.say.example1".into(),
        "say \"hello\" ## 打印文本".into(),
    );
    m.insert("help.say.note".into(), "默认重复在单独的行上； -t 将重复放在一行上； --loop 最大值为 10000。".into());
    m.insert("help.say.example2".into(), "say warning --loop 3 ## 将这一行打印三遍".into());
    m.insert("help.say.example3".into(), "say ready --loop 3 -t ## 一行重复：准备好准备好".into());
    m.insert("help.say.example4".into(), "gs TODO | say ## 回声管道输入".into());
}
