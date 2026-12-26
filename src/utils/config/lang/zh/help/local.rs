use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.local.title".into(), "LOCAL 命令：".into());

    m.insert(
        "help.local.init".into(),
        "local init ## 创建 ntconfig.toml 模板（已注释）".into(),
    );

    m.insert(
        "help.local.help".into(),
        "local help ## 显示本地命令用法".into(),
    );

    m.insert(
        "help.local.deinit".into(),
        "local deinit ## 从当前目录删除 ntconfig.toml".into(),
    );

    m.insert(
        "help.local.example1".into(),
        "local init ## 在当前目录创建 ntconfig.toml 模板".into(),
    );
    m.insert("help.local.note".into(), "本地 ntconfig.toml 会覆盖当前文件夹的全局设置。".into());
    m.insert("help.local.example2".into(), "local help ## 显示本地命令用法".into());
    m.insert("help.local.example3".into(), "local deinit ## 删除ntconfig.toml".into());
}
