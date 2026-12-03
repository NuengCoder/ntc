use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qel.title".into(), "QEL 命令：".into());

    m.insert(
        "help.qel.usage".into(),
        "qel 'PATTERN { ACTION }' [文件...] ## Query Eco Line：类似 awk 的记录与字段处理器".into(),
    );

    m.insert(
        "help.qel.section.syntax".into(),
        "语法：pattern { action }；BEGIN/END；$0、$1..$NF；FS、OFS、ORS、RS；next、nextfile、exit"
            .into(),
    );
    m.insert(
        "help.qel.section.fields".into(),
        "字符串用 .. 连接。数组默认按插入顺序，--hash-order 改用哈希顺序。".into(),
    );
    m.insert(
        "help.qel.section.flags".into(),
        "输入：--csv、--tsv、--json、--json-lines、--header。模式：--awk、--allow-system、--hash-order。".into(),
    );
    m.insert(
        "help.qel.section.functions".into(),
        "函数：length substr index split match sub gsub sprintf int sqrt exp log sin cos atan2"
            .into(),
    );

    m.insert(
        "help.qel.example1".into(),
        "qel '{ print $1, $3 }' data.txt ## 输出指定字段".into(),
    );
    m.insert(
        "help.qel.example2".into(),
        "gs TODO | qel '/urgent/ { count++ } END { print count }' ## 在管道中计数".into(),
    );
    m.insert(
        "help.qel.example3".into(),
        "qel --csv --header '{ total += $price } END { print total }' sales.csv ## 按列名求和"
            .into(),
    );
    m.insert(
        "help.qel.example4".into(),
        "qel --json-lines '{ print $name }' events.jsonl ## 每行一个 JSON 对象".into(),
    );

    m.insert(
        "help.context.qel.program".into(),
        "qel：请传入程序，例如 '{ print $1 }'，或使用 -f <文件>。".into(),
    );
    m.insert(
        "help.context.qel.separator".into(),
        "qel：接下来是字段分隔符，例如 -F ,。".into(),
    );
    m.insert(
        "help.context.qel.variable".into(),
        "qel：接下来是 name=value 赋值，例如 -v limit=10。".into(),
    );
    m.insert(
        "help.context.qel.program_file".into(),
        "qel：接下来是程序文件路径。".into(),
    );
    m.insert(
        "help.context.qel.program_value".into(),
        "qel：接下来是程序文本。".into(),
    );
    m.insert(
        "help.context.qel.run".into(),
        "qel：添加输入文件或通过管道输入；使用 --help 查看完整参考。".into(),
    );
}
