use std::collections::HashMap;

pub(crate) fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.user.admin_only".into(),
        "user 命令用于管理操作系统的本地账户，必须以 root 或管理员身份运行。".into(),
    );
    m.insert(
        "cmd.user.cancel_create".into(),
        "已取消 - 未创建用户 '{}'。".into(),
    );
    m.insert(
        "cmd.user.cancel_delete".into(),
        "已取消 - 用户 '{}' 未被删除。".into(),
    );
    m.insert("cmd.user.col_home".into(), "主目录".into());
    m.insert("cmd.user.col_last_login".into(), "上次登录".into());
    m.insert("cmd.user.col_locked".into(), "锁定".into());
    m.insert("cmd.user.col_sudo".into(), "SUDO".into());
    m.insert("cmd.user.col_uid".into(), "UID".into());
    m.insert("cmd.user.col_user".into(), "用户名".into());
    m.insert(
        "cmd.user.confirm_no_password".into(),
        "确定要创建不带密码的用户 '{}' 吗？".into(),
    );
    m.insert("cmd.user.confirm_delete".into(), "删除用户 '{}'？".into());
    m.insert("cmd.user.created_named".into(), "已创建用户 '{}'。".into());
    m.insert("cmd.user.deleted".into(), "已删除用户 '{}'。".into());
    m.insert(
        "cmd.user.exists".into(),
        "用户 '{}' 已存在 - 未创建。".into(),
    );
    m.insert(
        "cmd.user.invalid_name".into(),
        "'{}' 不是该系统接受的用户名。".into(),
    );
    m.insert(
        "cmd.user.invalid_password".into(),
        "密码必须为 1-128 个字符且不能包含控制字符 - 未创建用户 '{}'。".into(),
    );
    m.insert("cmd.user.io".into(), "用户存储错误：{}".into());
    m.insert(
        "cmd.user.legacy_notice".into(),
        "发现旧版 ntc 账户 - 运行 'user migrate' 将其创建为操作系统账户。".into(),
    );
    m.insert("cmd.user.list_empty".into(), "未找到账户。".into());
    m.insert(
        "cmd.user.locked".into(),
        "用户 '{}' 已被锁定 - 使用 'user lock {} off' 解锁。".into(),
    );
    m.insert(
        "cmd.user.login_cancelled".into(),
        "已取消登录 - 未读取 '{}' 的密码。".into(),
    );
    m.insert(
        "cmd.user.login_needs_root".into(),
        "只有 root 才能校验其他账户的密码 - 请以 root 运行 ntc，或使用该账户自身登录。".into(),
    );
    m.insert(
        "cmd.user.logged_in".into(),
        "已通过用户 '{}' 的密码验证。".into(),
    );
    m.insert("cmd.user.lock_off".into(), "已解锁用户 '{}'。".into());
    m.insert("cmd.user.lock_on".into(), "已锁定用户 '{}'。".into());
    m.insert(
        "cmd.user.migrate_archived".into(),
        "旧账户文件已移动到 {}。".into(),
    );
    m.insert(
        "cmd.user.migrate_created".into(),
        "已迁移用户 '{}'。".into(),
    );
    m.insert(
        "cmd.user.migrate_empty".into(),
        "没有需要迁移的旧版 ntc 账户。".into(),
    );
    m.insert(
        "cmd.user.migrate_exists".into(),
        "用户 '{}' 已存在 - 已跳过。".into(),
    );
    m.insert(
        "cmd.user.migrate_local".into(),
        "迁移需要使用操作系统账户后端（取消 NTC_USER_BACKEND=local）。".into(),
    );
    m.insert(
        "cmd.user.migrate_summary".into(),
        "迁移完成：创建 {} 个，失败 {} 个。".into(),
    );
    m.insert("cmd.user.migrate_would".into(), "将创建用户 '{}'。".into());
    m.insert(
        "cmd.user.name_required".into(),
        "缺少用户名 - 用法：user {}".into(),
    );
    m.insert("cmd.user.never".into(), "从未".into());
    m.insert(
        "cmd.user.no_password_account".into(),
        "用户 '{}' 没有密码 - 请先设置密码再登录。".into(),
    );
    m.insert(
        "cmd.user.no_password_hint".into(),
        "尚未为 '{}' 设置密码 - 在设置密码前无法登录或解锁。".into(),
    );
    m.insert(
        "cmd.user.no_password_warning".into(),
        "未提供密码 - 账户 '{}' 将没有密码，在设置密码前无法登录。".into(),
    );

    m.insert("cmd.user.not_found".into(), "未找到用户 '{}'。".into());
    m.insert("cmd.user.off".into(), "关".into());
    m.insert("cmd.user.on".into(), "开".into());
    m.insert(
        "cmd.user.password_empty".into(),
        "密码不能为空 - 未创建用户 '{}'。".into(),
    );
    m.insert(
        "cmd.user.password_mismatch".into(),
        "两次输入的密码不一致 - 未创建用户 '{}'。".into(),
    );
    m.insert("cmd.user.password_prompt".into(), "密码：".into());
    m.insert(
        "cmd.user.permission_denied".into(),
        "权限不足 - 请以 root 或管理员身份运行 ntc。".into(),
    );
    m.insert(
        "cmd.user.purge_warning".into(),
        "这也会删除 '{}' 的主目录。".into(),
    );
    m.insert("cmd.user.retype_prompt".into(), "再次输入密码：".into());
    m.insert(
        "cmd.user.state_invalid".into(),
        "'{}' 不是有效状态 - 请使用 on 或 off。".into(),
    );
    m.insert(
        "cmd.user.state_required".into(),
        "缺少 on|off - 用法：user {}".into(),
    );
    m.insert(
        "cmd.user.sudo_off".into(),
        "已关闭用户 '{}' 的 sudo 权限。".into(),
    );
    m.insert(
        "cmd.user.sudo_on".into(),
        "已开启用户 '{}' 的 sudo 权限。".into(),
    );
    m.insert(
        "cmd.user.unknown_subcommand".into(),
        "未知的 user 子命令 '{}'。".into(),
    );
    m.insert(
        "cmd.user.unsupported".into(),
        "此系统无法管理操作系统账户：{}".into(),
    );
    m.insert("cmd.user.backend_error".into(), "账户操作失败：{}".into());
    m.insert(
        "cmd.user.wrong_password".into(),
        "用户 '{}' 的密码错误。".into(),
    );
}
