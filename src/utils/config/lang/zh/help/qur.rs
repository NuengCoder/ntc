use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qur.title".into(), "QUR 命令：".into());

    m.insert(
        "help.qur.usage".into(),
        "qur [glob] [-s \"pat\"] [-rp \"new\"] [-dp] [-d <n>] [-x] [-z] [-h|-g|-w] ## 查询文件（glob 默认 *.*）、选择内容、替换".into(),
    );

    m.insert(
        "help.qur.example1".into(),
        "qur *.rs -sxzg \"TODO|FIXME\" -dp ## 字面量、区分大小写、结尾匹配（组合标志）".into(),
    );

    m.insert(
        "help.context.qur.ignore_value".into(),
        "-if/-ie/-id/-i 需要一个名称或通配符列表（例如 \"*.log,Makefile\"、\"node_modules/\"）。".into(),
    );

    m.insert("help.qur.usage_list".into(), "qur <glob> ## 列出匹配的文件（一个文件打印其内容）".into());
    m.insert("help.qur.usage_summary".into(), "qur <glob> -s \"<pat>\" ## 每个文件的匹配摘要".into());
    m.insert("help.qur.usage_detail".into(), "qur <glob> -s \"<pat>\" -dp ## 详细的匹配线".into());
    m.insert("help.qur.usage_replace".into(), "qur <glob> -s \"<old>\" -rp \"<new>\" ## 预览、确认、就地替换".into());
    m.insert("help.qur.note".into(), "-s a|b 匹配任一关键词；-x 按字面匹配；-z 区分大小写；-h/-g/-w 匹配开头/结尾/全字；可组合使用标志（-sxzg）。-s 也支持管道输入。".into());
    m.insert("help.qur.example2".into(), "qur *.rs ## 列出匹配的文件".into());
    m.insert("help.qur.example3".into(), "qur *.rs -s \"TODO|FIXME\" ## 每个文件的匹配摘要".into());
    m.insert("help.qur.example4".into(), "qur *.rs -s \"TODO|FIXME\" -dp ## 详细的匹配线".into());
    m.insert("help.qur.example5".into(), "qur *.md -s \"old\" -rp \"new\" ## 预览、确认、就地替换".into());
    m.insert("help.qur.example6".into(), "qur *.rs -s \"TODO\" -d 2 -l 20 ## 限制深度和结果数量".into());
    m.insert("help.qur.example7".into(), "qur *.rs -s \"TODO\" -if \"*.min.js\" -ie \"log\" -id \"build/\" ## 跳过条目".into());
    m.insert("help.qur.example8".into(), "gs error | qur -s \"timeout\" ## 搜索管道文本".into());
}
