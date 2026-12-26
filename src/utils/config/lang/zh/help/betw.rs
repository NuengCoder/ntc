use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.betw.title".into(), "BETW 命令：".into());

    m.insert(
        "help.betw.usage".into(),
        "betw A[:B] [file] ## 打印第 A 行或第 A 到 B 行（从 1 开始，含两端）。端点：f|s|h 首行，l|g|e 末行，m 中间，fm|mf 25%，ml|lm 75%，ffm/llm/fml/lmf 八分位，Np 百分比".into(),
    );

    m.insert(
        "help.betw.example1".into(),
        "betw 10:20 app.log ## 显示 app.log 第 10-20 行".into(),
    );

    m.insert(
        "help.betw.example2".into(),
        "betw f:10p app.log ## 从首行到文件 10% 处".into(),
    );
    m.insert("help.betw.example3".into(), "betw 10 app.log ## 仅打印第 10 行".into());
    m.insert("help.betw.example4".into(), "betw 25p:75p app.log ## 文件的中半部分".into());
    m.insert("help.betw.example5".into(), "betw m:l app.log ## 最后一行的中点".into());
    m.insert("help.betw.example6".into(), "gs error | betw 1:5 ## 管道的前 5 行".into());
}
