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

}
