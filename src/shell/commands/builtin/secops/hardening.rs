//! Secure OS hardening checks (the `seos` item): defender, UAC, Secure Boot,
//! SELinux/AppArmor, SSH root login, FileVault, SIP and the firewall state.
//! Every check is read-only.

use super::{firewall, util, Section};
use crate::t;

type Check = (&'static str, String, Option<bool>);

pub(super) fn sections() -> Vec<Section> {
    let mut lines = Vec::new();
    for (label, value, good) in checks() {
        let mark = match good {
            Some(true) => "[ok]",
            Some(false) => "[!]",
            None => "[?]",
        };
        lines.push(format!("{:<4} {:<22} : {}", mark, label, value));
    }
    if lines.is_empty() {
        lines.push(t!("secops.not_supported"));
    }
    lines.push(String::new());
    lines.push("[ok] good   [!] needs attention   [?] unknown or unavailable".to_string());
    vec![Section::new("Secure OS Hardening (SEOS)", lines)]
}

fn checks() -> Vec<Check> {
    if cfg!(windows) {
        windows_checks()
    } else if cfg!(target_os = "linux") {
        linux_checks()
    } else if cfg!(target_os = "macos") {
        macos_checks()
    } else {
        Vec::new()
    }
}

fn windows_checks() -> Vec<Check> {
    let mut out = Vec::new();

    let defender = "Get-MpComputerStatus | ForEach-Object { \"$($_.AntivirusEnabled)|$($_.RealTimeProtectionEnabled)\" }";
    match util::run(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", defender],
    ) {
        Ok(text) => {
            let mut parts = text.trim().split('|');
            let antivirus = parts.next().map_or(false, |value| value.eq_ignore_ascii_case("true"));
            let realtime = parts.next().map_or(false, |value| value.eq_ignore_ascii_case("true"));
            out.push((
                "Defender antivirus",
                if antivirus {
                    "enabled".to_string()
                } else {
                    "disabled".to_string()
                },
                Some(antivirus),
            ));
            out.push((
                "Defender real-time",
                if realtime {
                    "enabled".to_string()
                } else {
                    "disabled".to_string()
                },
                Some(realtime),
            ));
        }
        Err(_) => match util::run("sc", &["query", "WinDefend"]) {
            Ok(text) if text.contains("RUNNING") => out.push((
                "Defender service",
                "running (status unavailable)".to_string(),
                None,
            )),
            Ok(_) => out.push(("Defender service", "not running".to_string(), Some(false))),
            Err(error) => out.push(("Defender", error, None)),
        },
    }

    match util::run(
        "reg",
        &[
            "query",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
            "/v",
            "EnableLUA",
        ],
    ) {
        Ok(text) => {
            let value = parse_reg_dword(&text, "EnableLUA");
            out.push((
                "UAC",
                match value {
                    Some(0) => "disabled".to_string(),
                    Some(_) => "enabled".to_string(),
                    None => "unknown".to_string(),
                },
                value.map(|value| value != 0),
            ));
        }
        Err(error) => out.push(("UAC", error, None)),
    }

    match util::run(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "try { Confirm-SecureBootUEFI } catch { 'unavailable' }",
        ],
    ) {
        Ok(text) => {
            let value = text.trim().to_string();
            let good = if value.eq_ignore_ascii_case("true") {
                Some(true)
            } else if value.eq_ignore_ascii_case("false") {
                Some(false)
            } else {
                None
            };
            out.push(("Secure Boot", value, good));
        }
        Err(error) => out.push(("Secure Boot", error, None)),
    }

    match util::run(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-SmbServerConfiguration).EnableSMB1Protocol",
        ],
    ) {
        Ok(text) => {
            let enabled = text.trim().eq_ignore_ascii_case("true");
            out.push((
                "SMBv1",
                if enabled {
                    "enabled".to_string()
                } else {
                    "disabled".to_string()
                },
                Some(!enabled),
            ));
        }
        Err(error) => out.push(("SMBv1", error, None)),
    }

    out.push((
        "Firewall",
        firewall::status_lines()
            .first()
            .cloned()
            .unwrap_or_else(|| "unknown".to_string()),
        None,
    ));

    out
}

