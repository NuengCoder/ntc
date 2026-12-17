//! Linux account backend built on shadow-utils (`useradd`, `chpasswd`,
//! `usermod`, `userdel`) plus the system databases in `/etc`.

use super::{AccountRow, BackendKind, UserBackend};
use crate::shell::commands::builtin::user::store::{self, UserError};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::process::{Command, Output, Stdio};

pub(crate) struct UnixBackend;

impl UserBackend for UnixBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Os
    }

    fn list(&self, all: bool) -> Result<Vec<AccountRow>, UserError> {
        let passwd = std::fs::read_to_string("/etc/passwd")
            .map_err(|e| UserError::Backend(format!("/etc/passwd: {e}")))?;
        let shadow = read_shadow();
        let admins = admin_members();
        let logins = last_logins();

        let mut rows = Vec::new();
        for line in passwd.lines() {
            let fields: Vec<&str> = line.split(':').collect();
            if fields.len() < 7 {
                continue;
            }
            let name = fields[0];
            let Ok(uid) = fields[2].parse::<u32>() else {
                continue;
            };
            let gid = fields[3].parse::<u32>().unwrap_or(u32::MAX);
            if name.is_empty()
                || name == "nobody"
                || name.ends_with('$')
                || (!all && uid != 0 && uid < 1000)
            {
                continue;
            }
            let locked = shadow
                .as_ref()
                .and_then(|map| map.get(name))
                .map(|hash| hash.starts_with('!') || hash.starts_with('*'))
                .unwrap_or(false);
            rows.push(AccountRow {
                name: name.to_string(),
                uid: uid.to_string(),
                last_login: logins.get(name).cloned(),
                admin: admins.contains(name) || admins.contains(&format!("gid:{gid}")),
                locked,
                home: Some(fields[5].to_string()).filter(|home| !home.is_empty()),
            });
        }
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(rows)
    }

    fn exists(&self, name: &str) -> Result<bool, UserError> {
        Ok(id_uid(name).is_some())
    }

    fn create(&self, name: &str, password: Option<&str>) -> Result<(), UserError> {
        if !valid_name(name) {
            return Err(UserError::InvalidName);
        }
        if let Some(password) = password {
            if !store::valid_password(password) {
                return Err(UserError::InvalidPassword);
            }
        }
        if self.exists(name)? {
            return Err(UserError::Exists);
        }
        let shell = preferred_shell();
        let output = run("useradd", &["--create-home", "--shell", &shell, name])?;
        ensure_success(output)?;

        // Without a password `useradd` leaves `!` in /etc/shadow, so the
        // account stays locked until a password is set.
        let Some(password) = password else {
            return Ok(());
        };
        match set_password(name, password) {
            Ok(()) => Ok(()),
            Err(error) => {
                // Do not leave a half-created account behind.
                let _ = run("userdel", &["--remove", name]);
                Err(error)
            }
        }
    }

    fn delete(&self, name: &str, purge_home: bool) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        let mut args = Vec::new();
        if purge_home {
            args.push("--remove");
        }
        args.push(name);
        ensure_success(run("userdel", &args)?)
    }

    fn set_locked(&self, name: &str, locked: bool) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        // `usermod -U` on an account that never had a password would leave an
        // empty password field, which means "log in without a password".
        if !locked && last_password_state(name) == Some(PasswordState::NoPassword) {
            return Err(UserError::NoPassword);
        }
        let flag = if locked { "--lock" } else { "--unlock" };
        ensure_success(run("usermod", &[flag, name])?)
    }

    fn set_admin(&self, name: &str, on: bool) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        let group = admin_group().ok_or_else(|| {
            UserError::Unsupported("neither the 'sudo' nor the 'wheel' group exists".into())
        })?;
        if on {
            ensure_success(run("usermod", &["--append", "--groups", &group, name])?)
        } else if group_members(&group).contains(name) {
            ensure_success(run("gpasswd", &["--delete", name, &group])?)
        } else {
            Ok(())
        }
    }

    fn login(&self, name: &str, password: &str) -> Result<(), UserError> {
        self.can_verify(name)?;
        match last_password_state(name) {
            Some(PasswordState::NoPassword) => return Err(UserError::NoPassword),
            Some(PasswordState::Locked) => return Err(UserError::Locked),
            _ => {}
        }
        #[cfg(all(feature = "os-login", not(target_env = "ohos")))]
        {
            super::pam_login::verify(name, password)
        }
        #[cfg(not(all(feature = "os-login", not(target_env = "ohos"))))]
        {
            let _ = password;
            Err(UserError::Unsupported(
                "password verification needs a build with the 'os-login' feature".into(),
            ))
        }
    }

    /// PAM can only check the calling account's own password without root:
    /// the setuid `unix_chkpwd` helper it relies on refuses every other user.
    fn can_verify(&self, name: &str) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        if !is_root() && current_user().as_deref() != Some(name) {
            return Err(UserError::NeedsRoot);
        }
        Ok(())
    }
}

