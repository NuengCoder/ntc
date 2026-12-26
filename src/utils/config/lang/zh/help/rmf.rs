use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rmf.title".into(), "RMF 命令：".into());

    m.insert(
        "help.rmf.usage".into(),
        "rmf <文件|通配符>[, ...] ## 删除文件（'*' 需两次确认）".into(),
    );

    m.insert("help.rmf.example1".into(), "rmf old.log ## 删除文件".into());
    m.insert("help.rmf.note".into(), "仅匹配文件；目录请使用 rmd。通配符删除前会确认两次。".into());
    m.insert("help.rmf.example2".into(), "rmf temp.csv notes.md ## 删除多个文件".into());
    m.insert("help.rmf.example3".into(), "rmf *.log ## 列出匹配项，然后在删除前询问两次".into());
    m.insert("help.rmf.example4".into(), "rmf \"my notes.txt\" ## 删除名称中有空格的文件".into());
    m.insert("help.rmf.example5".into(), "rmf @web/tmp.txt ## 删除保存点内的文件".into());
}
