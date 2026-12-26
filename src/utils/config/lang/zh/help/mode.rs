use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.mode.admin".into(),
        "mode admin ## 退出并以管理员身份重新启动ntc".into(),
    );

    m.insert(
        "help.mode.example1".into(),
        "mode hp ## 启用高性能模式".into(),
    );

    m.insert(
        "help.mode.example2".into(),
        "mode admin ## 以管理员身份重新启动".into(),
    );

    m.insert(
        "help.mode.hp".into(),
        "mode hp ## 启用高性能模式（无欢迎、紧凑标签、无空闲提示）".into(),
    );

    m.insert(
        "help.mode.normal".into(),
        "mode normal ## 关闭高性能模式（Windows 上以非提升模式重新启动）".into(),
    );

    m.insert("help.mode.title".into(), "模式：".into());
    m.insert("help.mode.note".into(), "hp 仅在运行时有效；保存的 git/datetime 设置在 normal 时恢复。admin 在 Windows 上以管理员权限重新启动 ntc。".into());
    m.insert("help.mode.example3".into(), "mode normal ## 返回正常模式".into());
}