/// What `/etc/shadow` says about an account's password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PasswordState {
    /// A usable password hash is stored.
    Set,
    /// Locked with `usermod -L`: the stored hash is prefixed with `!`.
    Locked,
    /// `!`, `!!`, `*` or an empty field: no password was ever set.
    NoPassword,
}

fn password_state(hash: &str) -> PasswordState {
    if hash.is_empty() || hash.chars().all(|c| c == '!') || hash.starts_with('*') {
        PasswordState::NoPassword
    } else if hash.starts_with('!') {
        PasswordState::Locked
    } else {
        PasswordState::Set
    }
}

/// Password hash stored for `name`, when ntc may read `/etc/shadow`.
fn last_password_state(name: &str) -> Option<PasswordState> {
    read_shadow()
        .and_then(|shadow| shadow.get(name).cloned())
        .map(|hash| password_state(&hash))
}

/// True when ntc runs with superuser rights.
fn is_root() -> bool {
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    unsafe { libc::geteuid() == 0 }
}

/// Name of the account running ntc, from the passwd database.
fn current_user() -> Option<String> {
    // SAFETY: `getpwuid` returns a pointer into storage owned by libc; the name
    // is copied out immediately and the pointer is never freed here.
    unsafe {
        let entry = libc::getpwuid(libc::getuid());
        if entry.is_null() || (*entry).pw_name.is_null() {
            return None;
        }
        std::ffi::CStr::from_ptr((*entry).pw_name)
            .to_str()
            .ok()
            .map(str::to_string)
    }
}

/// True for names `useradd` accepts: ASCII lower-case, digits, `_` and `-`,
/// starting with a letter or `_`, at most 32 characters.
pub(crate) fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() || first == '_' => {}
        _ => return false,
    }
    name.len() <= 32
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn id_uid(name: &str) -> Option<u32> {
    let output = Command::new("id").arg("-u").arg(name).output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout).trim().parse().ok()
}

fn preferred_shell() -> String {
    let candidate = std::env::var("SHELL").unwrap_or_default();
    if candidate.starts_with('/') && std::path::Path::new(&candidate).is_file() {
        return candidate;
    }
    for shell in ["/bin/bash", "/bin/sh"] {
        if std::path::Path::new(shell).is_file() {
            return shell.to_string();
        }
    }
    "/bin/sh".to_string()
}

fn set_password(name: &str, password: &str) -> Result<(), UserError> {
    let mut child = Command::new("chpasswd")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| tool_error("chpasswd", error))?;
    let line = format!("{name}:{password}\n");
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(line.as_bytes())
            .map_err(|error| UserError::Backend(error.to_string()))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| UserError::Backend(error.to_string()))?;
    ensure_success(output)
}

fn run(program: &str, args: &[&str]) -> Result<Output, UserError> {
    Command::new(program)
        .args(args)
        .output()
        .map_err(|error| tool_error(program, error))
}

