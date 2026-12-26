use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.care.title".into(), "CARE 命令：".into());

    m.insert(
        "help.care.care_dir".into(),
        "care dir <名称>[, ...] ## 停止忽略目录".into(),
    );

    m.insert(
        "help.care.care_ext".into(),
        "care ext <扩展名>[, ...] ## 添加额外支持的扩展名".into(),
    );

    m.insert(
        "help.care.care_file".into(),
        "care file <名称>[, ...] ## 添加额外支持的文件".into(),
    );

    m.insert(
        "help.care.example1".into(),
        "care dir src ## 取消忽略 src 目录".into(),
    );

    m.insert(
        "help.care.example2".into(),
        "care dir .release4 ## 为单个名称覆盖忽略规则".into(),
    );

    m.insert("help.care.show".into(), "care show [dir|ext|file] ## 仅显示关照列表（全局与本地）".into());
    m.insert("help.care.example3".into(), "care show ## 显示两个护理列表".into());
    m.insert("help.care.example4".into(), "care ext log,tmp ## 将 .log 和 .tmp 视为受支持".into());
    m.insert("help.care.example5".into(), "care file Makefile ## 始终包含 Makefile".into());
}
