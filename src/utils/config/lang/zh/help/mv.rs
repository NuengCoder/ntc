use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mv.title".into(), "MV 命令：".into());

    m.insert(
        "help.mv.usage".into(),
        "mv <源|@tp|通配符> <目标|@tp> [-f] ## 移动/重命名文件或目录（通配符源需目录目标）".into(),
    );

    m.insert(
        "help.mv.example1".into(),
        "mv old.txt new.txt ## 重命名文件".into(),
    );
    m.insert("help.mv.usage_dir".into(), "mv <src> <existing_dir>/ [-f] ## 移入文件夹并保留源名称".into());
    m.insert("help.mv.usage_pattern".into(), "mv <pattern> <dir> [-f] ## 移动匹配的文件（仅限文件；如果丢失则创建文件夹）".into());
    m.insert("help.mv.note".into(), "两个操作数都接受 @tp 路径。 -f 覆盖现有目标。跨设备移动复制然后删除。".into());
    m.insert("help.mv.example2".into(), "mv report.pdf docs/ ## 将文件移动到文件夹中".into());
    m.insert("help.mv.example3".into(), "mv src/ archive/ ## 移动文件夹".into());
    m.insert("help.mv.example4".into(), "mv *.log logs/ ## 将每个 .log 文件移至 logs/".into());
    m.insert("help.mv.example5".into(), "mv @web/index.html @docs -f ## 从保存点移动并覆盖".into());
}
