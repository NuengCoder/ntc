use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmf.title".into(), "RNMF 命令：".into());

    m.insert(
        "help.rnmf.usage".into(),
        "rnmf <旧名称|模式> <新名称|模式> [-f] | rnmf -s \" \" -rp \"_\" [-e|--ext mp3,mp4] ## 重命名一个或多个文件（'*' 保留捕获的文本；这些标志替换名称中的文本）".into(),
    );

    m.insert(
        "help.rnmf.example1".into(),
        "rnmf a.txt b.txt ## 重命名文件".into(),
    );

    m.insert(
        "help.rnmf.example2".into(),
        "rnmf *.ntc.ral *.ntc_ral ## 批量重命名：'*' 保留原文本".into(),
    );
    m.insert("help.rnmf.usage_flags".into(), "rnmf -s <text> -rp <text> [-e|--ext mp3,mp4] [-f] ## 替换匹配文件名中的文本".into());
    m.insert("help.rnmf.note".into(), "-s 是搜索文本，-rp 是替换，-e 限制扩展，-f 覆盖。模式重命名需要在新名称中包含“*”。".into());
    m.insert("help.rnmf.example3".into(), "rnmf a.txt b.txt -f ## 覆盖现有文件".into());
    m.insert("help.rnmf.example4".into(), "rnmf -s \" \" -rp \"_\" -e mp3,mp4 ## 替换媒体名称中的空格".into());
    m.insert("help.rnmf.example5".into(), "rnmf *.old *.new -f ## 批量重命名和覆盖目标".into());
}
