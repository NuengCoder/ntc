use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.trim.title".into(), "TRIM 命令：".into());

    m.insert(
        "help.trim.usage".into(),
        "trim <pattern> [文本] ## 删除 <pattern> 的每一次出现（文本或管道输入）".into(),
    );

    m.insert(
        "help.trim.example1".into(),
        "echo nice ... bro ... | trim \" ...\" ## 从管道文本中删除模式（内联写法：trim \" ...\" \"nice ... bro ...\"）".into(),
    );
    m.insert("help.trim.note".into(), "直插形式：修剪<pattern> <text>。管道形式：每个参数都是一个模式。匹配是纯子字符串并且区分大小写； ANSI 转义符首先被剥离。".into());
    m.insert("help.trim.example2".into(), "trim \" (copy)\" \"report (copy).pdf\" ## 删除内嵌文本".into());
    m.insert("help.trim.example3".into(), "gs TODO | trim \"- \" \"[ ]\" ## 管道模式：所有参数都是模式".into());
    m.insert("help.trim.example4".into(), "echo \"[info] ready\" | trim \"[info] \" ## 从管道文本中去除前缀".into());
}
