//! Windows local-account backend built on the NetUser* and NetLocalGroup* APIs.

use super::{AccountRow, BackendKind, UserBackend};
use crate::shell::commands::builtin::user::store::{self, UserError};
use std::collections::HashSet;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, HANDLE};
use windows_sys::Win32::NetworkManagement::NetManagement::{
    NERR_Success, NetApiBufferFree, NetLocalGroupAddMembers, NetLocalGroupDelMembers,
    NetLocalGroupGetMembers, NetUserAdd, NetUserDel, NetUserEnum, NetUserGetInfo, NetUserSetInfo,
    FILTER_NORMAL_ACCOUNT, LOCALGROUP_MEMBERS_INFO_3, UF_ACCOUNTDISABLE, UF_DONT_EXPIRE_PASSWD,
    UF_NORMAL_ACCOUNT, UF_PASSWD_NOTREQD, UF_SCRIPT, USER_INFO_1, USER_INFO_1008, USER_INFO_3,
    USER_PRIV_USER,
};
use windows_sys::Win32::Security::{LogonUserW, LOGON32_LOGON_NETWORK, LOGON32_PROVIDER_DEFAULT};

const NERR_USER_NOT_FOUND: u32 = 2221;
const NERR_USER_EXISTS: u32 = 2224;
const NERR_BAD_USERNAME: u32 = 2202;
const NERR_PASSWORD_TOO_SHORT: u32 = 2245;
const NERR_PASSWORD_TOO_LONG: u32 = 2246;
const ERROR_LOGON_FAILURE: u32 = 1326;
const ERROR_ACCOUNT_DISABLED: u32 = 1331;
const ERROR_ACCOUNT_LOCKED_OUT: u32 = 1909;
const ERROR_PASSWORD_EXPIRED: u32 = 1330;

pub(crate) struct WindowsBackend;