fn tool_error(program: &str, error: std::io::Error) -> UserError {
    if error.kind() == std::io::ErrorKind::NotFound {
        UserError::Unsupported(format!(
            "'{program}' was not found - install shadow-utils/passwd"
        ))
    } else {
        UserError::Backend(format!("{program}: {error}"))
    }
}

fn ensure_success(output: Output) -> Result<(), UserError> {
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let message = if stderr.is_empty() {
        format!("exit status {}", output.status)
    } else {
        stderr
    };
    let lower = message.to_ascii_lowercase();
    if lower.contains("permission denied") || lower.contains("must be root") {
        Err(UserError::PermissionDenied)
    } else if lower.contains("already exists") || lower.contains("already in use") {
        Err(UserError::Exists)
    } else {
        Err(UserError::Backend(message))
    }
}

/// `/etc/shadow` name → password hash, when ntc can read it.
fn read_shadow() -> Option<HashMap<String, String>> {
    let text = std::fs::read_to_string("/etc/shadow").ok()?;
    let mut map = HashMap::new();
    for line in text.lines() {
        let mut fields = line.split(':');
        let Some(name) = fields.next() else {
            continue;
        };
        if let Some(hash) = fields.next() {
            map.insert(name.to_string(), hash.to_string());
        }
    }
    Some(map)
}

/// Preferred admin group on this distribution.
fn admin_group() -> Option<String> {
    for group in ["sudo", "wheel"] {
        if group_exists(group) {
            return Some(group.to_string());
        }
    }
    None
}

fn group_exists(group: &str) -> bool {
    std::fs::read_to_string("/etc/group")
        .map(|text| {
            text.lines()
                .any(|line| line.split(':').next() == Some(group))
        })
        .unwrap_or(false)
}

fn group_members(group: &str) -> HashSet<String> {
    let Ok(text) = std::fs::read_to_string("/etc/group") else {
        return HashSet::new();
    };
    for line in text.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() >= 4 && fields[0] == group {
            return fields[3]
                .split(',')
                .filter(|member| !member.is_empty())
                .map(str::to_string)
                .collect();
        }
    }
    HashSet::new()
}

/// Names and primary gids that carry administrator power (`gid:<n>` keys).
fn admin_members() -> HashSet<String> {
    let mut out = HashSet::new();
    let Ok(text) = std::fs::read_to_string("/etc/group") else {
        return out;
    };
    for line in text.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.len() < 4 {
            continue;
        }
        if fields[0] != "sudo" && fields[0] != "wheel" {
            continue;
        }
        if let Ok(gid) = fields[2].parse::<u32>() {
            out.insert(format!("gid:{gid}"));
        }
        for member in fields[3].split(',').filter(|member| !member.is_empty()) {
            out.insert(member.to_string());
        }
    }
    out
}

/// Last logon per user from `lastlog`, falling back to `last` when the
/// distribution no longer ships a lastlog database.
fn last_logins() -> HashMap<String, String> {
    lastlog_logins().unwrap_or_else(last_command_logins)
}

