use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.secops.title".into(),
        "SECOPS - security operations shell:".into(),
    );

    m.insert(
        "help.secops.launch".into(),
        "secops ## Open the security operations shell".into(),
    );

    m.insert(
        "help.secops.overview".into(),
        "overview ## System security overview (also: status)".into(),
    );

    m.insert(
        "help.secops.firewall".into(),
        "firewall [sub] ## Firewall management (status, rules, on/off (enable/disable), policy, add, remove, block, unblock, program, log, profile, reset, export, import; Linux: Ubuntu uses ufw first, other distros use firewalld first)".into(),
    );

    m.insert(
        "help.secops.hardening".into(),
        "hardening ## Secure OS hardening checks (also: seos)".into(),
    );

    m.insert(
        "help.secops.ports".into(),
        "ports ## Local port enumeration and analysis".into(),
    );

    m.insert(
        "help.secops.users".into(),
        "users ## User and privilege audit".into(),
    );

    m.insert(
        "help.secops.scan".into(),
        "scan <host> [--top N] ## Host/port scan (nmap, else the built-in scanner)".into(),
    );

    m.insert(
        "help.secops.audit".into(),
        "audit [n] ## Query the security/audit log".into(),
    );

    m.insert(
        "help.secops.report".into(),
        "report [markdown|json|csv|both|all] ## Write a security report here (Markdown by default)".into(),
    );

    m.insert(
        "help.secops.clear".into(),
        "clear / cls ## Clear the terminal screen".into(),
    );

    m.insert(
        "help.secops.exit".into(),
        "exit ## Close secops and return to the ntc shell".into(),
    );

    m.insert(
        "help.secops.note".into(),
        "Firewall changes need administrator/root rights. Linux picks ufw first on Ubuntu and firewalld first on Fedora/CentOS/Rocky/RHEL, with iptables/nftables as fallback. nmap is optional: install it with ntpkg install nmap.".into(),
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
        "Security operations shell: firewall, hardening, ports, users, scan, report"
            .into(),
    );
    m.insert("help.secops.note2".into(), "Firewall changes need admin/root; Linux picks ufw first on Ubuntu and firewalld first on other distros.".into());
    m.insert("help.secops.example4".into(), "secops > overview ## System security overview".into());
    m.insert("help.secops.example5".into(), "secops > hardening ## OS hardening checks".into());
    m.insert("help.secops.example6".into(), "secops > ports ## Local listening ports".into());
    m.insert("help.secops.example7".into(), "secops > users ## Account and privilege audit".into());
    m.insert("help.secops.example8".into(), "secops > firewall status ## Firewall status".into());
    m.insert("help.secops.example9".into(), "secops > firewall rules ## List firewall rules".into());
    m.insert("help.secops.example10".into(), "secops > audit 20 ## Show the last 20 audit entries".into());
    m.insert("help.secops.example11".into(), "secops > report markdown ## Write a Markdown report here".into());
    m.insert("help.secops.example12".into(), "secops > scan 192.168.1.1 --top 100 ## Host scan".into());
}
