//! ntc's own TOML account list, used on Android and when
//! `NTC_USER_BACKEND=local` asks for the old behaviour.

use super::{AccountRow, BackendKind, UserBackend};
use crate::shell::commands::builtin::user::store::{self, UserError};

pub(crate) struct LocalBackend;

impl UserBackend for LocalBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Local
    }

    fn list(&self, _all: bool) -> Result<Vec<AccountRow>, UserError> {
        store::list_users().map(|rows| {
            rows.into_iter()
                .map(|(name, account)| AccountRow {
                    name,
                    uid: String::new(),
                    last_login: account.last_login,
                    admin: account.sudo,
                    locked: account.locked,
                    home: None,
                })
                .collect()
        })
    }

    fn exists(&self, name: &str) -> Result<bool, UserError> {
        store::user_exists(name)
    }

    fn create(&self, name: &str, password: Option<&str>) -> Result<(), UserError> {
        match password {
            Some(password) => store::create_user_with_password(name, password),
            None => store::create_user_without_password(name),
        }
    }

    fn delete(&self, name: &str, _purge_home: bool) -> Result<(), UserError> {
        store::delete_user(name)
    }

    fn set_locked(&self, name: &str, locked: bool) -> Result<(), UserError> {
        store::set_locked(name, locked)
    }

    fn set_admin(&self, name: &str, on: bool) -> Result<(), UserError> {
        store::set_sudo(name, on)
    }

    fn login(&self, name: &str, password: &str) -> Result<(), UserError> {
        store::login(name, password)
    }
}
