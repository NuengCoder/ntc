use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "secops.no_args".into(),
        "secops opens its own shell and takes no arguments (use --help to see the commands).".into(),
    );

    m.insert(
        "secops.editor_fail".into(),
        "Cannot start the line editor: {}".into(),
    );

    m.insert(
        "secops.unknown_cmd".into(),
        "Unknown secops command '{}'.".into(),
    );

    m.insert(
        "secops.hint_help".into(),
        "Type 'help' to list the secops commands.".into(),
    );

    m.insert("secops.bye".into(), "secops closed.".into());

    m.insert(
        "secops.scan_usage".into(),
        "Usage: scan <host> [--top N]".into(),
    );

    m.insert(
        "secops.report_written".into(),
        "Report written: {}".into(),
    );

    m.insert(
        "secops.report_usage".into(),
        "Usage: report [markdown | json | csv | both | all]".into(),
    );

    m.insert(
        "secops.firewall_usage".into(),
        "Usage: firewall [status | rules | on | off | enable | disable | policy allow|block | add <port|range> [tcp|udp|any] [allow|block] [in|out] [--name|--remote|--program|--profile|--desc] | remove <port|name> [tcp|udp] | block <address|port> [in|out] | unblock <address> | program <path> [allow|block] | log on|off | profile <domain|private|public> on|off | reset | export <file> | import <file>]".into(),
    );

    m.insert(
        "secops.firewall_block_usage".into(),
        "Usage: firewall block <address> [in|out] — or firewall block <port> [tcp|udp]; firewall unblock <address> removes the address rule.".into(),
    );

    m.insert(
        "secops.firewall_program_usage".into(),
        "Usage: firewall program <path> [allow|block]".into(),
    );

    m.insert(
        "secops.firewall_log_usage".into(),
        "Usage: firewall log on|off".into(),
    );

    m.insert(
        "secops.firewall_profile_usage".into(),
        "Usage: firewall profile <domain|private|public> on|off (got '{}')".into(),
    );

    m.insert(
        "secops.firewall_reset_confirm".into(),
        "Reset every firewall rule to the platform default?".into(),
    );

    m.insert(
        "secops.firewall_reset_cancelled".into(),
        "Firewall reset cancelled.".into(),
    );

    m.insert(
        "secops.firewall_export_usage".into(),
        "Usage: firewall export <file>".into(),
    );

    m.insert(
        "secops.firewall_import_usage".into(),
        "Usage: firewall import <file>".into(),
    );

    m.insert(
        "secops.firewall_no_profiles".into(),
        "Per-profile firewall state is a Windows feature; this platform keeps one global state.".into(),
    );

    m.insert(
        "secops.firewall_ufw_program".into(),
        "This firewall backend has no per-program rules: filter by port or by address instead.".into(),
    );

    m.insert(
        "secops.firewall_ufw_hint".into(),
        "Use firewall add <port> [tcp|udp] or firewall block <address>.".into(),
    );

    m.insert(
        "secops.firewall_linux_remove_hint".into(),
        "On Linux rules are removed by port: firewall remove <port> [tcp|udp].".into(),
    );

    m.insert(
        "secops.firewall_linux_import_hint".into(),
        "The exported listing cannot be restored directly; re-add the rules with firewall add.".into(),
    );

    m.insert(
        "secops.firewall_missing_value".into(),
        "Missing value for '{}'.".into(),
    );

    m.insert(
        "secops.firewall_unknown_flag".into(),
        "Unknown firewall option '{}'.".into(),
    );

    m.insert(
        "secops.firewall_policy_usage".into(),
        "Usage: firewall policy allow | firewall policy block".into(),
    );

    m.insert(
        "secops.firewall_add_usage".into(),
        "Usage: firewall add <port> [tcp|udp] [allow|block]".into(),
    );

    m.insert(
        "secops.firewall_remove_usage".into(),
        "Usage: firewall remove <port> [tcp|udp]".into(),
    );

    m.insert(
        "secops.admin_required".into(),
        "This action needs administrator or root rights. Start ntc elevated (Run as administrator / sudo) and try again.".into(),
    );

    m.insert(
        "secops.linux_ufw_missing".into(),
        "No supported firewall tool found: install ufw, firewalld, nftables or iptables.".into(),
    );

    m.insert(
        "secops.firewall_linux_service_unavailable".into(),
        "This firewall action needs firewalld or ufw on Linux.".into(),
    );

    m.insert(
        "secops.not_supported".into(),
        "This action is not supported on this platform.".into(),
    );

    m.insert(
        "secops.macos_rules".into(),
        "macOS port rules are managed by pf. secops manages only the application firewall here.".into(),
    );

    m.insert(
        "secops.audit_admin_hint".into(),
        "Run ntc as administrator to read the Windows Security log.".into(),
    );

    m.insert(
        "secops.audit_unavailable".into(),
        "No readable audit log found. Try journalctl (systemd) or run as root.".into(),
    );

    m.insert(
        "secops.admin_hint_users".into(),
        "Run ntc elevated for the complete account list and login history.".into(),
    );
}
