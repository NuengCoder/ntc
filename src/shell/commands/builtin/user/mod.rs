//! `user` — manage the operating system's local accounts (root/Administrator
//! only).
//!
//! ```text
//! user create <username> [password]  Create an OS account (prompts; blank = no password)
//! user ls | list [--all]             Show username, UID, last login, admin, lock, home
//! user delete|rm|remove <username>   Delete an account after a [y/N] prompt
//! user login <username>              Verify the password with the OS
//! user supow <username> on|off       Add or remove administrator power
//! user lock <username> on|off        Disable or enable OS logon
//! user migrate [--dry-run]           Turn legacy users.toml entries into OS accounts
//! user help                          Show the help topic
//! ```
//!
//! Android has no app-accessible account API, so it keeps the local
//! [`store`]; `NTC_USER_BACKEND=local` selects it on any platform.

pub(crate) mod backend;
pub(crate) mod completion;
pub(crate) mod help;
pub(crate) mod store;

use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_success};
use crate::shell::commands::support::file_ops::is_root_or_admin;
use crate::t;
use anyhow::Result;
use std::io::{IsTerminal, Write};

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use backend::{AccountRow, BackendKind};
use store::UserError;

#[derive(Clone, Copy)]
enum Toggle {
    Sudo,
    Lock,
}

pub(crate) fn cmd_user(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let tokens: Vec<&str> = args.split_whitespace().collect();
    let Some(subcommand) = tokens.first().map(|token| token.to_ascii_lowercase()) else {
        show_help();
        return Ok(false);
    };
    if subcommand == "help" {
        show_help();
        return Ok(false);
    }
    // Logging in is the account holder's own action, like help it stays
    // available without elevation.
    if subcommand == "login" {
        login(&tokens)?;
        return Ok(false);
    }
    // Managing accounts is elevation-only; the help screen stays available.
    if !is_root_or_admin() {
        print_error(&t!("cmd.user.admin_only"));
        return Ok(false);
    }
    match subcommand.as_str() {
        "create" => create(&tokens),
        "ls" | "list" => list(&tokens),
        "delete" | "rm" | "remove" => delete(&tokens)?,
        "supow" => toggle(&tokens, Toggle::Sudo),
        "lock" => toggle(&tokens, Toggle::Lock),
        "migrate" => migrate(&tokens)?,
        _ => {
            print_error(&t!("cmd.user.unknown_subcommand", subcommand));
            show_help();
        }
    }
    Ok(false)
}

fn show_help() {
    crate::shell::help::print_topic_help("user");
}

fn create(tokens: &[&str]) {
    let Some(name) = tokens.get(1) else {
        print_error(&t!(
            "cmd.user.name_required",
            "create <username> [password]"
        ));
        return;
    };
    let password = match tokens.get(2) {
        Some(password) => Some((*password).to_string()),
        None => match prompt_new_password(name) {
            Some(password) => password,
            None => return,
        },
    };
    match backend::backend().create(name, password.as_deref()) {
        Ok(()) => {
            print_success(&t!("cmd.user.created_named", name));
            if password.is_none() {
                print_info(&t!("cmd.user.no_password_hint", name));
            }
        }
        Err(error) => print_user_error(error, name),
    }
}

/// Read a password without echo on a terminal; from a pipe (or `-c` input),
/// read one line so scripts can answer the prompt.
fn read_password(prompt: &str) -> Result<String> {
    if std::io::stdin().is_terminal() {
        return rpassword::prompt_password(prompt).map_err(|e| anyhow::anyhow!("{}", e));
    }
    print!("{}", prompt);
    std::io::stdout().flush()?;
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    Ok(input.trim_end_matches(['\n', '\r']).to_string())
}

/// Ask for the password twice when `user create` was called without one.
///
/// `Some(None)` means the account is created without a password (confirmed by
/// the caller here); `None` means the command was cancelled or failed.
fn prompt_new_password(name: &str) -> Option<Option<String>> {
    let password = match read_password(&t!("cmd.user.password_prompt")) {
        Ok(password) => password,
        Err(_) => {
            print_error(&t!("cmd.user.password_empty", name));
            return None;
        }
    };
    if password.is_empty() {
        return confirm_no_password(name).then_some(None);
    }
    let retyped = match read_password(&t!("cmd.user.retype_prompt")) {
        Ok(retyped) => retyped,
        Err(_) => {
            print_error(&t!("cmd.user.password_empty", name));
            return None;
        }
    };
    if password != retyped {
        print_error(&t!("cmd.user.password_mismatch", name));
        return None;
    }
    Some(Some(password))
}

