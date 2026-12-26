use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qel.title".into(), "QEL 命令：".into());

    m.insert(
        "help.qel.usage".into(),
        "qel 'PATTERN { ACTION }' [文件...] ## Query Eco Line：类似 awk 的记录与字段处理器".into(),
    );

    m.insert(
        "help.qel.section.syntax".into(),
        "语法\nqel [选项] '程序' [文件...]\n规则 = 模式、动作，或 模式 { 动作 }\nBEGIN 和 END 块各运行一次".into(),
    );
    m.insert(
        "help.qel.section.fields".into(),
        "字段\n$0 是整条记录；$1..$NF 是它的字段\nFS 拆分字段（CSV 用 -F ,）；设置 $n 或 NF 会用 OFS 重建 $0\n用 .. 连接字符串，数组默认按插入顺序".into(),
    );
    m.insert(
        "help.qel.section.flags".into(),
        "输入与模式\n--csv --tsv --json --json-lines：读取结构化记录\n--header：首行提供列名，用 $name 或 col(\"name\") 读取\n--awk --hash-order --allow-system：类型转换、顺序和 system()".into(),
    );
    m.insert(
        "help.qel.section.functions".into(),
        "内置函数\n字符串：length substr index split match sub gsub sprintf\n大小写与裁剪：tolower toupper trim ltrim rtrim\n数字：int sqrt exp log sin cos tan atan2 rand srand\n集合：keys values join sum min max".into(),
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

    m.insert(
        "help.qel.section.control".into(),
        "控制与输出\nif/else、while、do/while、for (init; test; step)、break、continue\nfunction name(args) { return value }\nprint、printf、print > file、print >> file".into(),
    );

    m.insert(
        "help.qel.section.model".into(),
        "执行顺序\nBEGIN 在输入之前运行\n每条规则按键序对每条记录测试其模式\nEND 在所有文件之后运行一次\n没有动作打印 $0；没有模式对每条记录运行".into(),
    );

    m.insert(
        "help.qel.section.rules".into(),
        "模式\n/regex/ 匹配一条记录；/start/, /end/ 匹配一个范围\n$1 == \"x\" 和 NR > 1 是表达式\nnext 跳过一条记录，nextfile 跳过一个文件，exit N 停止".into(),
    );

    m.insert(
        "help.qel.section.vars".into(),
        "变量\nNR FNR NF FILENAME：记录号、文件内记录号、字段数、文件名\nFS OFS ORS：拆分和输出分隔符\na[key] = v：有序映射，key in a，for (k in a)，delete a[key]".into(),
    );

    m.insert(
        "help.qel.section.walkthrough".into(),
        "完整示例\n运行例 3 按状态统计行数并累加字节\n--header 把 $price 变成命名列\n主规则每行运行一次；END 在文件之后运行一次\nn 和 total 在记录之间保留值".into(),
    );

    m.insert(
        "help.qel.example5".into(),
        "gs TODO | qel '/urgent/ { count++ } END { print count + 0 }' ## 统计管道输入；+ 0 让空值输出 0 而不是空行".into(),
    );

    m.insert(
        "help.qel.example6".into(),
        "qel '/BEGIN SERVICE/, /END SERVICE/ { print }' app.log ## 输出两个标记之间的闭区间".into(),
    );

    m.insert(
        "help.qel.example7".into(),
        "qel -v limit=500 '$2 > limit { slow++ } END { print slow, \"requests over\", limit, \"ms\" }' metrics.log ## 用 -v 传入阈值".into(),
    );

    m.insert(
        "help.qel.example8".into(),
        "qel -f report.qel sales.csv ## 把较长的程序放进可复用的文件（BEGIN、规则、函数和 END）".into(),
    );
    m.insert("help.qel.example9".into(), "qel -F , '{ print $2 }' data.csv ## 自定义字段分隔符".into());
}
