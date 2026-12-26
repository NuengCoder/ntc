use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.count.title".into(), "COUNT 命令：".into());

    m.insert(
        "help.count.usage".into(),
        "count <needle> [text] [-l|--line] ## 统计 <needle> 出现的次数；-l|--line 统计管道输入的总行数".into(),
    );

    m.insert(
        "help.count.example1".into(),
        "gs TODO | count TODO ## 统计管道文本中的匹配数".into(),
    );

    m.insert(
        "help.count.example2".into(),
        "gs TODO | count -l ## 统计管道输出的总行数".into(),
    );
    m.insert("help.count.note".into(), "-l需要管道或重定向；第二个参数是文字文本，而不是文件名。".into());
    m.insert("help.count.example3".into(), "count target \"the target is nice and the target is good\" ## 打印2".into());
    m.insert("help.count.example4".into(), "count -l < app.log ## 计算重定向输入的行数".into());
}
