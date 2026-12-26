use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    

    m.insert(
        "help.arc.example1".into(),
        "arc create backup.zip src Cargo.toml ## 创建 zip".into(),
    );

    m.insert(
        "help.arc.example2".into(),
        "arc list backup.zip ## 列出内容".into(),
    );

    m.insert(
        "help.arc.example3".into(),
        "arc extract backup.zip restored ## 解压".into(),
    );

    

    m.insert(
        "help.arc.list".into(),
        "arc list <文件> ## 列出压缩包内容".into(),
    );

    m.insert("help.arc.title".into(), "压缩包命令：".into());
    m.insert("help.arc.create".into(), "arc create|zip <out.zip|tar.gz|tgz|tar> <files...> ## 创建存档（别名：zip）".into());
    m.insert("help.arc.extract".into(), "arc extract|unzip <archive> [dest] ## 提取存档（别名：unzip）".into());
    m.insert("help.arc.note".into(), "格式来自输出扩展名（.zip、.tar.gz/.tgz、.tar）。".into());
    m.insert("help.arc.example4".into(), "arc create release.tar.gz dist/ README.md ## 创建tar.gz".into());
    m.insert("help.arc.example5".into(), "arc list release.tar.gz ## 列表内容".into());
    m.insert("help.arc.example6".into(), "arc extract release.tar.gz out/ ## 提取到out/".into());
    m.insert("help.arc.example7".into(), "arc zip backup.zip src ## create 的别名".into());
    m.insert("help.arc.example8".into(), "arc unzip backup.zip ## extract 的别名".into());
}
