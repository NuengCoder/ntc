//! On-disk store behind the `user` command.
//!
//! Every account is one TOML entry under
//! `~/.config/ntc/user/users.toml` (the platform config dir on Windows and
//! `$NTC_CONFIG_HOME` in tests). `user ls` shows the stored password, so the
//! file holds it as plain text and is restricted to the owner on Unix.
//!
//! This is ntc's own local account list, not the operating system's user
//! database: `create` stores a password (given or generated) and `login`
//! checks it locally and stamps `last_login`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

/// Longest accepted username.
const MAX_NAME_LEN: usize = 32;
/// Longest accepted password.
const MAX_PASSWORD_LEN: usize = 128;

/// One local account.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct UserAccount {
    /// Real password, shown by `user ls`.
    pub password: String,
    /// Local timestamp (`%Y-%m-%d %H:%M:%S`) of creation.
    pub created: String,
    /// Last successful login, when a login path records one.
    #[serde(default)]
    pub last_login: Option<String>,
    /// Sudo power for this account.
    #[serde(default)]
    pub sudo: bool,
    /// Locked accounts cannot be used until unlocked.
    #[serde(default)]
    pub locked: bool,
}

/// Whole store file.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct UserFile {
    #[serde(default)]
    pub users: BTreeMap<String, UserAccount>,
}

/// Why a store operation failed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum UserError {
    /// Username is empty, too long or holds unsupported characters.
    InvalidName,
    /// A user with that name (case-insensitively) is already stored.
    Exists,
    /// No user with that name.
    NotFound,
    /// Password is empty or longer than [`MAX_PASSWORD_LEN`].
    InvalidPassword,
    /// The account is locked and cannot log in.
    Locked,
    /// The account has no password yet, so nothing can be verified or
    /// unlocked until one is set.
    #[cfg_attr(
        not(all(unix, not(target_os = "android"), not(target_os = "macos"))),
        allow(dead_code)
    )]
    NoPassword,
    /// Verifying another account's password requires root on Unix.
    #[cfg_attr(
        not(all(unix, not(target_os = "android"), not(target_os = "macos"))),
        allow(dead_code)
    )]
    NeedsRoot,
    /// The supplied password does not match the stored one.
    WrongPassword,
    /// The OS refused the operation because ntc is not elevated.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    PermissionDenied,
    /// This platform (or build) cannot perform the operation.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    Unsupported(String),
    /// An OS account tool or API reported a failure.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    Backend(String),
    /// Reading, parsing or writing the store failed.
    Io(String),
}

impl fmt::Display for UserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UserError::InvalidName => write!(f, "invalid username"),
            UserError::Exists => write!(f, "user already exists"),
            UserError::NotFound => write!(f, "user not found"),
            UserError::InvalidPassword => write!(f, "invalid password"),
            UserError::Locked => write!(f, "account is locked"),
            UserError::NoPassword => write!(f, "account has no password"),
            UserError::NeedsRoot => write!(f, "checking another account's password requires root"),
            UserError::WrongPassword => write!(f, "wrong password"),
            UserError::PermissionDenied => {
                write!(f, "permission denied - run as root or Administrator")
            }
            UserError::Unsupported(message) => write!(f, "unsupported: {message}"),
            UserError::Backend(message) => write!(f, "{message}"),
            UserError::Io(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for UserError {}

/// `~/.config/ntc/user/users.toml`.
pub(crate) fn store_path() -> PathBuf {
    crate::utils::paths::config_home()
        .join("ntc")
        .join("user")
        .join("users.toml")
}

/// Load the store, treating a missing file as an empty list.
pub(crate) fn load() -> Result<UserFile, UserError> {
    let path = store_path();
    if !path.exists() {
        return Ok(UserFile::default());
    }
    let text = std::fs::read_to_string(&path).map_err(|e| UserError::Io(e.to_string()))?;
    toml::from_str(&text).map_err(|e| UserError::Io(format!("{}: {}", path.display(), e)))
}

/// Write the store, creating its directory when needed.
pub(crate) fn save(file: &UserFile) -> Result<(), UserError> {
    let path = store_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| UserError::Io(e.to_string()))?;
    }
    let text = toml::to_string_pretty(file).map_err(|e| UserError::Io(e.to_string()))?;
    std::fs::write(&path, text).map_err(|e| UserError::Io(e.to_string()))?;
    restrict_permissions(&path);
    Ok(())
}

