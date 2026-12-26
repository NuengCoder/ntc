use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.ran.check".into(),
        "ntc ran check ## 检查 NTCRANFILE.toml 并指出问题位置".into(),
    );

    m.insert(
        "help.ran.add".into(),
        "ntc ran add <target> -c \"…\" ## 从命令行创建或更新目标".into(),
    );

    m.insert(
        "help.ran.edit".into(),
        "ntc ran edit <target> -c \"…\" ## 修改已有目标；没有传入的字段保持不变".into(),
    );

    m.insert(
        "help.ran.deinit".into(),
        "ntc ran deinit ## 删除 NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.example1".into(),
        "ntc ran ## 运行默认独立目标".into(),
    );

    m.insert(
        "help.ran.example2".into(),
        "ntc ran build ## 运行 'build' 目标".into(),
    );

    m.insert(
        "help.ran.example3".into(),
        "ntc ran list ## 列出所有目标".into(),
    );

    m.insert(
        "help.ran.dry_run".into(),
        "ntc ran --dry-run [目标] ## 显示将运行的命令，不执行".into(),
    );

    m.insert(
        "help.ran.fmt".into(),
        "ntc ran fmt <toml|json|yaml> ## 把 ranfile 转换为其他格式（-o <文件>，-y）".into(),
    );

    m.insert(
        "help.ran.help".into(),
        "ntc ran help ## 显示 ran 用法".into(),
    );

    m.insert(
        "help.ran.init".into(),
        "ntc ran init ## 创建 NTCRANFILE.toml 模板".into(),
    );

    m.insert(
        "help.ran.info".into(),
        "ntc ran info <目标> ## 显示目标的依赖、命令和执行顺序".into(),
    );

    m.insert(
        "help.ran.list".into(),
        "ntc ran list ## 列出 NTCRANFILE.toml 中的所有目标".into(),
    );

    m.insert(
        "help.ran.run".into(),
        "ntc ran ## 运行 'standalone' 目标（默认）".into(),
    );

    m.insert(
        "help.ran.target".into(),
        "ntc ran <目标> ## 从 NTCRANFILE.toml 运行指定目标".into(),
    );

    m.insert(
        "help.ran.shell_note".into(),
        "在 ntc shell 中可以省略 `ntc`：`ran ...` 同样有效".into(),
    );

    m.insert(
        "help.ran.hooks".into(),
        "目标可以设置 good = \"…\"（成功后运行）和 bad = \"…\"（失败或中止后运行）；只有直接运行的目标会执行自己的钩子，依赖目标不会。".into(),
    );

    m.insert("help.ran.title".into(), "RAN / 任务运行器命令：".into());

    m.insert(
        "help.ran.platforms".into(),
        "目标可以设置 os = [\"windows\"]（windows、linux、mac、android、termux、wsl），或用 os = [\"linux@arch\"] 指定某个发行版；其他平台的目标或依赖会被跳过。".into(),
    );

    m.insert("help.ran.example4".into(), "ran build --dry-run ## 显示命令而不运行它们".into());
    m.insert("help.ran.example5".into(), "ran add test -c \"cargo test\" -m \"Run unit tests\" ## 添加目标".into());
    m.insert("help.ran.example6".into(), "ran edit test -c \"cargo test --all\" ## 仅更改命令".into());
    m.insert("help.ran.example7".into(), "ran init ## 创建NTCRANFILE.toml".into());
    m.insert("help.ran.example8".into(), "ran info build ## 显示依赖关系、命令和运行顺序".into());
    m.insert("help.ran.example9".into(), "ran check ## 验证NTCRANFILE.toml".into());
    m.insert("help.ran.example10".into(), "ran fmt json -o NTCRANFILE.json ## 转换为JSON".into());
}
