use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mkd.title".into(), "MKD 命令：".into());

    m.insert(
        "help.mkd.usage".into(),
        "mkd <目录>[, ...] ## 创建新目录".into(),
    );

    m.insert(
        "help.mkd.example1".into(),
        "mkd src/components ## 创建目录".into(),
    );
    m.insert("help.mkd.note".into(), "自动创建嵌套父文件夹；接受现有目录。".into());
    m.insert("help.mkd.example2".into(), "mkd assets/images assets/icons ## 创建多个文件夹".into());
    m.insert("help.mkd.example3".into(), "mkd @web/build ## 在保存点中创建文件夹".into());
    m.insert("help.mkd.example4".into(), "mkd \"my project\" ## 创建一个名称中包含空格的文件夹".into());
}
