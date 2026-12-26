use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fs.title".into(), "FS 命令：".into());

    m.insert(
        "help.fs.usage".into(),
        "fs <模式> [-d <n>] [--no-fuzzy] ## 按名称搜索文件（默认模糊匹配，--no-fuzzy 关闭）".into(),
    );

    m.insert("help.fs.example1".into(), "fs *.rs ## 查找 .rs 文件".into());
    m.insert("help.fs.example2".into(), "fs main.c -d 5 ## 搜索深度可达 5 级".into());
    m.insert("help.fs.example3".into(), "fs main ## 部分匹配：main_helper.c等".into());
    m.insert("help.fs.example4".into(), "fs main --no-fuzzy ## 仅精确/部分".into());
}
