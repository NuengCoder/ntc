use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.mode.admin_relaunch".into(),
        "正在以管理员身份重新启动 ntc...".into(),
    );

    m.insert(
        "cmd.mode.elevate_fail".into(),
        "启动提权进程失败：{}".into(),
    );

    m.insert(
        "cmd.mode.exe_fail".into(),
        "获取可执行文件路径失败：{}".into(),
    );

    m.insert("cmd.mode.launch_fail".into(), "启动进程失败：{}".into());

    m.insert(
        "cmd.mode.normal_relaunch".into(),
        "正在以普通模式重新启动 ntc...".into(),
    );

    m.insert(
        "cmd.mode.hp_enabled".into(),
        "高性能模式已启用。已关闭启动欢迎和空闲提示。".into(),
    );

    m.insert("cmd.mode.hp_already".into(), "高性能模式已启用。".into());

    m.insert("cmd.mode.hp_disabled".into(), "高性能模式已关闭。".into());

    m.insert(
        "cmd.mode.hp_already_disabled".into(),
        "高性能模式已经关闭。".into(),
    );

    m.insert(
        "cmd.mode.windows_only".into(),
        "mode 是仅限 Windows 的功能。".into(),
    );
    m.insert("cmd.mode.hp_enabled".into(), "已启用高性能模式（运行时隐藏 git 集成与提示符日期时间，不修改 config.toml）。".into());
}