/// Keep the plaintext passwords owner-only on Unix. Windows inherits the
/// config directory's ACL, which is already per-user.
fn restrict_permissions(path: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// True when `name` is a bare username: 1..=32 characters, starting with an
/// ASCII letter or digit and otherwise limited to letters, digits, `_`, `-`
/// and `.`.
pub(crate) fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphanumeric() => {}
        _ => return false,
    }
    name.len() <= MAX_NAME_LEN
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

/// The stored key for `name`, matched case-insensitively.
fn key_for(file: &UserFile, name: &str) -> Option<String> {
    file.users
        .keys()
        .find(|key| key.eq_ignore_ascii_case(name))
        .cloned()
}

/// True when `password` is acceptable: non-empty, at most
/// [`MAX_PASSWORD_LEN`] characters and free of control characters (a newline
/// would break the `chpasswd` input line).
pub(crate) fn valid_password(password: &str) -> bool {
    !password.is_empty()
        && password.chars().count() <= MAX_PASSWORD_LEN
        && !password.chars().any(char::is_control)
}

/// Create `name` with `password` at the current local time.
pub(crate) fn create_user_with_password(name: &str, password: &str) -> Result<(), UserError> {
    if !valid_password(password) {
        return Err(UserError::InvalidPassword);
    }
    insert_user(name, password.to_string())
}

/// Create `name` with an empty password: this store's stand-in for an OS
/// account created without one.
pub(crate) fn create_user_without_password(name: &str) -> Result<(), UserError> {
    insert_user(name, String::new())
}

fn insert_user(name: &str, password: String) -> Result<(), UserError> {
    if !valid_name(name) {
        return Err(UserError::InvalidName);
    }
    let mut file = load()?;
    if key_for(&file, name).is_some() {
        return Err(UserError::Exists);
    }
    file.users.insert(
        name.to_string(),
        UserAccount {
            password,
            created: now(),
            last_login: None,
            sudo: false,
            locked: false,
        },
    );
    save(&file)
}

/// Verify `password` for `name`, then record the login time.
///
/// A locked account is refused before the password is checked. Nothing is
/// written when the password does not match.
pub(crate) fn login(name: &str, password: &str) -> Result<(), UserError> {
    let mut file = load()?;
    let key = key_for(&file, name).ok_or(UserError::NotFound)?;
    let account = file.users.get_mut(&key).ok_or(UserError::NotFound)?;
    if account.locked {
        return Err(UserError::Locked);
    }
    if account.password != password {
        return Err(UserError::WrongPassword);
    }
    account.last_login = Some(now());
    save(&file)
}

/// Local timestamp used for `created` and `last_login`.
fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// True when an account named `name` is stored (case-insensitive).
pub(crate) fn user_exists(name: &str) -> Result<bool, UserError> {
    Ok(key_for(&load()?, name).is_some())
}

/// Remove `name` from the store.
pub(crate) fn delete_user(name: &str) -> Result<(), UserError> {
    let mut file = load()?;
    let key = key_for(&file, name).ok_or(UserError::NotFound)?;
    file.users.remove(&key);
    save(&file)
}

/// Turn sudo power on or off for `name`.
pub(crate) fn set_sudo(name: &str, on: bool) -> Result<(), UserError> {
    let mut file = load()?;
    let key = key_for(&file, name).ok_or(UserError::NotFound)?;
    if let Some(account) = file.users.get_mut(&key) {
        account.sudo = on;
    }
    save(&file)
}

/// Lock or unlock `name`.
pub(crate) fn set_locked(name: &str, locked: bool) -> Result<(), UserError> {
    let mut file = load()?;
    let key = key_for(&file, name).ok_or(UserError::NotFound)?;
    if let Some(account) = file.users.get_mut(&key) {
        account.locked = locked;
    }
    save(&file)
}

