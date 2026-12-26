use std::collections::HashMap;

pub(crate) fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.user.create".into(),
        "user create <username> [password] ## 创建操作系统账户；未提供密码时会提示输入，创建无密码账户前会先确认（已存在则失败）".into(),
    );
    m.insert(
        "help.user.delete".into(),
        "user delete|rm|remove <username> [--purge] ## 确认 [y/N] 后删除操作系统账户；--purge 同时删除主目录".into(),
    );
    m.insert(
        "help.user.example1".into(),
        "user create alice ## 创建 alice 并按提示输入密码".into(),
    );
    m.insert(
        "help.user.example2".into(),
        "user ls ## 显示所有账户的 UID、上次登录、管理员权限和锁定状态".into(),
    );
    m.insert("help.user.help".into(), "user help ## 显示此帮助".into());
    m.insert(
        "help.user.list".into(),
        "user ls | list [--all] ## 显示用户名、UID、上次登录、sudo、锁定和主目录（--all 包含系统账户）".into(),
    );
    m.insert(
        "help.user.lock".into(),
        "user lock <username> on|off ## 禁用或启用账户的操作系统登录".into(),
    );
    m.insert(
        "help.user.login".into(),
        "user login <username> ## 通过操作系统校验密码（校验其他账户的密码需要 root）".into(),
    );
    m.insert(
        "help.user.migrate".into(),
        "user migrate [--dry-run] ## 从旧版 users.toml 创建操作系统账户，然后归档该文件".into(),
    );
    m.insert(
        "help.user.note".into(),
        "真实的操作系统账户 - 管理需要 root/管理员权限；login 无需提权。".into(),
    );
    m.insert(
        "help.user.supow".into(),
        "user supow <username> on|off ## 添加或移除管理员组成员身份".into(),
    );
    m.insert("help.user.title".into(), "USER:".into());
    m.insert("help.user.example3".into(), "user login alice ## 使用 OS 验证密码".into());
    m.insert("help.user.example4".into(), "user delete alice --purge ## 删除帐户和主文件夹".into());
    m.insert("help.user.example5".into(), "user supow alice on ## 添加 Alice 为管理员".into());
    m.insert("help.user.example6".into(), "user lock alice on ## 禁用 Alice 的登录".into());
    m.insert("help.user.example7".into(), "user migrate --dry-run ## 预览从 users.toml 的迁移".into());
}
