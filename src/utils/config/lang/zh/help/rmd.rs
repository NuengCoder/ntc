use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rmd.title".into(), "RMD 命令：".into());

    m.insert(
        "help.rmd.usage".into(),
        "rmd <目录>[, ...] ## 删除目录；通配符确认后删除所有匹配项".into(),
    );

    m.insert(
        "help.rmd.example1".into(),
        "rmd build ## 删除 build 目录".into(),
    );
    m.insert("help.rmd.note".into(), "仅目录匹配；删除任何内容之前，通配符会询问。".into());
    m.insert("help.rmd.example2".into(), "rmd dist coverage ## 删除几个文件夹".into());
    m.insert("help.rmd.example3".into(), "rmd old_* ## 列出匹配的文件夹，然后要求确认".into());
    m.insert("help.rmd.example4".into(), "rmd @web/cache ## 删除保存点中的文件夹".into());
}
