//! Firewall management for the `secops` shell.
//!
//! Windows: `netsh advfirewall`. Linux: Ubuntu-family distros prefer `ufw`
//! first; other distros prefer `firewalld` (`firewall-cmd`) first. Both fall
//! back to the other tool, then `iptables` and `nftables`. macOS: the
//! application firewall (`socketfilterfw`). Every change needs administrator
//! or root rights; a refusal is reported with that hint.
//!
//! Beyond on/off and default policy the shell can add inbound **and**
//! outbound rules (port, port range, protocol `any`, remote address, program,
//! rule name, profile, description), block and unblock a single address,
//! allow or block a program, toggle logging, enable/disable one profile,
//! reset the rule set and export/import it. Each platform maps what it can and
//! reports the rest as unsupported instead of pretending.

use super::util;
use crate::t;

/// Linux firewall tools we can drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LinuxBackend {
    Ufw,
    Firewalld,
    Nft,
    Iptables,
}

impl LinuxBackend {
    fn tool(self) -> &'static str {
        match self {
            LinuxBackend::Ufw => "ufw",
            LinuxBackend::Firewalld => "firewall-cmd",
            LinuxBackend::Nft => "nft",
            LinuxBackend::Iptables => "iptables",
        }
    }
}

/// True when `/etc/os-release` describes Ubuntu or an Ubuntu derivative.
fn is_ubuntu_release(os_release: &str) -> bool {
    for line in os_release.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"').to_lowercase();
        match key.trim() {
            "ID" if value == "ubuntu" => return true,
            "ID_LIKE" if value.split_whitespace().any(|word| word == "ubuntu") => {
                return true;
            }
            _ => {}
        }
    }
    false
}

/// Preference order on Linux: Ubuntu uses `ufw` first; every other distro
/// (Fedora, CentOS, Rocky, RHEL, Debian, Arch, ...) uses `firewalld` first.
fn preferred_backends(os_release: &str) -> [LinuxBackend; 4] {
    if is_ubuntu_release(os_release) {
        [
            LinuxBackend::Ufw,
            LinuxBackend::Firewalld,
            LinuxBackend::Iptables,
            LinuxBackend::Nft,
        ]
    } else {
        [
            LinuxBackend::Firewalld,
            LinuxBackend::Ufw,
            LinuxBackend::Iptables,
            LinuxBackend::Nft,
        ]
    }
}

fn select_backend<F>(os_release: &str, installed: F) -> Option<LinuxBackend>
where
    F: Fn(&str) -> bool,
{
    preferred_backends(os_release)
        .into_iter()
        .find(|backend| installed(backend.tool()))
}

/// Pick the first firewall tool installed on this Linux host, following the
/// distro-specific priority order.
fn linux_backend() -> Option<LinuxBackend> {
    let os_release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    select_backend(&os_release, |tool| which::which(tool).is_ok())
}

fn firewalld_status_lines() -> Vec<String> {
    let mut out = Vec::new();
    match util::run("firewall-cmd", &["--state"]) {
        Ok(text) => out.push(format!("Firewalld state: {}", text.trim())),
        Err(error) => {
            out.push(error);
            out.push(t!("secops.admin_required"));
            return out;
        }
    }
    if which::which("systemctl").is_ok() {
        if let Ok(text) = util::run("systemctl", &["is-enabled", "firewalld"]) {
            out.push(format!("Firewalld boot: {}", text.trim()));
        }
    }
    if let Ok(zone) = util::run("firewall-cmd", &["--get-default-zone"]) {
        out.push(format!("Default zone: {}", zone.trim()));
    }
    if let Ok(all) = util::run("firewall-cmd", &["--list-all"]) {
        out.extend(util::lines(&all, 30));
    }
    out
}

