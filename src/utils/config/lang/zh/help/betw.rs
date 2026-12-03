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
}