/// A blank password means "no password": confirm before creating an account
/// that cannot log in until one is set.
fn confirm_no_password(name: &str) -> bool {
    print_info(&t!("cmd.user.no_password_warning", name));
    match crate::utils::interactive::prompt_yes_no(&t!("cmd.user.confirm_no_password", name), false)
    {
        Ok(true) => true,
        Ok(false) | Err(_) => {
            print_info(&t!("cmd.user.cancel_create", name));
            false
        }
    }
}

/// `user login <username>`: verify the password with the OS.
fn login(tokens: &[&str]) -> Result<()> {
    let Some(name) = tokens.get(1) else {
        print_error(&t!("cmd.user.name_required", "login <username>"));
        return Ok(());
    };
    let active = backend::backend();
    // Fail before asking for a password when the OS cannot answer at all.
    if let Err(error) = active.can_verify(name) {
        print_user_error(error, name);
        return Ok(());
    }
    let password = match read_password(&t!("cmd.user.password_prompt")) {
        Ok(password) => password,
        Err(_) => {
            print_error(&t!("cmd.user.login_cancelled", name));
            return Ok(());
        }
    };
    match active.login(name, &password) {
        Ok(()) => print_success(&t!("cmd.user.logged_in", name)),
        Err(error) => print_user_error(error, name),
    }
    Ok(())
}

fn list(tokens: &[&str]) {
    let all = has_flag(tokens, "--all") || has_flag(tokens, "-a");
    let active = backend::backend();
    let rows = match active.list(all) {
        Ok(rows) => rows,
        Err(error) => {
            print_user_error(error, "");
            return;
        }
    };
    if active.kind() == BackendKind::Os && store::has_legacy_users() {
        print_info(&t!("cmd.user.legacy_notice"));
    }
    if rows.is_empty() {
        print_info(&t!("cmd.user.list_empty"));
        return;
    }
    println!();
    println!(
        "  {:<16} {:<8} {:<25} {:<5} {:<6} {}",
        t!("cmd.user.col_user"),
        t!("cmd.user.col_uid"),
        t!("cmd.user.col_last_login"),
        t!("cmd.user.col_sudo"),
        t!("cmd.user.col_locked"),
        t!("cmd.user.col_home"),
    );
    for row in rows {
        print_row(&row);
    }
    println!();
}

fn print_row(row: &AccountRow) {
    let uid = if row.uid.is_empty() { "-" } else { &row.uid };
    let last_login = row
        .last_login
        .clone()
        .unwrap_or_else(|| t!("cmd.user.never"));
    let home = row.home.clone().unwrap_or_else(|| "-".to_string());
    println!(
        "  {:<16} {:<8} {:<25} {:<5} {:<6} {}",
        row.name,
        uid,
        last_login,
        on_off(row.admin),
        on_off(row.locked),
        home
    );
}

fn delete(tokens: &[&str]) -> Result<()> {
    let Some(name) = first_operand(tokens) else {
        print_error(&t!(
            "cmd.user.name_required",
            "delete|rm|remove <username> [--purge]"
        ));
        return Ok(());
    };
    let purge = has_flag(tokens, "--purge");
    let active = backend::backend();
    match active.exists(name) {
        Ok(true) => {}
        Ok(false) => {
            print_error(&t!("cmd.user.not_found", name));
            return Ok(());
        }
        Err(error) => {
            print_user_error(error, name);
            return Ok(());
        }
    }
    if purge {
        print_info(&t!("cmd.user.purge_warning", name));
    }
    if !crate::utils::interactive::prompt_yes_no(&t!("cmd.user.confirm_delete", name), false)? {
        print_info(&t!("cmd.user.cancel_delete", name));
        return Ok(());
    }
    match active.delete(name, purge) {
        Ok(()) => print_success(&t!("cmd.user.deleted", name)),
        Err(error) => print_user_error(error, name),
    }
    Ok(())
}

fn toggle(tokens: &[&str], what: Toggle) {
    let usage = match what {
        Toggle::Sudo => "supow <username> on|off",
        Toggle::Lock => "lock <username> on|off",
    };
    let Some(name) = tokens.get(1) else {
        print_error(&t!("cmd.user.name_required", usage));
        return;
    };
    let Some(state) = tokens.get(2) else {
        print_error(&t!("cmd.user.state_required", usage));
        return;
    };
    let Some(on) = parse_state(state) else {
        print_error(&t!("cmd.user.state_invalid", state));
        return;
    };
    let active = backend::backend();
    let result = match what {
        Toggle::Sudo => active.set_admin(name, on),
        Toggle::Lock => active.set_locked(name, on),
    };
    match result {
        Ok(()) => {
            let message = match (what, on) {
                (Toggle::Sudo, true) => t!("cmd.user.sudo_on", name),
                (Toggle::Sudo, false) => t!("cmd.user.sudo_off", name),
                (Toggle::Lock, true) => t!("cmd.user.lock_on", name),
                (Toggle::Lock, false) => t!("cmd.user.lock_off", name),
            };
            print_success(&message);
        }
        Err(error) => print_user_error(error, name),
    }
}