pub(super) fn status_lines() -> Vec<String> {
    if cfg!(windows) {
        let mut out = Vec::new();
        match util::run("netsh", &["advfirewall", "show", "allprofiles", "state"]) {
            Ok(text) => out.extend(parse_windows_state(&text)),
            Err(error) => out.push(error),
        }
        match util::run(
            "netsh",
            &["advfirewall", "show", "allprofiles", "firewallpolicy"],
        ) {
            Ok(text) => out.extend(parse_windows_policy(&text)),
            Err(error) => out.push(error),
        }
        out
    } else if cfg!(target_os = "linux") {
        match linux_backend() {
            Some(LinuxBackend::Ufw) => match util::run("ufw", &["status", "verbose"]) {
                Ok(text) => util::lines(&text, 40),
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            Some(LinuxBackend::Firewalld) => firewalld_status_lines(),
            Some(LinuxBackend::Nft) => match util::run("nft", &["list", "ruleset"]) {
                Ok(text) => util::lines(&text, 40),
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            Some(LinuxBackend::Iptables) => match util::run("iptables", &["-S"]) {
                Ok(text) => util::lines(&text, 40),
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            None => vec![t!("secops.linux_ufw_missing")],
        }
    } else if cfg!(target_os = "macos") {
        let exe = "/usr/libexec/ApplicationFirewall/socketfilterfw";
        let mut out = Vec::new();
        for (label, arg) in [
            ("Global state", "--getglobalstate"),
            ("Stealth mode", "--getstealthmode"),
            ("Block all", "--getblockall"),
        ] {
            match util::run(exe, &[arg]) {
                Ok(text) => out.push(format!("{}: {}", label, text.trim())),
                Err(error) => out.push(error),
            }
        }
        out
    } else {
        vec![t!("secops.not_supported")]
    }
}

pub(super) fn rules_lines() -> Vec<String> {
    if cfg!(windows) {
        match util::run(
            "netsh",
            &[
                "advfirewall",
                "firewall",
                "show",
                "rule",
                "name=all",
                "dir=in",
            ],
        ) {
            Ok(text) => {
                let mut rules = parse_windows_rules(&text);
                if rules.len() > 80 {
                    let extra = rules.len() - 80;
                    rules.truncate(80);
                    rules.push(format!("... {} more rule(s)", extra));
                }
                rules
            }
            Err(error) => vec![error],
        }
    } else if cfg!(target_os = "linux") {
        match linux_backend() {
            Some(LinuxBackend::Ufw) => match util::run("ufw", &["status", "numbered"]) {
                Ok(text) => util::lines(&text, 80),
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            Some(LinuxBackend::Firewalld) => match util::run("firewall-cmd", &["--list-all-zones"]) {
                Ok(text) => util::lines(&text, 80),
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            Some(LinuxBackend::Nft) => match util::run("nft", &["list", "ruleset"]) {
                Ok(text) => util::lines(&text, 80),
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            Some(LinuxBackend::Iptables) => match util::run("iptables", &["-S"]) {
                Ok(text) => util::lines(&text, 80),
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            None => vec![t!("secops.linux_ufw_missing")],
        }
    } else if cfg!(target_os = "macos") {
        let exe = "/usr/libexec/ApplicationFirewall/socketfilterfw";
        let mut out = Vec::new();
        match util::run(exe, &["--listapps"]) {
            Ok(text) => out.extend(util::lines(&text, 80)),
            Err(error) => out.push(error),
        }
        out.push(t!("secops.macos_rules"));
        out
    } else {
        vec![t!("secops.not_supported")]
    }
}

/// Enable or disable a systemd firewall unit so the state survives a reboot.
fn append_systemctl(out: &mut Vec<String>, service: &str, on: bool) {
    if which::which("systemctl").is_err() {
        return;
    }
    let verb = if on { "enable" } else { "disable" };
    match util::run("systemctl", &[verb, service]) {
        Ok(_) => out.push(format!(
            "systemd service '{}' {}.",
            service,
            if on { "enabled" } else { "disabled" }
        )),
        Err(error) => out.push(format!("systemd: {}", error)),
    }
}

fn set_enabled_linux(on: bool, ok_message: &str) -> Vec<String> {
    match linux_backend() {
        Some(LinuxBackend::Ufw) => {
            let ok;
            let mut out = match util::run(
                "ufw",
                &["--force", if on { "enable" } else { "disable" }],
            ) {
                Ok(text) => {
                    ok = true;
                    let mut lines = vec![ok_message.to_string()];
                    if !text.trim().is_empty() {
                        lines.extend(util::lines(&text, 6));
                    }
                    lines
                }
                Err(error) => {
                    ok = false;
                    vec![error, t!("secops.admin_required")]
                }
            };
            if ok {
                append_systemctl(&mut out, "ufw", on);
            }
            out
        }
        Some(LinuxBackend::Firewalld) => {
            // firewalld is a systemd service: enable --now also starts it.
            let verb = if on { "enable" } else { "disable" };
            let mut out = run_result("systemctl", &[verb, "--now", "firewalld"], ok_message);
            if on && out.first().map(|line| line.as_str() == ok_message).unwrap_or(false) {
                if let Err(error) = util::run("firewall-cmd", &["--reload"]) {
                    out.push(format!("firewall-cmd --reload failed: {}", error));
                }
            }
            out
        }
        Some(LinuxBackend::Nft) => {
            let verb = if on { "enable" } else { "disable" };
            run_result("systemctl", &[verb, "--now", "nftables"], ok_message)
        }
        Some(LinuxBackend::Iptables) => {
            let verb = if on { "enable" } else { "disable" };
            run_result("systemctl", &[verb, "--now", "iptables"], ok_message)
        }
        None => vec![t!("secops.linux_ufw_missing")],
    }
}

pub(super) fn set_enabled(on: bool) -> Vec<String> {
    let ok_message = if on {
        "Firewall enabled."
    } else {
        "Firewall disabled."
    };
    if cfg!(windows) {
        run_result(
            "netsh",
            &[
                "advfirewall",
                "set",
                "allprofiles",
                "state",
                if on { "on" } else { "off" },
            ],
            ok_message,
        )
    } else if cfg!(target_os = "linux") {
        set_enabled_linux(on, ok_message)
    } else if cfg!(target_os = "macos") {
        run_result(
            "/usr/libexec/ApplicationFirewall/socketfilterfw",
            &["--setglobalstate", if on { "on" } else { "off" }],
            ok_message,
        )
    } else {
        vec![t!("secops.not_supported")]
    }
}

pub(super) fn set_policy(allow_inbound: bool) -> Vec<String> {
    if cfg!(windows) {
        let policy = if allow_inbound {
            "allowinbound,allowoutbound"
        } else {
            "blockinbound,allowoutbound"
        };
        run_result(
            "netsh",
            &["advfirewall", "set", "allprofiles", "firewallpolicy", policy],
            if allow_inbound {
                "Default inbound policy set to allow."
            } else {
                "Default inbound policy set to block."
            },
        )
    } else if cfg!(target_os = "linux") {
        let message = if allow_inbound {
            "Default inbound policy set to allow."
        } else {
            "Default inbound policy set to block."
        };
        match linux_backend() {
            Some(LinuxBackend::Ufw) => run_result(
                "ufw",
                &[
                    "default",
                    if allow_inbound { "allow" } else { "deny" },
                    "incoming",
                ],
                message,
            ),
            Some(LinuxBackend::Firewalld) => {
                let arg = if allow_inbound {
                    "--set-target=ACCEPT"
                } else {
                    "--set-target=DROP"
                };
                let mut out = match util::run("firewall-cmd", &["--permanent", arg]) {
                    Ok(_) => vec![message.to_string()],
                    Err(error) => vec![error, t!("secops.admin_required")],
                };
                if out.first().map(|line| line.as_str() == message).unwrap_or(false) {
                    if let Err(error) = util::run("firewall-cmd", &["--reload"]) {
                        out.push(format!("firewall-cmd --reload failed: {}", error));
                    }
                }
                out
            }
            Some(_) => vec![t!("secops.firewall_linux_service_unavailable")],
            None => vec![t!("secops.linux_ufw_missing")],
        }
    } else {
        vec![t!("secops.not_supported"), t!("secops.macos_rules")]
    }
}

/// Add a rule for one port — the short form of [`add_spec`].
pub(super) fn add_rule(port: &str, proto: &str, allow: bool) -> Vec<String> {
    add_spec(&RuleSpec::port(port, proto, allow))
}

/// Remove a rule: a port (the name `secops_<port>_<proto>`), a port range
/// or an explicit rule name.
pub(super) fn remove_rule(port_or_name: &str, proto: &str) -> Vec<String> {
    let looks_like_port = !port_or_name.is_empty()
        && port_or_name
            .chars()
            .all(|c| c.is_ascii_digit() || c == '-');
    let name = if looks_like_port {
        format!(
            "secops_{}_{}",
            sanitize(port_or_name),
            normalize_proto(proto)
        )
    } else {
        port_or_name.to_string()
    };
    if cfg!(windows) {
        run_result(
            "netsh",
            &[
                "advfirewall",
                "firewall",
                "delete",
                "rule",
                &format!("name={}", name),
            ],
            &format!("Removed rule '{}'.", name),
        )
    } else if cfg!(target_os = "linux") {
        match linux_backend() {
            Some(LinuxBackend::Ufw) => {
                let spec = format!(
                    "{}{}",
                    port_or_name.replace('-', ":"),
                    if normalize_proto(proto) == "any" {
                        String::new()
                    } else {
                        format!("/{}", normalize_proto(proto))
                    }
                );
                // A ufw rule remembers its direction and action, so try the
                // inbound and outbound forms for both actions.
                let candidates: [Vec<&str>; 4] = [
                    vec!["delete", "allow", &spec],
                    vec!["delete", "allow", "out", &spec],
                    vec!["delete", "deny", &spec],
                    vec!["delete", "deny", "out", &spec],
                ];
                let mut deleted = Vec::new();
                let mut last_error = None;
                for args in candidates {
                    match util::run("ufw", &args) {
                        Ok(_) => {
                            let label = args[1..].join(" ");
                            deleted.push(label);
                        }
                        Err(error) => last_error = Some(error),
                    }
                }
                if deleted.is_empty() {
                    vec![
                        last_error.unwrap_or_else(|| t!("secops.firewall_linux_remove_hint")),
                        t!("secops.admin_required"),
                    ]
                } else {
                    deleted
                        .into_iter()
                        .map(|label| format!("Deleted ufw rule: {}.", label))
                        .collect()
                }
            }
            Some(LinuxBackend::Firewalld) => {
                if !looks_like_port {
                    return vec![t!("secops.firewall_linux_remove_hint")];
                }
                let allow = RuleSpec::port(port_or_name, proto, true);
                let block = RuleSpec::port(port_or_name, proto, false);
                let mut rules = Vec::new();
                for spec in [&allow, &block] {
                    if let Some(mut built) = firewalld_rich_rules(spec) {
                        rules.append(&mut built);
                    }
                }
                let mut removed = 0usize;
                let mut last_error = None;
                for rule in &rules {
                    let arg = format!("--remove-rich-rule={}", rule);
                    match util::run("firewall-cmd", &["--permanent", &arg]) {
                        Ok(_) => removed += 1,
                        Err(error) => last_error = Some(error),
                    }
                }
                if removed > 0 {
                    if let Err(error) = util::run("firewall-cmd", &["--reload"]) {
                        return vec![
                            format!("Removed {} rule(s) for {}.", removed, port_or_name),
                            format!("firewall-cmd --reload failed: {}", error),
                        ];
                    }
                    vec![format!("Removed {} rule(s) for {}.", removed, port_or_name)]
                } else if let Some(error) = last_error {
                    vec![error, t!("secops.admin_required")]
                } else {
                    vec![format!("No matching firewalld rule for {}.", port_or_name)]
                }
            }
            Some(LinuxBackend::Iptables) => {
                if !looks_like_port {
                    return vec![t!("secops.firewall_linux_remove_hint")];
                }
                let variants = port_rule_variants(port_or_name, proto);
                let (removed, last_error) = delete_iptables_rules(&variants);
                if removed > 0 {
                    vec![format!(
                        "Removed {} iptables rule(s) for {}.",
                        removed, port_or_name
                    )]
                } else if let Some(error) = last_error {
                    vec![error, t!("secops.admin_required")]
                } else {
                    vec![format!("No matching iptables rule for {}.", port_or_name)]
                }
            }
            Some(LinuxBackend::Nft) => {
                if !looks_like_port {
                    return vec![t!("secops.firewall_linux_remove_hint")];
                }
                let (removed, last_error) = nft_delete_port(port_or_name, proto);
                if removed > 0 {
                    vec![format!(
                        "Removed {} nftables rule(s) for {}.",
                        removed, port_or_name
                    )]
                } else if let Some(error) = last_error {
                    vec![error, t!("secops.admin_required")]
                } else {
                    vec![format!("No matching nftables rule for {}.", port_or_name)]
                }
            }
            None => vec![t!("secops.linux_ufw_missing")],
        }
    } else {
        vec![t!("secops.not_supported"), t!("secops.macos_rules")]
    }
}

/// Translate a [`RuleSpec`] into firewalld rich-rule strings. `None` when
/// firewalld cannot express the rule (per-program rules) or nothing filters.
fn firewalld_rich_rules(spec: &RuleSpec) -> Option<Vec<String>> {
    if spec.program.is_some() {
        return None;
    }
    let action = if spec.allow { "accept" } else { "drop" };
    let mut base = vec!["rule".to_string(), "family=\"ipv4\"".to_string()];
    if let Some(ref remote) = spec.remote {
        let field = if spec.dir == "out" {
            "destination"
        } else {
            "source"
        };
        base.push(format!("{} address=\"{}\"", field, remote));
    }
    if !spec.port.is_empty() {
        let port = spec.port.replace(':', "-");
        let protos: Vec<&str> = if spec.proto == "any" {
            vec!["tcp", "udp"]
        } else {
            vec![spec.proto.as_str()]
        };
        let mut out = Vec::new();
        for proto in protos {
            let mut parts = base.clone();
            parts.push(format!("port port=\"{}\" protocol=\"{}\"", port, proto));
            parts.push(action.to_string());
            out.push(parts.join(" "));
        }
        Some(out)
    } else if spec.remote.is_some() {
        base.push(action.to_string());
        Some(vec![base.join(" ")])
    } else {
        None
    }
}

/// Translate a [`RuleSpec`] into `iptables` argument lists. Two rules are
/// produced for protocol `any` with a port (one `tcp`, one `udp`).
fn iptables_rule_args(spec: &RuleSpec) -> Option<Vec<Vec<String>>> {
    if spec.program.is_some() {
        return None;
    }
    if spec.port.is_empty() && spec.remote.is_none() {
        return None;
    }
    let chain = if spec.dir == "out" { "OUTPUT" } else { "INPUT" };
    let action = if spec.allow { "ACCEPT" } else { "DROP" };
    let port = if spec.port.is_empty() {
        None
    } else {
        Some(spec.port.replace(':', "-"))
    };
    let protos: Vec<Option<&str>> = match (&port, spec.proto.as_str()) {
        (None, _) => vec![None],
        (Some(_), "any") => vec![Some("tcp"), Some("udp")],
        (Some(_), "udp") => vec![Some("udp")],
        (Some(_), _) => vec![Some("tcp")],
    };
    let mut out = Vec::new();
    for proto in protos {
        let mut args: Vec<String> = vec!["-I".into(), chain.into()];
        if let Some(proto) = proto {
            args.extend(["-p".into(), proto.into()]);
        }
        if let Some(ref remote) = spec.remote {
            if spec.dir == "out" {
                args.extend(["-d".into(), remote.clone()]);
            } else {
                args.extend(["-s".into(), remote.clone()]);
            }
        }
        if let Some(ref port) = port {
            let range = match port.split_once('-') {
                Some((start, end)) if !start.is_empty() && !end.is_empty() => {
                    format!("{}:{}", start, end)
                }
                _ => port.clone(),
            };
            args.extend(["--dport".into(), range]);
        }
        args.extend(["-j".into(), action.into()]);
        out.push(args);
    }
    Some(out)
}

/// Create the dedicated `inet secops` nftables table and chains used for
/// rules added through `secops`. Existing chains are left alone.
fn nft_ensure_table() {
    let _ = util::run("nft", &["add", "table", "inet", "secops"]);
    for chain in ["input", "output"] {
        let exists = util::run("nft", &["list", "chain", "inet", "secops", chain]).is_ok();
        if !exists {
            let _ = util::run(
                "nft",
                &[
                    "add", "chain", "inet", "secops", chain, "{", "type", "filter", "hook",
                    chain, "priority", "0", ";", "policy", "accept", ";",
                ],
            );
        }
    }
}

/// Translate a [`RuleSpec`] into `nft` argument lists. Two rules are produced
/// for protocol `any` with a port (one `tcp`, one `udp`).
fn nft_rule_args(spec: &RuleSpec) -> Option<Vec<Vec<String>>> {
    if spec.program.is_some() {
        return None;
    }
    if spec.port.is_empty() && spec.remote.is_none() {
        return None;
    }
    let chain = if spec.dir == "out" { "output" } else { "input" };
    let action = if spec.allow { "accept" } else { "drop" };
    let mut base = vec![
        "add".to_string(),
        "rule".to_string(),
        "inet".to_string(),
        "secops".to_string(),
        chain.to_string(),
    ];
    if let Some(ref remote) = spec.remote {
        base.push("ip".to_string());
        base.push(if spec.dir == "out" {
            "daddr".to_string()
        } else {
            "saddr".to_string()
        });
        base.push(remote.clone());
    }
    if spec.port.is_empty() {
        base.push(action.to_string());
        return Some(vec![base]);
    }
    let port = spec.port.replace(':', "-");
    let protos: Vec<&str> = if spec.proto == "any" {
        vec!["tcp", "udp"]
    } else {
        vec![spec.proto.as_str()]
    };
    let mut out = Vec::new();
    for proto in protos {
        let mut args = base.clone();
        args.extend([
            proto.to_string(),
            "dport".to_string(),
            port.clone(),
            action.to_string(),
        ]);
        out.push(args);
    }
    Some(out)
}

/// Delete iptables rules for every spec in `specs`.
fn delete_iptables_rules(specs: &[RuleSpec]) -> (usize, Option<String>) {
    let mut removed = 0usize;
    let mut last_error = None;
    for spec in specs {
        if let Some(rules) = iptables_rule_args(spec) {
            for mut args in rules {
                args[0] = "-D".to_string();
                let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
                match util::run("iptables", &borrowed) {
                    Ok(_) => removed += 1,
                    Err(error) => last_error = Some(error),
                }
            }
        }
    }
    (removed, last_error)
}

/// Delete matching rules from the `inet secops` nftables chains.
fn nft_delete_matching<F>(matches: F) -> (usize, Option<String>)
where
    F: Fn(&str) -> bool,
{
    let mut removed = 0usize;
    let mut last_error = None;
    for chain in ["input", "output"] {
        if let Ok(list) = util::run("nft", &["-a", "list", "chain", "inet", "secops", chain]) {
            for line in list.lines() {
                if !matches(line) {
                    continue;
                }
                let Some(handle) = line.split("# handle").nth(1).map(str::trim) else {
                    continue;
                };
                if handle.is_empty() {
                    continue;
                }
                match util::run(
                    "nft",
                    &["delete", "rule", "inet", "secops", chain, "handle", handle],
                ) {
                    Ok(_) => removed += 1,
                    Err(error) => last_error = Some(error),
                }
            }
        }
    }
    (removed, last_error)
}

fn nft_delete_port(port: &str, proto: &str) -> (usize, Option<String>) {
    let port = port.replace(':', "-");
    let normalized = normalize_proto(proto);
    let tcp = format!("tcp dport {} ", port);
    let udp = format!("udp dport {} ", port);
    nft_delete_matching(|line| {
        let tcp_match = line.contains(&tcp);
        let udp_match = line.contains(&udp);
        match normalized.as_str() {
            "tcp" => tcp_match,
            "udp" => udp_match,
            _ => tcp_match || udp_match,
        }
    })
}

fn nft_delete_address(remote: &str) -> (usize, Option<String>) {
    let saddr = format!("ip saddr {} ", remote);
    let daddr = format!("ip daddr {} ", remote);
    nft_delete_matching(|line| line.contains(&saddr) || line.contains(&daddr))
}

fn port_rule_variants(port: &str, proto: &str) -> Vec<RuleSpec> {
    let mut out = Vec::new();
    for allow in [true, false] {
        for dir in ["in", "out"] {
            out.push(RuleSpec {
                port: port.to_string(),
                proto: normalize_proto(proto),
                allow,
                dir: dir.to_string(),
                ..RuleSpec::default()
            });
        }
    }
    out
}

fn address_block_variants(remote: &str) -> Vec<RuleSpec> {
    vec![
        RuleSpec {
            remote: Some(remote.to_string()),
            allow: false,
            dir: "in".to_string(),
            ..RuleSpec::default()
        },
        RuleSpec {
            remote: Some(remote.to_string()),
            allow: false,
            dir: "out".to_string(),
            ..RuleSpec::default()
        },
    ]
}

/// One rule as the user typed it. Empty fields mean "not requested".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct RuleSpec {
    /// `8080`, a range (`8000-8100`) or empty for a program/address rule.
    pub port: String,
    /// `tcp`, `udp` or `any`.
    pub proto: String,
    pub allow: bool,
    /// `in` (default) or `out`.
    pub dir: String,
    /// Remote address or subnet (`10.0.0.5`, `192.168.0.0/24`).
    pub remote: Option<String>,
    /// Full path of the program this rule applies to.
    pub program: Option<String>,
    /// Explicit rule name; a stable one is derived otherwise.
    pub name: Option<String>,
    /// `domain`, `private`, `public` or a comma-separated list (Windows).
    pub profile: Option<String>,
    pub desc: Option<String>,
}

impl RuleSpec {
    /// A rule for one port (and protocol), keeping the old two-argument form.
    pub(super) fn port(port: &str, proto: &str, allow: bool) -> Self {
        Self {
            port: port.to_string(),
            proto: normalize_proto(proto),
            allow,
            dir: "in".to_string(),
            ..Self::default()
        }
    }

    /// Name used on platforms that address rules by name.
    fn rule_name(&self) -> String {
        if let Some(ref name) = self.name {
            return name.clone();
        }
        if let Some(ref remote) = self.remote {
            return format!("secops_block_{}", sanitize(remote));
        }
        if let Some(ref program) = self.program {
            let base = std::path::Path::new(program)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| program.clone());
            return format!(
                "secops_prog_{}_{}",
                sanitize(&base),
                if self.allow { "allow" } else { "block" }
            );
        }
        format!("secops_{}_{}", sanitize(&self.port), self.proto)
    }
}

/// `tcp` unless the user said `udp` or `any`.
pub(super) fn normalize_proto(proto: &str) -> String {
    match proto.to_ascii_lowercase().as_str() {
        "udp" => "udp".to_string(),
        "any" | "all" => "any".to_string(),
        _ => "tcp".to_string(),
    }
}

/// Rule names cannot hold spaces, slashes or colons on Windows.
fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Add (or replace) a rule described by `spec`.
pub(super) fn add_spec(spec: &RuleSpec) -> Vec<String> {
    if cfg!(windows) {
        let name = spec.rule_name();
        let action = if spec.allow { "allow" } else { "block" };
        let mut args: Vec<String> = vec![
            "advfirewall".into(),
            "firewall".into(),
            "add".into(),
            "rule".into(),
            format!("name={}", name),
            format!("dir={}", spec.dir),
            format!("action={}", action),
            format!("protocol={}", spec.proto.to_ascii_uppercase()),
        ];
        if !spec.port.is_empty() {
            args.push(format!("localport={}", spec.port));
        }
        if let Some(ref remote) = spec.remote {
            args.push(format!("remoteip={}", remote));
        }
        if let Some(ref program) = spec.program {
            args.push(format!("program={}", program));
        }
        if let Some(ref profile) = spec.profile {
            args.push(format!("profile={}", profile));
        }
        if let Some(ref desc) = spec.desc {
            args.push(format!("description={}", desc));
        }
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        run_result(
            "netsh",
            &borrowed,
            &format!(
                "Rule '{}' added: {} {} {}{}{}.",
                name,
                spec.dir,
                action,
                spec.proto,
                if spec.port.is_empty() {
                    String::new()
                } else {
                    format!("/{}", spec.port)
                },
                spec.remote
                    .as_ref()
                    .map(|r| format!(" from {}", r))
                    .unwrap_or_default()
            ),
        )
    } else if cfg!(target_os = "linux") {
        add_spec_linux(spec)
    } else if cfg!(target_os = "macos") {
        if spec.program.is_some() {
            return add_macos_program(spec);
        }
        vec![t!("secops.not_supported"), t!("secops.macos_rules")]
    } else {
        vec![t!("secops.not_supported")]
    }
}

fn add_spec_linux(spec: &RuleSpec) -> Vec<String> {
    match linux_backend() {
        Some(LinuxBackend::Ufw) => {
            let Some(args) = ufw_rule_args(spec) else {
                return vec![
                    t!("secops.firewall_ufw_program"),
                    t!("secops.firewall_ufw_hint"),
                ];
            };
            let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
            run_result(
                "ufw",
                &borrowed,
                &format!("Applied ufw rule: ufw {}.", borrowed.join(" ")),
            )
        }
        Some(LinuxBackend::Firewalld) => {
            if spec.program.is_some() {
                return vec![
                    t!("secops.firewall_ufw_program"),
                    t!("secops.firewall_ufw_hint"),
                ];
            }
            let Some(rules) = firewalld_rich_rules(spec) else {
                return vec![t!("secops.firewall_ufw_hint")];
            };
            for rule in &rules {
                let arg = format!("--add-rich-rule={}", rule);
                if let Err(error) = util::run("firewall-cmd", &["--permanent", &arg]) {
                    return vec![error, t!("secops.admin_required")];
                }
            }
            let mut out = vec![format!("Applied firewalld rule: {}.", rules.join(" ; "))];
            if let Err(error) = util::run("firewall-cmd", &["--reload"]) {
                out.push(format!("firewall-cmd --reload failed: {}", error));
            }
            out
        }
        Some(LinuxBackend::Iptables) => {
            if spec.program.is_some() {
                return vec![
                    t!("secops.firewall_ufw_program"),
                    t!("secops.firewall_ufw_hint"),
                ];
            }
            let Some(rules) = iptables_rule_args(spec) else {
                return vec![t!("secops.firewall_ufw_hint")];
            };
            for args in &rules {
                let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
                if let Err(error) = util::run("iptables", &borrowed) {
                    return vec![error, t!("secops.admin_required")];
                }
            }
            vec![format!(
                "Applied iptables rule: iptables {}.",
                rules[0].join(" ")
            )]
        }
        Some(LinuxBackend::Nft) => {
            if spec.program.is_some() {
                return vec![
                    t!("secops.firewall_ufw_program"),
                    t!("secops.firewall_ufw_hint"),
                ];
            }
            let Some(rules) = nft_rule_args(spec) else {
                return vec![t!("secops.firewall_ufw_hint")];
            };
            nft_ensure_table();
            for args in &rules {
                let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
                if let Err(error) = util::run("nft", &borrowed) {
                    return vec![error, t!("secops.admin_required")];
                }
            }
            vec![format!(
                "Applied nftables rule: nft {}.",
                rules[0].join(" ")
            )]
        }
        None => vec![t!("secops.linux_ufw_missing")],
    }
}

/// ufw command line for `spec`; `None` when ufw cannot express it (a program
/// rule has no ufw equivalent).
fn ufw_rule_args(spec: &RuleSpec) -> Option<Vec<String>> {
    let action = if spec.allow { "allow" } else { "deny" };
    let outbound = spec.dir == "out";
    let mut args: Vec<String> = vec![action.to_string()];
    if outbound {
        args.push("out".to_string());
    }
    let port = if spec.port.is_empty() {
        None
    } else {
        Some(spec.port.replace('-', ":"))
    };
    let proto = if spec.proto == "any" {
        None
    } else {
        Some(spec.proto.as_str())
    };
    match (&spec.remote, &port) {
        (Some(remote), Some(port)) => {
            if outbound {
                // Outbound: the remote address is the destination.
                args.extend(["to".into(), remote.clone(), "port".into(), port.clone()]);
            } else {
                // Inbound: the remote address is the source.
                args.extend([
                    "from".into(),
                    remote.clone(),
                    "to".into(),
                    "any".into(),
                    "port".into(),
                    port.clone(),
                ]);
            }
            if let Some(proto) = proto {
                args.extend(["proto".into(), proto.to_string()]);
            }
        }
        (Some(remote), None) => {
            if outbound {
                args.extend(["to".into(), remote.clone()]);
            } else {
                args.extend(["from".into(), remote.clone()]);
            }
        }
        (None, Some(port)) => {
            let suffix = proto.map(|p| format!("/{}", p)).unwrap_or_default();
            args.push(format!("{}{}", port, suffix));
        }
        (None, None) => return None,
    }
    if let Some(ref desc) = spec.desc {
        args.extend(["comment".into(), desc.clone()]);
    }
    Some(args)
}

/// macOS: the application firewall rules are per program.
fn add_macos_program(spec: &RuleSpec) -> Vec<String> {
    let exe = "/usr/libexec/ApplicationFirewall/socketfilterfw";
    let Some(ref program) = spec.program else {
        return vec![t!("secops.not_supported")];
    };
    let mut out = match util::run(exe, &["--add", program]) {
        Ok(_) => Vec::new(),
        Err(error) => vec![error],
    };
    let verb = if spec.allow {
        "--unblockapp"
    } else {
        "--blockapp"
    };
    out.extend(run_result(
        exe,
        &[verb, program],
        &format!(
            "{} {} in the application firewall.",
            if spec.allow { "Allowed" } else { "Blocked" },
            program
        ),
    ));
    out
}

/// Block every connection from `remote` (inbound by default).
pub(super) fn block_address(remote: &str, dir: &str) -> Vec<String> {
    let spec = RuleSpec {
        remote: Some(remote.to_string()),
        allow: false,
        dir: dir.to_string(),
        ..RuleSpec::default()
    };
    add_spec(&spec)
}

/// Remove the address rule `block_address` created.
pub(super) fn unblock_address(remote: &str) -> Vec<String> {
    if cfg!(windows) {
        let spec = RuleSpec {
            remote: Some(remote.to_string()),
            ..RuleSpec::default()
        };
        delete_named(&spec.rule_name())
    } else if cfg!(target_os = "linux") {
        unblock_address_linux(remote)
    } else if cfg!(target_os = "macos") {
        vec![t!("secops.macos_rules")]
    } else {
        vec![t!("secops.not_supported")]
    }
}

fn unblock_address_linux(remote: &str) -> Vec<String> {
    match linux_backend() {
        Some(LinuxBackend::Ufw) => {
            let variants: [Vec<&str>; 4] = [
                vec!["delete", "deny", "from", remote],
                vec!["delete", "deny", "out", "to", remote],
                vec!["delete", "allow", "from", remote],
                vec!["delete", "allow", "out", "to", remote],
            ];
            let mut removed = false;
            let mut last_error = None;
            for args in variants {
                match util::run("ufw", &args) {
                    Ok(_) => removed = true,
                    Err(error) => last_error = Some(error),
                }
            }
            if removed {
                vec![format!("Removed ufw address rule for {}.", remote)]
            } else if let Some(error) = last_error {
                vec![error, t!("secops.admin_required")]
            } else {
                vec![t!("secops.firewall_linux_remove_hint")]
            }
        }
        Some(LinuxBackend::Firewalld) => {
            let inbound = RuleSpec {
                remote: Some(remote.to_string()),
                allow: false,
                dir: "in".to_string(),
                ..RuleSpec::default()
            };
            let outbound = RuleSpec {
                remote: Some(remote.to_string()),
                allow: false,
                dir: "out".to_string(),
                ..RuleSpec::default()
            };
            let mut removed = 0usize;
            let mut last_error = None;
            for spec in [&inbound, &outbound] {
                if let Some(rules) = firewalld_rich_rules(spec) {
                    for rule in rules {
                        let arg = format!("--remove-rich-rule={}", rule);
                        match util::run("firewall-cmd", &["--permanent", &arg]) {
                            Ok(_) => removed += 1,
                            Err(error) => last_error = Some(error),
                        }
                    }
                }
            }
            if removed > 0 {
                let mut out = vec![format!(
                    "Removed {} firewalld address rule(s) for {}.",
                    removed, remote
                )];
                if let Err(error) = util::run("firewall-cmd", &["--reload"]) {
                    out.push(format!("firewall-cmd --reload failed: {}", error));
                }
                out
            } else if let Some(error) = last_error {
                vec![error, t!("secops.admin_required")]
            } else {
                vec![format!("No matching firewalld address rule for {}.", remote)]
            }
        }
        Some(LinuxBackend::Iptables) => {
            let variants = address_block_variants(remote);
            let (removed, last_error) = delete_iptables_rules(&variants);
            if removed > 0 {
                vec![format!(
                    "Removed {} iptables address rule(s) for {}.",
                    removed, remote
                )]
            } else if let Some(error) = last_error {
                vec![error, t!("secops.admin_required")]
            } else {
                vec![format!("No matching iptables address rule for {}.", remote)]
            }
        }
        Some(LinuxBackend::Nft) => {
            let (removed, last_error) = nft_delete_address(remote);
            if removed > 0 {
                vec![format!(
                    "Removed {} nftables address rule(s) for {}.",
                    removed, remote
                )]
            } else if let Some(error) = last_error {
                vec![error, t!("secops.admin_required")]
            } else {
                vec![format!("No matching nftables address rule for {}.", remote)]
            }
        }
        None => vec![t!("secops.linux_ufw_missing")],
    }
}

/// Allow or block one program (macOS uses its own per-app firewall).
pub(super) fn program_rule(program: &str, allow: bool) -> Vec<String> {
    let spec = RuleSpec {
        program: Some(program.to_string()),
        allow,
        dir: "in".to_string(),
        ..RuleSpec::default()
    };
    add_spec(&spec)
}

/// Delete a rule by name (Windows), by the ufw spec it would have created,
/// or the application-firewall entry on macOS.
fn delete_named(name: &str) -> Vec<String> {
    if cfg!(windows) {
        run_result(
            "netsh",
            &["advfirewall", "firewall", "delete", "rule", &format!("name={}", name)],
            &format!("Removed rule '{}'.", name),
        )
    } else if cfg!(target_os = "linux") {
        vec![t!("secops.firewall_linux_remove_hint")]
    } else if cfg!(target_os = "macos") {
        vec![t!("secops.macos_rules")]
    } else {
        vec![t!("secops.not_supported")]
    }
}

/// Turn dropped-connection logging on or off.
pub(super) fn set_logging(on: bool) -> Vec<String> {
    let state = if on { "enable" } else { "disable" };
    let message = if on {
        "Dropped-connection logging enabled."
    } else {
        "Dropped-connection logging disabled."
    };
    if cfg!(windows) {
        run_result(
            "netsh",
            &[
                "advfirewall",
                "set",
                "allprofiles",
                "logging",
                "droppedconnections",
                state,
            ],
            message,
        )
    } else if cfg!(target_os = "linux") {
        match linux_backend() {
            Some(LinuxBackend::Ufw) => {
                run_result("ufw", &["logging", if on { "on" } else { "off" }], message)
            }
            Some(LinuxBackend::Firewalld) => {
                let flag = format!("--set-log-denied={}", if on { "all" } else { "off" });
                match util::run("firewall-cmd", &[&flag]) {
                    Ok(_) => {
                        let _ = util::run("firewall-cmd", &["--runtime-to-permanent"]);
                        vec![message.to_string()]
                    }
                    Err(error) => vec![error, t!("secops.admin_required")],
                }
            }
            Some(_) => vec![t!("secops.firewall_linux_service_unavailable")],
            None => vec![t!("secops.linux_ufw_missing")],
        }
    } else if cfg!(target_os = "macos") {
        run_result(
            "/usr/libexec/ApplicationFirewall/socketfilterfw",
            &["--setloggingmode", if on { "on" } else { "off" }],
            message,
        )
    } else {
        vec![t!("secops.not_supported")]
    }
}

/// Turn one Windows profile on or off (`domain`, `private`, `public`).
pub(super) fn set_profile_enabled(profile: &str, on: bool) -> Vec<String> {
    let profile = match profile.to_ascii_lowercase().as_str() {
        "domain" => "domainprofile",
        "private" => "privateprofile",
        "public" => "publicprofile",
        other => return vec![t!("secops.firewall_profile_usage", other)],
    };
    if cfg!(windows) {
        run_result(
            "netsh",
            &[
                "advfirewall",
                "set",
                profile,
                "state",
                if on { "on" } else { "off" },
            ],
            &format!(
                "{} profile firewall {}.",
                profile.trim_end_matches("profile"),
                if on { "enabled" } else { "disabled" }
            ),
        )
    } else if cfg!(target_os = "linux") {
        vec![t!("secops.firewall_no_profiles")]
    } else if cfg!(target_os = "macos") {
        vec![t!("secops.firewall_no_profiles")]
    } else {
        vec![t!("secops.not_supported")]
    }
}

/// Reset every firewall rule to the platform default.
pub(super) fn reset() -> Vec<String> {
    if cfg!(windows) {
        run_result(
            "netsh",
            &["advfirewall", "reset"],
            "Firewall reset to the default policy.",
        )
    } else if cfg!(target_os = "linux") {
        match linux_backend() {
            Some(LinuxBackend::Ufw) => run_result(
                "ufw",
                &["--force", "reset"],
                "Firewall reset to the default policy.",
            ),
            Some(LinuxBackend::Firewalld) => {
                let mut removed = 0usize;
                let mut last_error = None;
                if let Ok(list) =
                    util::run("firewall-cmd", &["--permanent", "--list-rich-rules"])
                {
                    for rule in list.lines().map(str::trim).filter(|line| !line.is_empty()) {
                        let arg = format!("--remove-rich-rule={}", rule);
                        match util::run("firewall-cmd", &["--permanent", &arg]) {
                            Ok(_) => removed += 1,
                            Err(error) => last_error = Some(error),
                        }
                    }
                }
                if let Ok(list) = util::run("firewall-cmd", &["--permanent", "--list-ports"]) {
                    for port in list.split_whitespace() {
                        let arg = format!("--remove-port={}", port);
                        match util::run("firewall-cmd", &["--permanent", &arg]) {
                            Ok(_) => removed += 1,
                            Err(error) => last_error = Some(error),
                        }
                    }
                }
                let mut out = vec![format!(
                    "Firewall reset to the default policy ({} rule(s) removed).",
                    removed
                )];
                if let Err(error) = util::run("firewall-cmd", &["--reload"]) {
                    out.push(format!("firewall-cmd --reload failed: {}", error));
                } else if removed == 0 && last_error.is_some() {
                    out.push(t!("secops.admin_required"));
                }
                out
            }
            Some(LinuxBackend::Iptables) => match util::run("iptables", &["-F"]) {
                Ok(_) => vec![format!(
                    "Firewall reset to the default policy (iptables filter rules flushed)."
                )],
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            Some(LinuxBackend::Nft) => {
                let mut removed = 0usize;
                let mut last_error = None;
                for chain in ["input", "output"] {
                    match util::run("nft", &["flush", "chain", "inet", "secops", chain]) {
                        Ok(_) => removed += 1,
                        Err(error) => last_error = Some(error),
                    }
                }
                if removed > 0 {
                    vec![format!(
                        "Firewall reset to the default policy (nftables secops chains flushed)."
                    )]
                } else if let Some(error) = last_error {
                    vec![error, t!("secops.admin_required")]
                } else {
                    vec!["No nftables secops chains to reset.".to_string()]
                }
            }
            None => vec![t!("secops.linux_ufw_missing")],
        }
    } else {
        vec![t!("secops.not_supported"), t!("secops.macos_rules")]
    }
}

/// Write the rule set to `path` (Windows only: netsh export/import).
pub(super) fn export(path: &str) -> Vec<String> {
    if cfg!(windows) {
        run_result(
            "netsh",
            &["advfirewall", "export", path],
            &format!("Firewall policy exported to {}.", path),
        )
    } else if cfg!(target_os = "linux") {
        let export = match linux_backend() {
            Some(LinuxBackend::Ufw) => Some(("ufw", vec!["status", "numbered"])),
            Some(LinuxBackend::Firewalld) => Some(("firewall-cmd", vec!["--list-all-zones"])),
            Some(LinuxBackend::Nft) => Some(("nft", vec!["list", "ruleset"])),
            Some(LinuxBackend::Iptables) => Some(("iptables", vec!["-S"])),
            None => None,
        };
        match export {
            Some((exe, args)) => match util::run(exe, &args) {
                Ok(text) => match std::fs::write(path, text) {
                    Ok(()) => vec![format!("{} rules written to {}.", exe, path)],
                    Err(error) => vec![format!("cannot write {}: {}", path, error)],
                },
                Err(error) => vec![error, t!("secops.admin_required")],
            },
            None => vec![t!("secops.linux_ufw_missing")],
        }
    } else {
        vec![t!("secops.not_supported")]
    }
}

/// Read a rule set back from `path`.
pub(super) fn import(path: &str) -> Vec<String> {
    if cfg!(windows) {
        run_result(
            "netsh",
            &["advfirewall", "import", path],
            &format!("Firewall policy imported from {}.", path),
        )
    } else if cfg!(target_os = "linux") {
        match linux_backend() {
            // The exported listing cannot be restored directly; say so
            // instead of pretending the file was applied.
            Some(_) => vec![t!("secops.firewall_linux_import_hint")],
            None => vec![t!("secops.linux_ufw_missing")],
        }
    } else {
        vec![t!("secops.not_supported")]
    }
}

fn run_result(exe: &str, args: &[&str], ok_message: &str) -> Vec<String> {
    match util::run(exe, args) {
        Ok(text) => {
            let mut out = vec![ok_message.to_string()];
            if !text.trim().is_empty() {
                out.extend(util::lines(&text, 6));
            }
            out
        }
        Err(error) => vec![error, t!("secops.admin_required")],
    }
}

fn parse_windows_state(text: &str) -> Vec<String> {
    let mut profile = String::new();
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_suffix(" Profile Settings:") {
            profile = name.to_string();
        } else if let Some(rest) = line.strip_prefix("State") {
            let value = rest.trim();
            if !value.is_empty() {
                let name = if profile.is_empty() {
                    "Firewall"
                } else {
                    profile.as_str()
                };
                out.push(format!("{} profile: {}", name, value));
            }
        }
    }
    if out.is_empty() {
        out.extend(util::lines(text, 10));
    }
    out
}

fn parse_windows_policy(text: &str) -> Vec<String> {
    let mut profile = String::new();
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_suffix(" Profile Settings:") {
            profile = name.to_string();
        } else if let Some(rest) = line.strip_prefix("Firewall Policy") {
            let value = rest.trim();
            if !value.is_empty() {
                let name = if profile.is_empty() {
                    "Firewall"
                } else {
                    profile.as_str()
                };
                out.push(format!("{} policy: {}", name, value));
            }
        }
    }
    out
}

/// Compact view of `netsh advfirewall firewall show rule`: enabled inbound
/// rules only, one line each.
fn parse_windows_rules(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut name = String::new();
    let mut enabled = String::new();
    let mut action = String::new();
    let mut protocol = String::new();
    let mut port = String::new();

    for line in text.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("Rule Name:") {
            push_rule(
                &mut out,
                &name,
                &enabled,
                &action,
                &protocol,
                &port,
            );
            name = value.trim().to_string();
            enabled.clear();
            action.clear();
            protocol.clear();
            port.clear();
        } else if let Some(value) = line.strip_prefix("Enabled:") {
            enabled = value.trim().to_string();
        } else if let Some(value) = line.strip_prefix("Action:") {
            action = value.trim().to_string();
        } else if let Some(value) = line.strip_prefix("Protocol:") {
            protocol = value.trim().to_string();
        } else if let Some(value) = line.strip_prefix("LocalPort:") {
            port = value.trim().to_string();
        }
    }
    push_rule(&mut out, &name, &enabled, &action, &protocol, &port);
    out
}

fn push_rule(
    out: &mut Vec<String>,
    name: &str,
    enabled: &str,
    action: &str,
    protocol: &str,
    port: &str,
) {
    if name.is_empty() || !enabled.eq_ignore_ascii_case("yes") {
        return;
    }
    out.push(format!(
        "{} -> {} {}/{}",
        name,
        action,
        protocol,
        if port.is_empty() { "any" } else { port }
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_state_is_grouped_by_profile() {
        let text = "\
Domain Profile Settings:
----------------------------------------------------------------------
State                                 ON
Firewall Policy                       BlockInbound,AllowOutbound

Private Profile Settings:
----------------------------------------------------------------------
State                                 OFF
";
        let out = parse_windows_state(text);
        assert_eq!(out, vec!["Domain profile: ON", "Private profile: OFF"]);
        let policy = parse_windows_policy(text);
        assert_eq!(policy, vec!["Domain policy: BlockInbound,AllowOutbound"]);
    }

    #[test]
    fn windows_rules_keep_enabled_rules_only() {
        let text = "\
Rule Name:                            Web
----------------------------------------------------------------------
Enabled:                              Yes
Direction:                            In
Protocol:                             TCP
LocalPort:                            8080
Action:                               Allow

Rule Name:                            Old
----------------------------------------------------------------------
Enabled:                              No
Direction:                            In
Protocol:                             TCP
LocalPort:                            9000
Action:                               Block
";
        let rules = parse_windows_rules(text);
        assert_eq!(rules, vec!["Web -> Allow TCP/8080"]);
    }

    #[test]
    fn ubuntu_prefers_ufw_and_other_distros_prefer_firewalld() {
        let ubuntu = "NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\n";
        let mint = "NAME=\"Linux Mint\"\nID=linuxmint\nID_LIKE=ubuntu debian\n";
        let fedora = "NAME=\"Fedora Linux\"\nID=fedora\n";
        let rocky = "NAME=\"Rocky Linux\"\nID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\n";

        assert!(is_ubuntu_release(ubuntu));
        assert!(is_ubuntu_release(mint));
        assert!(!is_ubuntu_release(fedora));
        assert!(!is_ubuntu_release(rocky));

        assert_eq!(preferred_backends(ubuntu)[0], LinuxBackend::Ufw);
        assert_eq!(preferred_backends(fedora)[0], LinuxBackend::Firewalld);
        assert_eq!(preferred_backends(rocky)[0], LinuxBackend::Firewalld);

        // Both tools installed: Ubuntu picks ufw, other distros pick firewalld.
        assert_eq!(
            select_backend(ubuntu, |tool| tool == "ufw" || tool == "firewall-cmd"),
            Some(LinuxBackend::Ufw)
        );
        assert_eq!(
            select_backend(fedora, |tool| tool == "ufw" || tool == "firewall-cmd"),
            Some(LinuxBackend::Firewalld)
        );
        // Missing preferred tool falls back to the next installed one.
        assert_eq!(
            select_backend(fedora, |tool| tool == "ufw"),
            Some(LinuxBackend::Ufw)
        );
        assert_eq!(
            select_backend(ubuntu, |tool| tool == "firewall-cmd"),
            Some(LinuxBackend::Firewalld)
        );
        assert_eq!(select_backend(fedora, |_| false), None);
    }

    #[test]
    fn nftables_and_iptables_argument_builders_cover_ports_and_addresses() {
        let spec = RuleSpec::port("8080", "any", true);
        let ipt = iptables_rule_args(&spec).expect("iptables rules");
        assert_eq!(ipt.len(), 2, "protocol any creates tcp and udp rules");
        assert_eq!(
            ipt[0],
            vec![
                "-I", "INPUT", "-p", "tcp", "--dport", "8080", "-j", "ACCEPT"
            ]
        );
        let nft = nft_rule_args(&spec).expect("nft rules");
        assert_eq!(nft.len(), 2);
        assert_eq!(
            nft[1],
            vec![
                "add", "rule", "inet", "secops", "input", "udp", "dport", "8080", "accept"
            ]
        );

        let out_range = RuleSpec {
            port: "8000-8100".into(),
            proto: "tcp".into(),
            allow: false,
            dir: "out".into(),
            remote: Some("10.0.0.5".into()),
            ..RuleSpec::default()
        };
        let ipt = iptables_rule_args(&out_range).expect("iptables rule");
        assert_eq!(
            ipt[0],
            vec![
                "-I", "OUTPUT", "-p", "tcp", "-d", "10.0.0.5", "--dport", "8000:8100", "-j",
                "DROP"
            ]
        );
        let nft = nft_rule_args(&out_range).expect("nft rule");
        assert_eq!(
            nft[0],
            vec![
                "add", "rule", "inet", "secops", "output", "ip", "daddr", "10.0.0.5", "tcp",
                "dport", "8000-8100", "drop"
            ]
        );

        let blocked = RuleSpec {
            remote: Some("10.0.0.5".into()),
            allow: false,
            dir: "in".into(),
            ..RuleSpec::default()
        };
        assert_eq!(
            nft_rule_args(&blocked).unwrap()[0],
            vec![
                "add", "rule", "inet", "secops", "input", "ip", "saddr", "10.0.0.5", "drop"
            ]
        );
        assert_eq!(
            iptables_rule_args(&blocked).unwrap()[0],
            vec!["-I", "INPUT", "-s", "10.0.0.5", "-j", "DROP"]
        );
    }

    #[test]
    fn ufw_builder_uses_from_for_inbound_and_to_for_outbound() {
        let inbound = RuleSpec::port("8080", "tcp", true);
        assert_eq!(
            ufw_rule_args(&inbound).unwrap(),
            vec!["allow", "8080/tcp"]
        );

        let inbound_any = RuleSpec::port("8080", "any", true);
        assert_eq!(ufw_rule_args(&inbound_any).unwrap(), vec!["allow", "8080"]);

        let inbound_remote = RuleSpec {
            port: "8080".into(),
            proto: "tcp".into(),
            allow: false,
            dir: "in".into(),
            remote: Some("10.0.0.5".into()),
            ..RuleSpec::default()
        };
        assert_eq!(
            ufw_rule_args(&inbound_remote).unwrap(),
            vec![
                "deny", "from", "10.0.0.5", "to", "any", "port", "8080", "proto", "tcp"
            ]
        );

        let outbound_remote = RuleSpec {
            port: "8000-8100".into(),
            proto: "tcp".into(),
            allow: false,
            dir: "out".into(),
            remote: Some("10.0.0.5".into()),
            ..RuleSpec::default()
        };
        assert_eq!(
            ufw_rule_args(&outbound_remote).unwrap(),
            vec!["deny", "out", "to", "10.0.0.5", "port", "8000:8100", "proto", "tcp"]
        );

        let outbound_address = RuleSpec {
            remote: Some("10.0.0.5".into()),
            allow: false,
            dir: "out".into(),
            ..RuleSpec::default()
        };
        assert_eq!(
            ufw_rule_args(&outbound_address).unwrap(),
            vec!["deny", "out", "to", "10.0.0.5"]
        );
    }
}