impl UserBackend for WindowsBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Os
    }

    fn list(&self, all: bool) -> Result<Vec<AccountRow>, UserError> {
        let admins = admin_members();
        let mut rows = Vec::new();
        let mut resume = 0u32;
        loop {
            let mut buffer: *mut u8 = null_mut();
            let mut entries = 0u32;
            let mut total = 0u32;
            let status = unsafe {
                NetUserEnum(
                    null(),
                    3,
                    FILTER_NORMAL_ACCOUNT,
                    &mut buffer,
                    u32::MAX,
                    &mut entries,
                    &mut total,
                    &mut resume,
                )
            };
            if status != NERR_Success {
                unsafe { NetApiBufferFree(buffer.cast()) };
                return Err(map_status(status));
            }
            for index in 0..entries {
                let info = unsafe { (buffer as *const USER_INFO_3).add(index as usize).read() };
                let name = unsafe { wide_to_string(info.usri3_name) };
                let rid = info.usri3_user_id;
                if name.is_empty() || name.ends_with('$') || (!all && rid < 1000) {
                    continue;
                }
                rows.push(AccountRow {
                    name: name.clone(),
                    uid: rid.to_string(),
                    last_login: unix_time(info.usri3_last_logon),
                    admin: admins.contains(&name.to_ascii_lowercase()),
                    locked: info.usri3_flags & UF_ACCOUNTDISABLE != 0,
                    home: Some(unsafe { wide_to_string(info.usri3_home_dir) })
                        .filter(|home| !home.is_empty())
                        .or_else(|| Some(format!("C:\\Users\\{name}"))),
                });
            }
            unsafe { NetApiBufferFree(buffer.cast()) };
            if entries == 0 || resume == 0 {
                break;
            }
        }
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(rows)
    }

    fn exists(&self, name: &str) -> Result<bool, UserError> {
        Ok(user_flags(name)?.is_some())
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
        let mut name_w = wide(name);
        let mut password_w = wide(password.unwrap_or(""));
        let mut comment = wide("Created by ntc");
        let info = USER_INFO_1 {
            usri1_name: name_w.as_mut_ptr(),
            usri1_password: password_w.as_mut_ptr(),
            usri1_password_age: 0,
            usri1_priv: USER_PRIV_USER,
            usri1_home_dir: null_mut(),
            usri1_comment: comment.as_mut_ptr(),
            // An account created without a password must be allowed to have
            // none, otherwise NetUserAdd rejects the empty password.
            usri1_flags: UF_SCRIPT
                | UF_NORMAL_ACCOUNT
                | UF_DONT_EXPIRE_PASSWD
                | if password.is_none() {
                    UF_PASSWD_NOTREQD
                } else {
                    0
                },
            usri1_script_path: null_mut(),
        };
        let mut parameter_error = 0u32;
        let status = unsafe {
            NetUserAdd(
                null(),
                1,
                (&info as *const USER_INFO_1).cast(),
                &mut parameter_error,
            )
        };
        password_w.fill(0);
        if status == NERR_Success {
            Ok(())
        } else {
            Err(map_status(status))
        }
    }

    fn delete(&self, name: &str, purge_home: bool) -> Result<(), UserError> {
        if purge_home {
            return Err(UserError::Unsupported(
                "removing the Windows user profile is not supported; delete the account without --purge"
                    .into(),
            ));
        }
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        let name_w = wide(name);
        let status = unsafe { NetUserDel(null(), name_w.as_ptr()) };
        if status == NERR_Success {
            Ok(())
        } else {
            Err(map_status(status))
        }
    }

    fn set_locked(&self, name: &str, locked: bool) -> Result<(), UserError> {
        let flags = user_flags(name)?.ok_or(UserError::NotFound)?;
        let mut new_flags = flags;
        if locked {
            new_flags |= UF_ACCOUNTDISABLE;
        } else {
            new_flags &= !UF_ACCOUNTDISABLE;
        }
        if new_flags == flags {
            return Ok(());
        }
        let name_w = wide(name);
        let info = USER_INFO_1008 {
            usri1008_flags: new_flags,
        };
        let mut parameter_error = 0u32;
        let status = unsafe {
            NetUserSetInfo(
                null(),
                name_w.as_ptr(),
                1008,
                (&info as *const USER_INFO_1008).cast(),
                &mut parameter_error,
            )
        };
        if status == NERR_Success {
            Ok(())
        } else {
            Err(map_status(status))
        }
    }

    fn set_admin(&self, name: &str, on: bool) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        let group = wide("Administrators");
        let account = format!("{}\\{}", computer_name(), name);
        let mut account_w = wide(&account);
        let member = LOCALGROUP_MEMBERS_INFO_3 {
            lgrmi3_domainandname: account_w.as_mut_ptr(),
        };
        let status = unsafe {
            if on {
                NetLocalGroupAddMembers(
                    null(),
                    group.as_ptr(),
                    3,
                    (&member as *const LOCALGROUP_MEMBERS_INFO_3).cast(),
                    1,
                )
            } else {
                NetLocalGroupDelMembers(
                    null(),
                    group.as_ptr(),
                    3,
                    (&member as *const LOCALGROUP_MEMBERS_INFO_3).cast(),
                    1,
                )
            }
        };
        // Already a member / not a member: treat as the requested state.
        if status == NERR_Success || status == 1378 || status == 1377 {
            Ok(())
        } else {
            Err(map_status(status))
        }
    }

    fn login(&self, name: &str, password: &str) -> Result<(), UserError> {
        if !self.exists(name)? {
            return Err(UserError::NotFound);
        }
        let name_w = wide(name);
        let domain_w = wide(".");
        let mut password_w = wide(password);
        let mut token: HANDLE = unsafe { std::mem::zeroed() };
        let ok = unsafe {
            LogonUserW(
                name_w.as_ptr(),
                domain_w.as_ptr(),
                password_w.as_ptr(),
                LOGON32_LOGON_NETWORK,
                LOGON32_PROVIDER_DEFAULT,
                &mut token,
            )
        };
        password_w.fill(0);
        if ok != 0 {
            unsafe { CloseHandle(token) };
            return Ok(());
        }
        let code = unsafe { GetLastError() };
        match code {
            ERROR_LOGON_FAILURE => Err(UserError::WrongPassword),
            ERROR_ACCOUNT_DISABLED | ERROR_ACCOUNT_LOCKED_OUT | ERROR_PASSWORD_EXPIRED => {
                Err(UserError::Locked)
            }
            ERROR_ACCESS_DENIED => Err(UserError::PermissionDenied),
            other => Err(UserError::Backend(format!("Windows error {other}"))),
        }
    }
}