/// Create OS accounts from the legacy `users.toml`, then archive that file.
fn migrate(tokens: &[&str]) -> Result<()> {
    let dry_run = has_flag(tokens, "--dry-run");
    let active = backend::backend();
    if active.kind() == BackendKind::Local {
        print_error(&t!("cmd.user.migrate_local"));
        return Ok(());
    }
    let users = match store::list_users() {
        Ok(users) => users,
        Err(error) => {
            print_user_error(error, "");
            return Ok(());
        }
    };
    if users.is_empty() {
        print_info(&t!("cmd.user.migrate_empty"));
        return Ok(());
    }

    let mut created = 0usize;
    let mut failed = 0usize;
    for (name, account) in users {
        match active.exists(&name) {
            Ok(true) => print_info(&t!("cmd.user.migrate_exists", name)),
            Ok(false) if dry_run => {
                print_info(&t!("cmd.user.migrate_would", name));
                created += 1;
            }
            Ok(false) => match active.create(&name, Some(&account.password)) {
                Ok(()) => {
                    if account.sudo {
                        let _ = active.set_admin(&name, true);
                    }
                    if account.locked {
                        let _ = active.set_locked(&name, true);
                    }
                    print_success(&t!("cmd.user.migrate_created", name));
                    created += 1;
                }
                Err(error) => {
                    print_user_error(error, &name);
                    failed += 1;
                }
            },
            Err(error) => {
                print_user_error(error, &name);
                failed += 1;
            }
        }
    }

    if !dry_run && failed == 0 {
        let path = store::store_path();
        let archived = path.with_extension("toml.migrated");
        match std::fs::rename(&path, &archived) {
            Ok(()) => print_success(&t!("cmd.user.migrate_archived", archived.display())),
            Err(error) => print_error(&t!("cmd.user.io", error)),
        }
    }
    print_info(&t!("cmd.user.migrate_summary", created, failed));
    Ok(())
}

/// `on`/`off` (case-insensitive) for the toggle subcommands.
fn parse_state(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

fn on_off(value: bool) -> String {
    if value {
        t!("cmd.user.on")
    } else {
        t!("cmd.user.off")
    }
}

fn has_flag(tokens: &[&str], flag: &str) -> bool {
    tokens
        .iter()
        .skip(1)
        .any(|token| token.eq_ignore_ascii_case(flag))
}

fn first_operand<'a>(tokens: &'a [&'a str]) -> Option<&'a str> {
    tokens
        .iter()
        .skip(1)
        .find(|token| !token.starts_with('-'))
        .copied()
}

fn print_user_error(error: UserError, name: &str) {
    match error {
        UserError::InvalidName => print_error(&t!("cmd.user.invalid_name", name)),
        UserError::Exists => print_error(&t!("cmd.user.exists", name)),
        UserError::NotFound => print_error(&t!("cmd.user.not_found", name)),
        UserError::InvalidPassword => print_error(&t!("cmd.user.invalid_password", name)),
        UserError::Locked => print_error(&t!("cmd.user.locked", name, name)),
        UserError::NoPassword => print_error(&t!("cmd.user.no_password_account", name)),
        UserError::NeedsRoot => print_error(&t!("cmd.user.login_needs_root")),
        UserError::WrongPassword => print_error(&t!("cmd.user.wrong_password", name)),
        UserError::PermissionDenied => print_error(&t!("cmd.user.permission_denied")),
        UserError::Unsupported(message) => print_error(&t!("cmd.user.unsupported", message)),
        UserError::Backend(message) => print_error(&t!("cmd.user.backend_error", message)),
        UserError::Io(message) => print_error(&t!("cmd.user.io", message)),
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "user",
    aliases: &[],
    help_topic: Some("user"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: true,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_user),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_on_off_case_insensitively() {
        assert_eq!(parse_state("on"), Some(true));
        assert_eq!(parse_state("ON"), Some(true));
        assert_eq!(parse_state("Off"), Some(false));
        assert_eq!(parse_state("yes"), None);
        assert_eq!(parse_state(""), None);
    }

    #[test]
    fn flags_and_operands_are_separated() {
        let tokens = ["delete", "--purge", "alice"];
        assert_eq!(first_operand(&tokens), Some("alice"));
        assert!(has_flag(&tokens, "--purge"));
        assert!(!has_flag(&tokens, "--all"));
    }
}
