use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "secops.no_args".into(),
        "secops 会打开自己的外壳，不接受参数（用 --help 查看命令）。".into(),
    );

    m.insert("secops.editor_fail".into(), "无法启动行编辑器：{}".into());

    m.insert(
        "secops.unknown_cmd".into(),
        "未知的 secops 命令 '{}'。".into(),
    );

    m.insert(
        "secops.hint_help".into(),
        "输入 'help' 查看 secops 命令列表。".into(),
    );

    m.insert("secops.bye".into(), "secops 已关闭。".into());

    m.insert(
        "secops.scan_usage".into(),
        "用法：scan <host> [--top N]".into(),
    );

    m.insert("secops.report_written".into(), "报告已写入：{}".into());

    m.insert(
        "secops.report_usage".into(),
        "用法：report [markdown | json | csv | both | all]".into(),
    );

    m.insert(
        "secops.firewall_usage".into(),
        "用法：firewall [status | rules | on | off | enable | disable | policy allow|block | add <端口|范围> [tcp|udp|any] [allow|block] [in|out] [--name|--remote|--program|--profile|--desc] | remove <端口|规则名> [tcp|udp] | block <地址|端口> [in|out] | unblock <地址> | program <路径> [allow|block] | log on|off | profile <domain|private|public> on|off | reset | export <文件> | import <文件>]".into(),
    );

    m.insert(
        "secops.firewall_block_usage".into(),
        "用法：firewall block <地址> [in|out] —— 或 firewall block <端口> [tcp|udp]；firewall unblock <地址> 删除该地址规则。".into(),
    );

    m.insert(
        "secops.firewall_program_usage".into(),
        "用法：firewall program <路径> [allow|block]".into(),
    );

    m.insert(
        "secops.firewall_log_usage".into(),
        "用法：firewall log on|off".into(),
    );

    m.insert(
        "secops.firewall_profile_usage".into(),
        "用法：firewall profile <domain|private|public> on|off（收到“{}”）".into(),
    );

    m.insert(
        "secops.firewall_reset_confirm".into(),
        "要把所有防火墙规则重置为系统默认吗？".into(),
    );

    m.insert(
        "secops.firewall_reset_cancelled".into(),
        "已取消防火墙重置。".into(),
    );

    m.insert(
        "secops.firewall_export_usage".into(),
        "用法：firewall export <文件>".into(),
    );

    m.insert(
        "secops.firewall_import_usage".into(),
        "用法：firewall import <文件>".into(),
    );

    m.insert(
        "secops.firewall_no_profiles".into(),
        "按配置档（domain/private/public）控制是 Windows 的功能；本平台只有一个全局状态。".into(),
    );

    m.insert(
        "secops.firewall_ufw_program".into(),
        "此防火墙后端没有按程序放行的规则：请改为按端口或按地址过滤。".into(),
    );

    m.insert(
        "secops.firewall_ufw_hint".into(),
        "可用：firewall add <端口> [tcp|udp] 或 firewall block <地址>。".into(),
    );

    m.insert(
        "secops.firewall_linux_remove_hint".into(),
        "在 Linux 上按端口删除规则：firewall remove <端口> [tcp|udp]。".into(),
    );

    m.insert(
        "secops.firewall_linux_import_hint".into(),
        "导出的列表无法直接还原；请用 firewall add 重新添加规则。".into(),
    );

    m.insert(
        "secops.firewall_missing_value".into(),
        "选项“{}”缺少取值。".into(),
    );

    m.insert(
        "secops.firewall_unknown_flag".into(),
        "未知的防火墙选项“{}”。".into(),
    );


    m.insert(
        "secops.firewall_policy_usage".into(),
        "用法：firewall policy allow | firewall policy block".into(),
    );

    m.insert(
        "secops.firewall_add_usage".into(),
        "用法：firewall add <port> [tcp|udp] [allow|block]".into(),
    );

    m.insert(
        "secops.firewall_remove_usage".into(),
        "用法：firewall remove <port> [tcp|udp]".into(),
    );

    m.insert(
        "secops.admin_required".into(),
        "此操作需要管理员或 root 权限。请以提权方式启动 ntc（以管理员身份运行 / sudo）后重试。".into(),
    );

    m.insert(
        "secops.linux_ufw_missing".into(),
        "未找到受支持的防火墙工具：请安装 ufw、firewalld、nftables 或 iptables。".into(),
    );

    m.insert(
        "secops.firewall_linux_service_unavailable".into(),
        "此防火墙操作在 Linux 上需要 firewalld 或 ufw。".into(),
    );

    m.insert(
        "secops.not_supported".into(),
        "此平台不支持该操作。".into(),
    );

    m.insert(
        "secops.macos_rules".into(),
        "macOS 的端口规则由 pf 管理。这里 secops 只管理应用防火墙。".into(),
    );

    m.insert(
        "secops.audit_admin_hint".into(),
        "请以管理员身份运行 ntc 以读取 Windows 安全日志。".into(),
    );

    m.insert(
        "secops.audit_unavailable".into(),
        "未找到可读取的审计日志。请尝试 journalctl（systemd）或以 root 运行。".into(),
    );

    m.insert(
        "secops.admin_hint_users".into(),
        "以提权方式运行 ntc 可获取完整账户列表和登录历史。".into(),
    );
}
