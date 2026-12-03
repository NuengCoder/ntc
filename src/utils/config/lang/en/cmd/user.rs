use std::collections::HashMap;

pub(crate) fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.user.admin_only".into(),
        "The user command manages the operating system's local accounts and must run as root or Administrator."
            .into(),
    );

    m.insert(
        "cmd.user.cancel_create".into(),
        "Cancelled - user '{}' was not created.".into(),
    );

    m.insert(
        "cmd.user.cancel_delete".into(),
        "Cancelled - user '{}' was not deleted.".into(),
    );

    m.insert("cmd.user.col_home".into(), "HOME".into());

    m.insert("cmd.user.col_last_login".into(), "LAST LOGIN".into());

    m.insert("cmd.user.col_locked".into(), "LOCKED".into());

    m.insert("cmd.user.col_sudo".into(), "SUDO".into());

    m.insert("cmd.user.col_uid".into(), "UID".into());

    m.insert("cmd.user.col_user".into(), "USERNAME".into());

    m.insert(
        "cmd.user.confirm_no_password".into(),
        "Are you sure you want to create user '{}' without a password?".into(),
    );

    m.insert("cmd.user.confirm_delete".into(), "Delete user '{}'?".into());

    m.insert("cmd.user.created_named".into(), "Created user '{}'.".into());

    m.insert("cmd.user.deleted".into(), "Deleted user '{}'.".into());

    m.insert(
        "cmd.user.exists".into(),
        "User '{}' already exists - nothing was created.".into(),
    );

    m.insert(
        "cmd.user.invalid_name".into(),
        "'{}' is not a valid username for this system.".into(),
    );

    m.insert(
        "cmd.user.invalid_password".into(),
        "Password must be 1-128 characters with no control characters - user '{}' was not created."
            .into(),
    );

    m.insert("cmd.user.io".into(), "User store error: {}".into());

    m.insert(
        "cmd.user.legacy_notice".into(),
        "Legacy ntc accounts found - run 'user migrate' to create them as OS accounts.".into(),
    );

    m.insert("cmd.user.list_empty".into(), "No accounts found.".into());

    m.insert(
        "cmd.user.locked".into(),
        "User '{}' is locked - unlock it with 'user lock {} off'.".into(),
    );

    m.insert(
        "cmd.user.login_cancelled".into(),
        "Login cancelled - no password was read for '{}'.".into(),
    );

    m.insert(
        "cmd.user.login_needs_root".into(),
        "Only root can verify another account's password - run ntc as root, or log in as the account's own user."
            .into(),
    );

    m.insert(
        "cmd.user.logged_in".into(),
        "Password verified for user '{}'.".into(),
    );

    m.insert("cmd.user.lock_off".into(), "Unlocked user '{}'.".into());

    m.insert("cmd.user.lock_on".into(), "Locked user '{}'.".into());

    m.insert(
        "cmd.user.migrate_archived".into(),
        "Legacy account file moved to {}.".into(),
    );

    m.insert(
        "cmd.user.migrate_created".into(),
        "Migrated user '{}'.".into(),
    );

    m.insert(
        "cmd.user.migrate_empty".into(),
        "No legacy ntc accounts to migrate.".into(),
    );

    m.insert(
        "cmd.user.migrate_exists".into(),
        "User '{}' already exists - skipped.".into(),
    );

    m.insert(
        "cmd.user.migrate_local".into(),
        "Migration needs the OS account backend (unset NTC_USER_BACKEND=local).".into(),
    );

    m.insert(
        "cmd.user.migrate_summary".into(),
        "Migration finished: {} created, {} failed.".into(),
    );

    m.insert(
        "cmd.user.migrate_would".into(),
        "Would create user '{}'.".into(),
    );

    m.insert(
        "cmd.user.name_required".into(),
        "Missing username - usage: user {}".into(),
    );

    m.insert("cmd.user.never".into(), "never".into());

    m.insert(
        "cmd.user.no_password_account".into(),
        "User '{}' has no password - set one before logging in.".into(),
    );

    m.insert(
        "cmd.user.no_password_hint".into(),
        "No password is set for '{}' - logging in and unlocking stay blocked until one is set."
            .into(),
    );

    m.insert(
        "cmd.user.no_password_warning".into(),
        "No password given - account '{}' will have no password and cannot log in until one is set."
            .into(),
    );

    m.insert("cmd.user.not_found".into(), "User '{}' not found.".into());

    m.insert("cmd.user.off".into(), "off".into());

    m.insert("cmd.user.on".into(), "on".into());

    m.insert(
        "cmd.user.password_empty".into(),
        "Password cannot be empty - user '{}' was not created.".into(),
    );

    m.insert(
        "cmd.user.password_mismatch".into(),
        "Passwords do not match - user '{}' was not created.".into(),
    );

    m.insert("cmd.user.password_prompt".into(), "password: ".into());

    m.insert(
        "cmd.user.permission_denied".into(),
        "Permission denied - run ntc as root or Administrator.".into(),
    );

    m.insert(
        "cmd.user.purge_warning".into(),
        "This also removes the home directory of '{}'.".into(),
    );

    m.insert("cmd.user.retype_prompt".into(), "retypepw: ".into());

    m.insert(
        "cmd.user.state_invalid".into(),
        "'{}' is not a state - use on or off.".into(),
    );

    m.insert(
        "cmd.user.state_required".into(),
        "Missing on|off - usage: user {}".into(),
    );

    m.insert(
        "cmd.user.sudo_off".into(),
        "Sudo power turned off for user '{}'.".into(),
    );

    m.insert(
        "cmd.user.sudo_on".into(),
        "Sudo power turned on for user '{}'.".into(),
    );

    m.insert(
        "cmd.user.unknown_subcommand".into(),
        "Unknown user subcommand '{}'.".into(),
    );

    m.insert(
        "cmd.user.unsupported".into(),
        "This system cannot manage OS accounts: {}".into(),
    );

    m.insert(
        "cmd.user.backend_error".into(),
        "Account operation failed: {}".into(),
    );

    m.insert(
        "cmd.user.wrong_password".into(),
        "Wrong password for user '{}'.".into(),
    );
}
