//! User and privilege audit: who is running secops, which accounts hold
//! administrator/root rights, and which groups grant them.

use super::{util, Section};
use crate::t;

pub(super) fn sections() -> Vec<Section> {
    let mut lines = Vec::new();
    lines.push(format!("Current user ....... : {}", util::current_user()));
    lines.push(format!(
        "Privilege .......... : {}",
        if util::is_elevated() {
            "elevated (admin/root)"
        } else {
            "standard user"
        }
    ));

    if cfg!(windows) {
        match util::run("net", &["localgroup", "administrators"]) {
            Ok(text) => {
                let members = parse_windows_group(&text);
                lines.push(format!(
                    "Local administrators : {}",
                    if members.is_empty() {
                        "(none reported)".to_string()
                    } else {
                        members.join(", ")
                    }
                ));
            }
            Err(error) => lines.push(format!("Local administrators : {}", error)),
        }
    } else {
        let passwd = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
        let roots = parse_passwd_uid0(&passwd);
        lines.push(format!(
            "UID 0 accounts ..... : {}",
            if roots.is_empty() {
                "none".to_string()
            } else {
                roots.join(", ")
            }
        ));
        if roots.iter().any(|name| name != "root") {
            lines.push("WARNING ............ : a UID 0 account other than root exists".to_string());
        }

        let groups = std::fs::read_to_string("/etc/group").unwrap_or_default();
        let mut privileged = parse_group_members(&groups, &["sudo", "wheel", "admin"]);
        if privileged.is_empty() && cfg!(target_os = "macos") {
            if let Ok(text) = util::run("dscl", &[".", "-read", "/Groups/admin", "GroupMembership"])
            {
                let members = parse_dscl_members(&text);
                if !members.is_empty() {
                    privileged.push(("admin".to_string(), members));
                }
            }
        }
        for (name, members) in privileged {
            lines.push(format!(
                "{} group ......... : {}",
                name,
                if members.is_empty() {
                    "(no extra members)".to_string()
                } else {
                    members.join(", ")
                }
            ));
        }
    }

    lines.push(String::new());
    lines.push(t!("secops.admin_hint_users"));
    vec![Section::new("User & Privilege Audit", lines)]
}

/// Names of accounts with UID 0.
pub(super) fn parse_passwd_uid0(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(':').collect();
            (fields.len() >= 3 && fields[2] == "0").then(|| fields[0].to_string())
        })
        .collect()
}

/// Members of the named groups (`/etc/group` format).
pub(super) fn parse_group_members(
    text: &str,
    names: &[&str],
) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() < 4 {
            continue;
        }
        if !names.iter().any(|name| name.eq_ignore_ascii_case(fields[0])) {
            continue;
        }
        let members: Vec<String> = fields[3]
            .split(',')
            .map(str::trim)
            .filter(|member| !member.is_empty())
            .map(str::to_string)
            .collect();
        out.push((fields[0].to_string(), members));
    }
    out
}

/// macOS `dscl . -read /Groups/admin GroupMembership: alice bob`.
pub(super) fn parse_dscl_members(text: &str) -> Vec<String> {
    text.lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("GroupMembership:")
                .map(|rest| rest.split_whitespace().map(str::to_string).collect())
        })
        .unwrap_or_default()
}

/// `net localgroup administrators` member list (between the dashes and the
/// closing "The command completed successfully.").
pub(super) fn parse_windows_group(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_list = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("---") {
            in_list = true;
            continue;
        }
        if !in_list || line.is_empty() {
            continue;
        }
        if line.to_ascii_lowercase().starts_with("the command completed") {
            continue;
        }
        out.push(line.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwd_uid_zero_accounts_are_listed() {
        let text = "\
root:x:0:0:root:/root:/bin/bash
user:x:1000:1000:User:/home/user:/bin/bash
toor:x:0:0:toor:/root:/bin/sh
";
        assert_eq!(
            parse_passwd_uid0(text),
            vec!["root".to_string(), "toor".to_string()]
        );
    }

    #[test]
    fn group_members_respect_the_requested_group_names() {
        let text = "\
sudo:x:27:alice,bob
users:x:100:alice
wheel:x:10:
";
        let groups = parse_group_members(text, &["sudo", "wheel"]);
        assert_eq!(groups.len(), 2);
        assert_eq!(
            groups[0].1,
            vec!["alice".to_string(), "bob".to_string()]
        );
        assert!(groups[1].1.is_empty());
    }

    #[test]
    fn dscl_members_are_split_on_space() {
        assert_eq!(
            parse_dscl_members("GroupMembership: alice bob\n"),
            vec!["alice".to_string(), "bob".to_string()]
        );
    }

    #[test]
    fn windows_group_skips_headers_and_footer() {
        let text = "\
Alias name     administrators
Comment        Administrators have complete access

Members

-------------------------------------------------------------------------------
Administrator
alice
The command completed successfully.
";
        assert_eq!(
            parse_windows_group(text),
            vec!["Administrator".to_string(), "alice".to_string()]
        );
    }
}
