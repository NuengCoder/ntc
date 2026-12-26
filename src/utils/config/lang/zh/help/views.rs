use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.views.title".into(),
        "VIEWS 命令（简短平铺列表）：".into(),
    );

    m.insert(
        "help.views.usage".into(),
        "views [<dir|@tp|@tp/dir/>] ## 像 ls 一样平铺列出单层目录".into(),
    );

    m.insert(
        "help.views.size".into(),
        "views -s, --size [最小大小] ## 显示大小；带值时（1024、10KB、5MB）隐藏更小的项".into(),
    );

    m.insert(
        "help.views.sort".into(),
        "views --sort <name|ext|size> ## 排序条目（默认：name）".into(),
    );

    m.insert(
        "help.views.newline".into(),
        "views -n ## 每行一个条目，而不是流动分组".into(),
    );

    m.insert(
        "help.views.trim".into(),
        "views --trim <文本> ## 从名称和 ... 分组分隔符中移除文本（可重复，保留颜色）".into(),
    );

    m.insert(
        "help.views.note".into(),
        "没有 [Dir]/[i] 标签 —— 颜色表示类型。深度固定为 1，大小始终按 --care 语义计算。使用 --size 显示大小。".into(),
    );

    m.insert(
        "help.views.example1".into(),
        "views ## 平铺列出当前目录".into(),
    );

    m.insert(
        "help.views.example2".into(),
        "views src --size 1KB --sort size ## 大于等于 1KB 的条目，最大在前，显示大小".into(),
    );

    m.insert(
        "help.views.ignore".into(),
        "views -i, --ignore <file|dir/> ## 按名称/glob 隐藏文件；结尾的 / 表示目录".into(),
    );

    m.insert(
        "help.views.ignore_dir".into(),
        "views -id, --ignore-dir <name|glob,...> ## 按名称或 glob 隐藏目录（node_*、build/）".into(),
    );

    m.insert(
        "help.views.ignore_ext".into(),
        "views -ie, --ignore-ext <ext,...> ## 按扩展名隐藏文件（log、.tmp、*.bak）".into(),
    );

    m.insert(
        "help.views.ignore_file".into(),
        "views -if, --ignore-file <name|glob,...> ## 按名称或 glob 隐藏文件（*.log、Makefile）".into(),
    );
    m.insert("help.views.example3".into(), "views -n --trim src/ ## 每行一个条目，隐藏 src/ 前缀".into());
}
