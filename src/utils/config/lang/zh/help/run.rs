use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.run.title".into(), "RUN 命令：".into());

    m.insert(
        "help.run.usage".into(),
        "run <别名> ## 使用 'run' 执行别名".into(),
    );

    m.insert("help.run.direct".into(), "<别名> ## 直接执行别名".into());

    m.insert(
        "help.run.param".into(),
        "<别名>(<参数>) ## 执行带参数的别名".into(),
    );

    m.insert("help.run.example1".into(), "build ## 直接运行别名".into());

    m.insert(
        "help.run.note1".into(),
        "程序在 PATH 中的单条命令会按原样交给系统 shell（cmd/sh），因此使用它的引号和参数规则。其他内容通过 `ntc -c` 的引擎运行：ral 别名、`.ntc` 脚本、内置命令、`|`、`&&`、`||`、`;`、重定向和传送点。两边都不认识的名称交给系统 shell，由它打印自己的未找到命令。".into(),
    );

    m.insert(
        "help.run.note2".into(),
        "参数是一条命令行。当其中含 shell 运算符时，请给整行加引号，例如 run 'gs TODO | count'；成对的外层引号会被去掉。".into(),
    );

    m.insert(
        "help.run.example2".into(),
        "run \"gs TODO | qel '/urgent/ { n++ } END { print n + 0 }'\" ## 把内置命令接入 qel".into(),
    );

    m.insert(
        "help.run.example3".into(),
        "run 'cd src && git status' ## 内置命令和系统命令写在一行".into(),
    );

    m.insert(
        "help.run.example4".into(),
        "run deploy.ntc prod ## 直接运行 ntc 脚本".into(),
    );
}
