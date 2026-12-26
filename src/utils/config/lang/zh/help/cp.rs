use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cp.title".into(), "CP 命令：".into());

    m.insert(
        "help.cp.usage".into(),
        "cp <源|@tp|通配符> <目标|@tp> [-f] ## 复制文件或目录（通配符源需目录目标）".into(),
    );

    m.insert(
        "help.cp.example1".into(),
        "cp file.txt backup.txt ## 复制文件".into(),
    );
    m.insert("help.cp.usage_dir".into(), "cp <src> <existing_dir>/ [-f] ## 复制到文件夹并保留源名称".into());
    m.insert("help.cp.usage_pattern".into(), "cp <pattern> <dir> [-f] ## 复制匹配的文件（仅限文件；如果丢失则创建文件夹）".into());
    m.insert("help.cp.note".into(), "两个操作数都接受 @tp 路径。 -f 覆盖现有目标。通配符源仅匹配文件并且需要目录目标。".into());
    m.insert("help.cp.example2".into(), "cp report.pdf docs/ ## 将一个文件复制到现有文件夹中".into());
    m.insert("help.cp.example3".into(), "cp src/ src-backup ## 复制文件夹及其内容".into());
    m.insert("help.cp.example4".into(), "cp *.py out/ ## 将每个 .py 文件复制到 out/".into());
    m.insert("help.cp.example5".into(), "cp @web/index.html @docs -f ## 从保存点复制并覆盖".into());
}
