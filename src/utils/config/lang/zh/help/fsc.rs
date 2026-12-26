use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fsc.title".into(), "FSC 命令：".into());

    m.insert(
        "help.fsc.usage".into(),
        "fsc <模式> [-d <n>] [-c|--care] [--no-fuzzy] ## 搜索文件，选择后显示并可选择复制".into(),
    );

    m.insert(
        "help.fsc.example1".into(),
        "fsc config ## 查找匹配的文件并显示".into(),
    );
    m.insert("help.fsc.example2".into(), "fsc main.rs -d 3 ## 搜索并显示匹配项".into());
    m.insert("help.fsc.example3".into(), "fsc main --no-fuzzy ## 仅精确/部分".into());
}