fn lastlog_logins() -> Option<HashMap<String, String>> {
    let output = Command::new("lastlog").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut out = HashMap::new();
    for line in text.lines().skip(1) {
        let Some(name) = line.split_whitespace().next() else {
            continue;
        };
        if line.contains("Never logged in") {
            continue;
        }
        let Some(weekday) = line.split_whitespace().find(|token| is_weekday(token)) else {
            continue;
        };
        if let Some(offset) = line.find(weekday) {
            out.insert(name.to_string(), format_stamp(&line[offset..]));
        }
    }
    // An installed but empty lastlog database should still fall back to `last`.
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// First logon per user from `last -F` (full timestamps).
fn last_command_logins() -> HashMap<String, String> {
    let Ok(output) = Command::new("last").arg("-F").output() else {
        return HashMap::new();
    };
    if !output.status.success() {
        return HashMap::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut out = HashMap::new();
    for line in text.lines() {
        let Some(name) = line.split_whitespace().next() else {
            continue;
        };
        if out.contains_key(name) || line.starts_with("wtmp") || line.starts_with("reboot") {
            continue;
        }
        let Some(weekday) = line.split_whitespace().find(|token| is_weekday(token)) else {
            continue;
        };
        if let Some(offset) = line.find(weekday) {
            // `last` appends "still logged in" / "- crash"; keep the five
            // timestamp tokens (`Mon Nov 30 00:38:33 2026`).
            let tokens: Vec<&str> = line[offset..].split_whitespace().collect();
            if tokens.len() >= 5 {
                let stamp =
                    format_last_tokens(&tokens[..5]).unwrap_or_else(|| tokens[..5].join(" "));
                out.insert(name.to_string(), stamp);
            }
        }
    }
    out
}

fn is_weekday(token: &str) -> bool {
    matches!(token, "Mon" | "Tue" | "Wed" | "Thu" | "Fri" | "Sat" | "Sun")
}

/// `Mon Nov 30 00:38:33 2026` → `2026-11-30 00:38:33`.
fn format_last_tokens(tokens: &[&str]) -> Option<String> {
    let month = month_number(tokens.get(1)?)?;
    let day: u32 = tokens.get(2)?.parse().ok()?;
    let time = *tokens.get(3)?;
    let year: i32 = tokens.get(4)?.parse().ok()?;
    Some(format!("{year:04}-{month:02}-{day:02} {time}"))
}

fn month_number(name: &str) -> Option<u32> {
    Some(match name {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    })
}

/// `Mon Nov 24 10:12:03 +0700 2026` → `2026-11-24 10:12:03`.
///
/// chrono's parser rejects the space-padded `%e` day, so the weekday, month,
/// day, time and year tokens are assembled directly.
fn format_stamp(raw: &str) -> String {
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    if tokens.len() >= 6 {
        if let (Some(month), Ok(day), Ok(year)) = (
            month_number(tokens[1]),
            tokens[2].parse::<u32>(),
            tokens[tokens.len() - 1].parse::<i32>(),
        ) {
            return format!("{year:04}-{month:02}-{day:02} {}", tokens[3]);
        }
    }
    raw.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn useradd_name_rules_are_enforced() {
        assert!(valid_name("alice"));
        assert!(valid_name("a_b-c9"));
        assert!(!valid_name(""));
        assert!(!valid_name("Alice"));
        assert!(!valid_name("9alice"));
        assert!(!valid_name("-alice"));
        assert!(!valid_name("a.b"));
        assert!(!valid_name(&"a".repeat(33)));
    }

    #[test]
    fn shadow_password_states_are_distinguished() {
        assert_eq!(password_state("$6$abc$def"), PasswordState::Set);
        assert_eq!(password_state("!$6$abc$def"), PasswordState::Locked);
        assert_eq!(password_state("!"), PasswordState::NoPassword);
        assert_eq!(password_state("!!"), PasswordState::NoPassword);
        assert_eq!(password_state("*"), PasswordState::NoPassword);
        assert_eq!(password_state(""), PasswordState::NoPassword);
        assert_eq!(password_state("!*"), PasswordState::Locked);
    }

    #[test]
    fn lastlog_dates_are_reformatted() {
        assert_eq!(
            format_stamp("Mon Nov 24 10:12:03 +0700 2026"),
            "2026-11-24 10:12:03"
        );
        assert_eq!(format_stamp("garbage"), "garbage");
        assert_eq!(
            format_stamp("Mon Nov  3 09:02:01 +0000 2026"),
            "2026-11-03 09:02:01"
        );
        assert!(is_weekday("Mon"));
        assert!(!is_weekday("Monday"));
    }

    #[test]
    fn last_tokens_are_reformatted() {
        let tokens = ["Mon", "Nov", "30", "00:38:33", "2026"];
        assert_eq!(
            format_last_tokens(&tokens).as_deref(),
            Some("2026-11-30 00:38:33")
        );
        assert!(format_last_tokens(&["Mon", "Foo", "30", "00:00:00", "2026"]).is_none());
    }
}