/// Every account, sorted case-insensitively by username.
pub(crate) fn list_users() -> Result<Vec<(String, UserAccount)>, UserError> {
    let file = load()?;
    let mut rows: Vec<(String, UserAccount)> = file.users.into_iter().collect();
    rows.sort_by(|(a, _), (b, _)| a.to_lowercase().cmp(&b.to_lowercase()));
    Ok(rows)
}

/// True when the legacy TOML store still has entries to migrate.
pub(crate) fn has_legacy_users() -> bool {
    load().map(|file| !file.users.is_empty()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_list_update_and_delete_round_trip() {
        let _home = crate::utils::test_support::IsolatedConfigHome::new();

        let password = "s3cret-pw";
        create_user_with_password("alice", password).unwrap();
        assert!(user_exists("ALICE").unwrap());

        let rows = list_users().unwrap();
        assert_eq!(rows.len(), 1);
        let (name, account) = &rows[0];
        assert_eq!(name, "alice");
        assert_eq!(account.password, password);
        assert!(account.last_login.is_none());
        assert!(!account.sudo);
        assert!(!account.locked);

        set_sudo("alice", true).unwrap();
        set_locked("alice", true).unwrap();
        let rows = list_users().unwrap();
        assert!(rows[0].1.sudo);
        assert!(rows[0].1.locked);

        delete_user("Alice").unwrap();
        assert!(!user_exists("alice").unwrap());
        assert!(list_users().unwrap().is_empty());
    }

    #[test]
    fn duplicate_names_are_rejected_case_insensitively() {
        let _home = crate::utils::test_support::IsolatedConfigHome::new();
        create_user_with_password("bob", "pw").unwrap();
        assert_eq!(
            create_user_with_password("bob", "pw"),
            Err(UserError::Exists)
        );
        assert_eq!(
            create_user_with_password("BOB", "pw"),
            Err(UserError::Exists)
        );
    }

    #[test]
    fn invalid_names_and_missing_users_are_reported() {
        let _home = crate::utils::test_support::IsolatedConfigHome::new();
        for name in [
            "",
            "-bob",
            "has space",
            "a/b",
            "toolongtoolongtoolongtoolongtoolong",
        ] {
            assert_eq!(
                create_user_with_password(name, "pw"),
                Err(UserError::InvalidName),
                "{name}"
            );
        }
        assert_eq!(delete_user("nobody"), Err(UserError::NotFound));
        assert_eq!(set_sudo("nobody", true), Err(UserError::NotFound));
        assert_eq!(set_locked("nobody", true), Err(UserError::NotFound));
        assert_eq!(login("nobody", "secret"), Err(UserError::NotFound));
    }

    #[test]
    fn supplied_password_is_checked_by_login_and_stamps_last_login() {
        let _home = crate::utils::test_support::IsolatedConfigHome::new();
        create_user_with_password("dave", "s3cret").unwrap();

        assert_eq!(login("dave", "wrong"), Err(UserError::WrongPassword));
        assert!(list_users().unwrap()[0].1.last_login.is_none());

        login("DAVE", "s3cret").unwrap();
        assert!(list_users().unwrap()[0].1.last_login.is_some());

        set_locked("dave", true).unwrap();
        assert_eq!(login("dave", "s3cret"), Err(UserError::Locked));
    }

    #[test]
    fn passwords_must_be_non_empty_and_bounded() {
        let _home = crate::utils::test_support::IsolatedConfigHome::new();
        assert_eq!(
            create_user_with_password("erin", ""),
            Err(UserError::InvalidPassword)
        );
        assert_eq!(
            create_user_with_password("erin", &"x".repeat(MAX_PASSWORD_LEN + 1)),
            Err(UserError::InvalidPassword)
        );
        create_user_with_password("erin", &"x".repeat(MAX_PASSWORD_LEN)).unwrap();
        assert_eq!(
            create_user_with_password("ERIN", "other"),
            Err(UserError::Exists)
        );
    }

    #[test]
    fn store_is_written_under_the_isolated_config_home() {
        let home = crate::utils::test_support::IsolatedConfigHome::new();
        create_user_with_password("carol", "pw").unwrap();
        let path = store_path();
        assert!(
            path.starts_with(home.path()),
            "store escaped isolation: {}",
            path.display()
        );
        assert!(path.is_file());
    }
}