/// Current `usri1_flags`, or `None` when the account does not exist.
fn user_flags(name: &str) -> Result<Option<u32>, UserError> {
    let name_w = wide(name);
    let mut buffer: *mut u8 = null_mut();
    let status = unsafe { NetUserGetInfo(null(), name_w.as_ptr(), 1, &mut buffer) };
    if status == NERR_USER_NOT_FOUND {
        return Ok(None);
    }
    if status != NERR_Success {
        return Err(map_status(status));
    }
    let info = unsafe { (buffer as *const USER_INFO_1).read() };
    let flags = info.usri1_flags;
    unsafe { NetApiBufferFree(buffer.cast()) };
    Ok(Some(flags))
}

/// Lower-cased member names of the local `Administrators` group.
fn admin_members() -> HashSet<String> {
    let mut out = HashSet::new();
    let group = wide("Administrators");
    let mut buffer: *mut u8 = null_mut();
    let mut entries = 0u32;
    let mut total = 0u32;
    let mut resume = 0usize;
    let status = unsafe {
        NetLocalGroupGetMembers(
            null(),
            group.as_ptr(),
            3,
            &mut buffer,
            u32::MAX,
            &mut entries,
            &mut total,
            &mut resume,
        )
    };
    if status == NERR_Success || status == 234 {
        for index in 0..entries {
            let member = unsafe {
                (buffer as *const LOCALGROUP_MEMBERS_INFO_3)
                    .add(index as usize)
                    .read()
            };
            let account = unsafe { wide_to_string(member.lgrmi3_domainandname) };
            let name = account.rsplit('\\').next().unwrap_or(&account);
            out.insert(name.to_ascii_lowercase());
        }
        unsafe { NetApiBufferFree(buffer.cast()) };
    }
    out
}

fn map_status(status: u32) -> UserError {
    match status {
        NERR_USER_NOT_FOUND => UserError::NotFound,
        NERR_USER_EXISTS => UserError::Exists,
        NERR_BAD_USERNAME => UserError::InvalidName,
        NERR_PASSWORD_TOO_SHORT | NERR_PASSWORD_TOO_LONG => UserError::InvalidPassword,
        ERROR_ACCESS_DENIED => UserError::PermissionDenied,
        other => UserError::Backend(format!("Windows error {other}")),
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn wide_to_string(pointer: *const u16) -> String {
    if pointer.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *pointer.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(pointer, len))
}

fn unix_time(seconds: u32) -> Option<String> {
    if seconds == 0 {
        return None;
    }
    chrono::DateTime::from_timestamp(seconds as i64, 0).map(|stamp| {
        stamp
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S")
            .to_string()
    })
}

fn computer_name() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| ".".to_string())
}

/// True for names the local SAM accepts: at most 20 characters, no reserved
/// punctuation, not ending in a dot and not a device name.
pub(crate) fn valid_name(name: &str) -> bool {
    const FORBIDDEN: &[char] = &[
        '"', '/', '\\', '[', ']', ':', ';', '|', '=', '+', '*', '?', '<', '>',
    ];
    const RESERVED: &[&str] = &[
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    !name.is_empty()
        && name.chars().count() <= 20
        && name.trim() == name
        && !name.ends_with('.')
        && !name.chars().all(|c| c == '.')
        && !name
            .chars()
            .any(|c| c.is_control() || FORBIDDEN.contains(&c))
        && !RESERVED
            .iter()
            .any(|reserved| name.eq_ignore_ascii_case(reserved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sam_name_rules_are_enforced() {
        assert!(valid_name("alice"));
        assert!(valid_name("Bob.Smith"));
        assert!(!valid_name(""));
        assert!(!valid_name("a/b"));
        assert!(!valid_name("trailing."));
        assert!(!valid_name("CON"));
        assert!(!valid_name(&"a".repeat(21)));
    }

    #[test]
    fn epoch_zero_is_never() {
        assert_eq!(unix_time(0), None);
        assert!(unix_time(1_700_000_000).is_some());
    }
}
