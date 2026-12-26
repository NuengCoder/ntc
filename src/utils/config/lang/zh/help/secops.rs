use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.secops.title".into(),
        "SECOPS - 安全运维外壳：".into(),
    );

    m.insert(
        "help.secops.launch".into(),
        "secops ## 打开安全运维外壳".into(),
    );

    m.insert(
        "help.secops.overview".into(),
        "overview ## 系统安全概览（同 status）".into(),
    );

    m.insert(
        "help.secops.firewall".into(),
        "firewall [子命令] ## 防火墙管理（status、rules、on/off（enable/disable）、policy、add、remove、block、unblock、program、log、profile、reset、export、import；Linux：Ubuntu 优先用 ufw，其他发行版优先用 firewalld）".into(),
    );

    m.insert(
        "help.secops.hardening".into(),
        "hardening ## 安全操作系统加固检查（同 seos）".into(),
    );

    m.insert(
        "help.secops.ports".into(),
        "ports ## 本地端口枚举与分析".into(),
    );

    m.insert("help.secops.users".into(), "users ## 用户与权限审计".into());

    m.insert(
        "help.secops.scan".into(),
        "scan <host> [--top N] ## 主机/端口扫描（优先 nmap，否则用内置扫描器）".into(),
    );

    m.insert(
        "help.secops.audit".into(),
        "audit [n] ## 查询安全/审计日志".into(),
    );

    m.insert(
        "help.secops.report".into(),
        "report [markdown|json|csv|both|all] ## 在此写入安全报告（默认 Markdown）".into(),
    );

    m.insert(
        "help.secops.clear".into(),
        "clear / cls ## 清空终端屏幕".into(),
    );

    m.insert(
        "help.secops.exit".into(),
        "exit ## 关闭 secops 并返回 ntc 外壳".into(),
    );

    m.insert(
        "help.secops.note".into(),
        "防火墙更改需要管理员/root 权限。Linux 在 Ubuntu 上优先用 ufw，在 Fedora/CentOS/Rocky/RHEL 上优先用 firewalld，并以 iptables/nftables 作为后备。nmap 可选：用 ntpkg install nmap 安装。".into(),
    );

    m.insert("help.secops.example1".into(), "secops".into());

    m.insert(
        "help.secops.example2".into(),
        "secops > scan 192.168.1.1 --top 100".into(),
    );

    m.insert(
        "help.secops.example3".into(),
        "secops > firewall add 8080 tcp allow".into(),
    );

    m.insert(
        "help.compact.secops".into(),
        "安全运维外壳：防火墙、加固、端口、用户、扫描、报告".into(),
    );
    m.insert("help.secops.note2".into(), "修改防火墙需要 admin/root 权限；Linux 在 Ubuntu 上优先使用 ufw，在其他发行版上优先使用 firewalld。".into());
    m.insert("help.secops.example4".into(), "secops > overview ## 系统安全概述".into());
    m.insert("help.secops.example5".into(), "secops > hardening ## OS强化检查".into());
    m.insert("help.secops.example6".into(), "secops > ports ## 本地监听端口".into());
    m.insert("help.secops.example7".into(), "secops > users ## 账户及权限审核".into());
    m.insert("help.secops.example8".into(), "secops > firewall status ## 防火墙状态".into());
    m.insert("help.secops.example9".into(), "secops > firewall rules ## 列出防火墙规则".into());
    m.insert("help.secops.example10".into(), "secops > audit 20 ## 显示最近 20 条审核条目".into());
    m.insert("help.secops.example11".into(), "secops > report markdown ## 在这里写一个 Markdown 报告".into());
    m.insert("help.secops.example12".into(), "secops > scan 192.168.1.1 --top 100 ## 主机扫描".into());
}
