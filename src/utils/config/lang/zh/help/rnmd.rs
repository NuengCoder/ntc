use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmd.title".into(), "RNMD 命令：".into());

    m.insert(
        "help.rnmd.usage".into(),
        "rnmd <旧名称|模式> <新名称|模式> [-f] | rnmd -s \" \" -rp \"_\" [-e|--ext mp3,mp4] ## 重命名一个或多个目录（'*' 保留捕获的文本；这些标志替换名称中的文本）".into(),
    );

    m.insert(
        "help.rnmd.example1".into(),
        "rnmd src lib ## 重命名目录".into(),
    );

    m.insert(
        "help.rnmd.example2".into(),
        "rnmd *.old *.new ## 用模式批量重命名目录".into(),
    );
    m.insert("help.rnmd.usage_flags".into(), "rnmd -s <text> -rp <text> [-f] ## 替换匹配的文件夹名称中的文本".into());
    m.insert("help.rnmd.note".into(), "-s 是搜索文本，-rp 是替换文本，-f 是覆盖文本。模式重命名需要在新名称中包含“*”。".into());
    m.insert("help.rnmd.example3".into(), "rnmd *.old *.new -f ## 批量重命名和覆盖目标".into());
    m.insert("help.rnmd.example4".into(), "rnmd -s \" \" -rp \"_\" ## 替换文件夹名称中的空格".into());
    m.insert("help.rnmd.example5".into(), "rnmd @web/build @web/dist ## 重命名保存点中的文件夹".into());
}
