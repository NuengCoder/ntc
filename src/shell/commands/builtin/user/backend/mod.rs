//! Account backends behind the `user` command.
//!
//! `local` keeps ntc's own TOML list (Android and the `NTC_USER_BACKEND=local`
//! escape hatch). Everywhere else the real operating-system account database is
//! the source of truth through `windows`, `unix` or `macos`.

pub(crate) mod local;

#[cfg(all(unix, not(target_os = "android"), not(target_os = "macos")))]
pub(crate) mod unix;

#[cfg(target_os = "macos")]
pub(crate) mod macos;

#[cfg(target_os = "windows")]
pub(crate) mod windows;

#[cfg(all(
    unix,
    not(any(target_os = "android", target_env = "ohos")),
    feature = "os-login"
))]
pub(crate) mod pam_login;

use crate::shell::commands::builtin::user::store::UserError;

/// Which account database a backend talks to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BackendKind {
    /// The operating system's local account database.
    Os,
    /// ntc's own `users.toml`.
    Local,
}

/// One row of `user ls`, independent of the platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AccountRow {
    pub name: String,
    /// UID on Unix, RID on Windows; empty when the backend does not expose one.
    pub uid: String,
    pub last_login: Option<String>,
    pub admin: bool,
    pub locked: bool,
    pub home: Option<String>,
}

/// Operations the `user` command needs from an account database.
pub(crate) trait UserBackend {
    fn kind(&self) -> BackendKind;
    fn list(&self, all: bool) -> Result<Vec<AccountRow>, UserError>;
    fn exists(&self, name: &str) -> Result<bool, UserError>;
    /// `password` is `None` for an account created without one; such an
    /// account cannot log in until a password is set.
    fn create(&self, name: &str, password: Option<&str>) -> Result<(), UserError>;
    fn delete(&self, name: &str, purge_home: bool) -> Result<(), UserError>;
    fn set_locked(&self, name: &str, locked: bool) -> Result<(), UserError>;
    fn set_admin(&self, name: &str, on: bool) -> Result<(), UserError>;
    fn login(&self, name: &str, password: &str) -> Result<(), UserError>;

    /// Fail early when this backend cannot verify `name`'s password here, so
    /// `login` never asks for a password it is going to reject.
    fn can_verify(&self, _name: &str) -> Result<(), UserError> {
        Ok(())
    }
}

/// `NTC_USER_BACKEND=local` forces the TOML store; Android always uses it
/// because apps cannot manage local accounts there.
pub(crate) fn wants_local_backend() -> bool {
    cfg!(target_os = "android")
        || std::env::var("NTC_USER_BACKEND")
            .map(|value| value.eq_ignore_ascii_case("local"))
            .unwrap_or(false)
}

/// The backend for the current platform.
pub(crate) fn backend() -> Box<dyn UserBackend> {
    if wants_local_backend() {
        return Box::new(local::LocalBackend);
    }
    os_backend()
}

#[cfg(target_os = "windows")]
fn os_backend() -> Box<dyn UserBackend> {
    Box::new(windows::WindowsBackend)
}

#[cfg(all(unix, not(target_os = "android"), not(target_os = "macos")))]
fn os_backend() -> Box<dyn UserBackend> {
    Box::new(unix::UnixBackend)
}

#[cfg(target_os = "macos")]
fn os_backend() -> Box<dyn UserBackend> {
    Box::new(macos::MacosBackend)
}

#[cfg(target_os = "android")]
fn os_backend() -> Box<dyn UserBackend> {
    Box::new(local::LocalBackend)
}

/// Account names for completion; an unavailable backend completes nothing.
pub(crate) fn user_names() -> Vec<String> {
    backend()
        .list(false)
        .map(|rows| rows.into_iter().map(|row| row.name).collect())
        .unwrap_or_default()
}
