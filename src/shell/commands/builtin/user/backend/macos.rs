//! macOS account backend built on `sysadminctl`, `dscl`, `dseditgroup` and
//! `id`. Compiled on macOS only; not exercised on other platforms.

use super::{AccountRow, BackendKind, UserBackend};
use crate::shell::commands::builtin::user::store::{self, UserError};
use std::process::{Command, Output};

pub(crate) struct MacosBackend;

impl UserBackend for MacosBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Os
    }

    fn list(&self, all: bool) -> Result<Vec<AccountRow>, UserError> {
        let listing = run("dscl", &[".", "-list", "/Users"])?;
        if !listing.status.success() {
            return Err(UserError::Backend(stderr(&listing)));
        }
        let mut rows = Vec::new();
        for name in String::from_utf8_lossy(&listing.stdout).lines() {
            let name = name.trim();
            if name.is_empty() || (!all && name.starts_with('_')) {
                continue;
            }
            let attributes = Command::new("dscl")
                .args([".", "-read", &format!("/Users/{name}")])
                .output()
                .map_err(|error| UserError::Backend(format!("dscl: {error}")))?;
            let text = String::from_utf8_lossy(&attributes.stdout);
            let Some(uid) = field(&text, "UniqueID:").and_then(|v| v.parse::<u32>().ok()) else {
                continue;
            };
            if !all && uid < 500 {
                continue;
            }
            let home = field(&text, "NFSHomeDirectory:");
            let locked = text.contains("DisabledUser");
            let groups = Command::new("id").arg("-Gn").arg(name).output().ok();
            let admin = groups
                .map(|out| String::from_utf8_lossy(&out.stdout).contains("admin"))
                .unwrap_or(false);
            rows.push(AccountRow {
                name: name.to_string(),
                uid: uid.to_string(),
                last_login: last_login(name),
                admin,
                locked,
                home,
            });
        }
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(rows)
    }

    fn exists(&self, name: &str) -> Result<bool, UserError> {
        Ok(Command::new("id")
            .arg("-u")
            .arg(name)
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false))
    }

    fn create(&self, name: &str, password: Option<&str>) -> Result<(), UserError> {
        if !store::valid_name(name) {
            return Err(UserError::InvalidName);
        }
        let Some(password) = password else {
            return Err(UserError::Unsupported(
                "macOS cannot create an account without a password - pass one".into(),
            ));
        };
        if !store::valid_password(password) {
            return Err(UserError::InvalidPassword);
        }
        if self.exists(name)? {
            return Err(UserError::Exists);
        }
        // sysadminctl takes the password as an argument (visible in `ps`);
        // macOS has no stdin form for account creation.
        ensure_success(run(
            "sysadminctl",
            &["-addUser", name, "-fullName", name, "-password", password],
        )?)
    }

    fn delete(&self, name: &str, purge_home: bool) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        ensure_success(run("sysadminctl", &["-deleteUser", name])?)?;
        if purge_home {
            let home = std::path::PathBuf::from(format!("/Users/{name}"));
            if home
                .parent()
                .map(|parent| parent == std::path::Path::new("/Users"))
                == Some(true)
                && home.exists()
            {
                std::fs::remove_dir_all(&home)
                    .map_err(|error| UserError::Backend(format!("{}: {error}", home.display())))?;
            }
        }
        Ok(())
    }

    fn set_locked(&self, name: &str, locked: bool) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        let flag = if locked {
            "-disableUser"
        } else {
            "-enableUser"
        };
        ensure_success(run("sysadminctl", &[flag, name])?)
    }

    fn set_admin(&self, name: &str, on: bool) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        let operation = if on { "-a" } else { "-d" };
        ensure_success(run(
            "dseditgroup",
            &["-o", "edit", operation, name, "-t", "user", "admin"],
        )?)
    }

    fn login(&self, name: &str, password: &str) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        #[cfg(feature = "os-login")]
        {
            super::pam_login::verify(name, password)
        }
        #[cfg(not(feature = "os-login"))]
        {
            let _ = password;
            Err(UserError::Unsupported(
                "password verification needs a build with the 'os-login' feature".into(),
            ))
        }
    }
}

fn run(program: &str, args: &[&str]) -> Result<Output, UserError> {
    Command::new(program)
        .args(args)
        .output()
        .map_err(|error| UserError::Backend(format!("{program}: {error}")))
}

fn stderr(output: &Output) -> String {
    let text = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if text.is_empty() {
        format!("exit status {}", output.status)
    } else {
        text
    }
}

fn ensure_success(output: Output) -> Result<(), UserError> {
    if output.status.success() {
        return Ok(());
    }
    let message = stderr(&output);
    if message.to_ascii_lowercase().contains("permission denied") {
        Err(UserError::PermissionDenied)
    } else {
        Err(UserError::Backend(message))
    }
}

/// One `Key: value` line from `dscl -read` output.
fn field(text: &str, key: &str) -> Option<String> {
    text.lines()
        .find_map(|line| line.trim().strip_prefix(key))
        .map(|value| value.trim().to_string())
}

/// `last -n 1 <user>` weekday stamp, if one is available.
fn last_login(name: &str) -> Option<String> {
    let output = Command::new("last").args(["-n", "1", name]).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()?
        .trim();
    if !line.starts_with(name) {
        return None;
    }
    let weekday = line.split_whitespace().find(|token| {
        matches!(
            *token,
            "Mon" | "Tue" | "Wed" | "Thu" | "Fri" | "Sat" | "Sun"
        )
    })?;
    let offset = line.find(weekday)?;
    Some(
        chrono::DateTime::parse_from_str(&line[offset..], "%a %b %e %H:%M:%S %Y")
            .map(|stamp| stamp.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_else(|_| line[offset..].to_string()),
    )
}