fn linux_checks() -> Vec<Check> {
    let mut out = Vec::new();

    let selinux = std::fs::read_to_string("/sys/fs/selinux/enforce")
        .ok()
        .map(|value| value.trim().to_string())
        .or_else(|| {
            util::run("getenforce", &[])
                .ok()
                .map(|value| value.trim().to_string())
        });
    match selinux {
        Some(value) => {
            let enforcing = value == "1" || value.eq_ignore_ascii_case("enforcing");
            out.push((
                "SELinux",
                if enforcing {
                    "enforcing".to_string()
                } else {
                    value
                },
                Some(enforcing),
            ));
        }
        None => out.push(("SELinux", "not available".to_string(), None)),
    }

    match std::fs::read_to_string("/sys/module/apparmor/parameters/enabled") {
        Ok(value) => {
            let enabled = value.trim().eq_ignore_ascii_case("y");
            out.push((
                "AppArmor",
                if enabled {
                    "enabled".to_string()
                } else {
                    "disabled".to_string()
                },
                Some(enabled),
            ));
        }
        Err(_) => out.push(("AppArmor", "not available".to_string(), None)),
    }

    let sshd = std::fs::read_to_string("/etc/ssh/sshd_config").unwrap_or_default();
    match parse_sshd_permit_root(&sshd) {
        Some(value) => {
            let good = value.eq_ignore_ascii_case("no")
                || value.eq_ignore_ascii_case("prohibit-password");
            out.push(("SSH root login", value, Some(good)));
        }
        None => out.push((
            "SSH root login",
            "default (no PermitRootLogin line)".to_string(),
            None,
        )),
    }

    out.push((
        "Firewall",
        firewall::status_lines()
            .first()
            .cloned()
            .unwrap_or_else(|| "unknown".to_string()),
        None,
    ));

    out
}

fn macos_checks() -> Vec<Check> {
    let mut out = Vec::new();

    match util::run("csrutil", &["status"]) {
        Ok(text) => {
            let enabled = text.to_ascii_lowercase().contains("enabled");
            out.push(("System Integrity (SIP)", text.trim().to_string(), Some(enabled)));
        }
        Err(error) => out.push(("System Integrity (SIP)", error, None)),
    }

    match util::run("fdesetup", &["status"]) {
        Ok(text) => {
            let enabled = text.to_ascii_lowercase().contains("on");
            out.push(("FileVault", text.trim().to_string(), Some(enabled)));
        }
        Err(error) => out.push(("FileVault", error, None)),
    }

    match util::run("spctl", &["--status"]) {
        Ok(text) => {
            let enabled = text.to_ascii_lowercase().contains("enabled");
            out.push(("Gatekeeper", text.trim().to_string(), Some(enabled)));
        }
        Err(error) => out.push(("Gatekeeper", error, None)),
    }

    out.push((
        "Firewall",
        firewall::status_lines()
            .first()
            .cloned()
            .unwrap_or_else(|| "unknown".to_string()),
        None,
    ));

    out
}

/// Last `EnableLUA` value from `reg query` output (`REG_DWORD    0x1`).
fn parse_reg_dword(text: &str, name: &str) -> Option<u32> {
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with(name) {
            continue;
        }
        let raw = line.split_whitespace().last()?;
        let hex = raw.trim_start_matches("0x").trim_start_matches("0X");
        if let Ok(value) = u32::from_str_radix(hex, 16) {
            return Some(value);
        }
        if let Ok(value) = raw.parse::<u32>() {
            return Some(value);
        }
    }
    None
}

/// Last `PermitRootLogin` directive in `sshd_config`.
fn parse_sshd_permit_root(text: &str) -> Option<String> {
    let mut value = None;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        if parts
            .next()
            .map(|key| key.eq_ignore_ascii_case("PermitRootLogin"))
            .unwrap_or(false)
        {
            if let Some(setting) = parts.next() {
                value = Some(setting.to_string());
            }
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reg_dword_is_read_as_hex() {
        let text = "\
HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System
    EnableLUA    REG_DWORD    0x1
";
        assert_eq!(parse_reg_dword(text, "EnableLUA"), Some(1));
    }

    #[test]
    fn sshd_permit_root_uses_the_last_directive() {
        let text = "\
#PermitRootLogin yes
PermitRootLogin prohibit-password
PermitRootLogin no
";
        assert_eq!(parse_sshd_permit_root(text).as_deref(), Some("no"));
        assert_eq!(parse_sshd_permit_root("Port 22\n"), None);
    }
}
