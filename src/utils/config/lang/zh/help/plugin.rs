use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.plugin.title".into(), "PLUGIN 命令：".into());

    m.insert(
        "help.plugin.usage1".into(),
        "plugin list ## 列出已安装的插件、版本和状态".into(),
    );
    m.insert(
        "help.plugin.usage2".into(),
        "plugin info <id> ## 显示插件清单、路径和信任状态".into(),
    );
    m.insert(
        "help.plugin.usage3".into(),
        "plugin install <dir|git-url> [--sha256 <hash>] ## 安装并可校验清单哈希".into(),
    );
    m.insert(
        "help.plugin.usage4".into(),
        "plugin trust <id> ## 记录清单哈希并启用插件".into(),
    );
    m.insert(
        "help.plugin.usage5".into(),
        "plugin untrust <id> ## 删除信任记录并停用插件".into(),
    );
    m.insert(
        "help.plugin.usage6".into(),
        "plugin enable|disable <id> ## 在不删除记录的情况下开关已信任插件".into(),
    );
    m.insert(
        "help.plugin.usage7".into(),
        "plugin remove <id> ## 删除插件目录及其信任记录".into(),
    );
    m.insert(
        "help.plugin.usage8".into(),
        "plugin run <id> <command> [args...] ## 运行插件命令".into(),
    );
    m.insert(
        "help.plugin.usage9".into(),
        "plugin <id> <command> [args...] ## plugin run 的简写".into(),
    );

    m.insert(
        "help.plugin.note1".into(),
        "插件是独立进程，用 stdio 传输 JSON-RPC 2.0，并以你的系统权限运行；项目的 .ntc/plugins 只有在明确信任后才会加载".into(),
    );
    m.insert(
        "help.plugin.note2".into(),
        "只有清单哈希与已信任哈希一致时插件才会加载；修改后会被标记为已修改".into(),
    );

    m.insert(
        "help.plugin.example1".into(),
        "plugin install ./hello-plugin ## 复制到插件库".into(),
    );
    m.insert(
        "help.plugin.example2".into(),
        "plugin trust com.example.hello ## 检查后信任并启用".into(),
    );
    m.insert(
        "help.plugin.example3".into(),
        "plugin com.example.hello greet World ## 运行一个命令".into(),
    );
    m.insert(
        "help.plugin.example4".into(),
        "gs TODO | plugin com.example.hello filter ## 插件命令可读取管道文本".into(),
    );
}
