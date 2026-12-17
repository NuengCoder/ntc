use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "plugin.usage".into(),
        "用法：plugin <list|info|install|remove|trust|untrust|enable|disable|run> ...".into(),
    );

    m.insert("plugin.status.enabled".into(), "已启用".into());
    m.insert("plugin.status.disabled".into(), "已禁用".into());
    m.insert("plugin.status.untrusted".into(), "未信任".into());
    m.insert("plugin.status.modified".into(), "已修改".into());

    m.insert("plugin.list_empty".into(), "未安装任何插件。".into());
    m.insert("plugin.list_hint".into(), "插件目录：{}".into());
    m.insert("plugin.list_header".into(), "插件（{}）：".into());
    m.insert("plugin.project_header".into(), "项目插件（{}）：".into());
    m.insert(
        "plugin.list_trust_hint".into(),
        "运行插件前，先用 'plugin trust <id>' 信任它。".into(),
    );

    m.insert("plugin.info_header".into(), "插件 {}".into());
    m.insert("plugin.info_name".into(), "名称：".into());
    m.insert("plugin.info_version".into(), "版本：".into());
    m.insert("plugin.info_abi".into(), "abi：".into());
    m.insert("plugin.info_status".into(), "状态：".into());
    m.insert("plugin.info_path".into(), "路径：".into());
    m.insert("plugin.info_entry".into(), "入口：".into());
    m.insert("plugin.info_hash".into(), "sha256：".into());
    m.insert("plugin.info_description".into(), "说明：".into());
    m.insert("plugin.info_commands".into(), "命令：".into());
    m.insert("plugin.info_project".into(), "项目：".into());
    m.insert("plugin.info_no_commands".into(), "（无命令）".into());

    m.insert(
        "plugin.installed".into(),
        "已安装 '{}'（未信任）到 {}。".into(),
    );
    m.insert(
        "plugin.install_hint".into(),
        "检查后，用以下命令启用：plugin trust {}".into(),
    );
    m.insert("plugin.install_error".into(), "plugin install：{}".into());
    m.insert("plugin.removed".into(), "已删除插件 '{}'。".into());
    m.insert(
        "plugin.project_remove".into(),
        "插件 '{}' 属于此项目；请手动从 .ntc/plugins 删除。".into(),
    );
    m.insert(
        "plugin.project_toggle".into(),
        "插件 '{}' 是项目插件；取消信任即可停用。".into(),
    );
    m.insert(
        "plugin.trusted_project".into(),
        "已信任项目插件 '{}'。".into(),
    );
    m.insert(
        "plugin.untrusted_project".into(),
        "已取消信任项目插件 '{}'。".into(),
    );
    m.insert(
        "plugin.trusted".into(),
        "已信任 '{}' 并启用（sha256 {}…）。".into(),
    );
    m.insert("plugin.trust_commands".into(), "命令：{}".into());
    m.insert(
        "plugin.command_help_header".into(),
        "插件命令 {}".into(),
    );
    m.insert("plugin.command_help_usage".into(), "用法：".into());
    m.insert("plugin.command_help_about".into(), "说明：".into());
    m.insert("plugin.command_help_subcommands".into(), "子命令：".into());
    m.insert("plugin.command_help_flags".into(), "选项：".into());
    m.insert("plugin.command_help_long".into(), "长格式：".into());
    m.insert("plugin.info_direct".into(), "直接".into());
    m.insert("plugin.info_namespaced".into(), "带命名空间".into());
    m.insert(
        "plugin.trust_conflict".into(),
        "无法信任 '{}'：{}".into(),
    );
    m.insert(
        "plugin.trust_alias_conflict".into(),
        "无法信任 '{}'：命令 '{}' 与 run 别名冲突。".into(),
    );
    m.insert(
        "plugin.untrusted".into(),
        "已取消信任并停用 '{}'。".into(),
    );
    m.insert("plugin.trust_error".into(), "plugin {}：{}".into());
    m.insert("plugin.enabled".into(), "已启用插件 '{}'。".into());
    m.insert("plugin.disabled".into(), "已停用插件 '{}'。".into());

    m.insert("plugin.not_installed".into(), "插件 '{}' 未安装。".into());
    m.insert(
        "plugin.need_trust".into(),
        "插件 '{}' 未信任；请先运行 'plugin trust {}'。".into(),
    );
    m.insert(
        "plugin.modified_trust".into(),
        "插件 '{}' 在信任后被修改；请再次运行 'plugin trust {}'。".into(),
    );
    m.insert(
        "plugin.disabled_state".into(),
        "插件 '{}' 已停用；请先运行 'plugin enable {}'。".into(),
    );
    m.insert(
        "plugin.unknown_command".into(),
        "插件 '{}' 没有命令 '{}'。".into(),
    );
    m.insert("plugin.load_error".into(), "plugin {}：{}".into());
    m.insert("plugin.scan_error".into(), "插件位于 {}：{}".into());
    m.insert("plugin.run_error".into(), "plugin {}：{}".into());
    m.insert(
        "plugin.exit_code".into(),
        "插件 '{}' 已退出，代码 {}。".into(),
    );
    m.insert(
        "plugin.effect_chdir".into(),
        "插件 chdir '{}' 失败：{}".into(),
    );
    m.insert(
        "plugin.not_a_source".into(),
        "'{}' 不是目录或 git 网址".into(),
    );
    m.insert(
        "plugin.git_missing".into(),
        "使用网址来源需要 git（{}）".into(),
    );
    m.insert(
        "plugin.clone_failed".into(),
        "无法克隆 '{}'：{}".into(),
    );
    m.insert(
        "plugin.bad_hash".into(),
        "'{}' 不是 64 位十六进制 SHA-256".into(),
    );
}
