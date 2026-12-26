use std::collections::HashMap;

pub(crate) fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.user.create".into(),
        "user create <username> [password] ## Create an operating-system account; prompts for the password when omitted and asks before creating it without one (fails if it exists)"
            .into(),
    );
    m.insert(
        "help.user.delete".into(),
        "user delete|rm|remove <username> [--purge] ## Delete an OS account after a [y/N] prompt; --purge also removes the home directory"
            .into(),
    );
    m.insert(
        "help.user.example1".into(),
        "user create alice ## Create alice and enter her password at the prompts".into(),
    );
    m.insert(
        "help.user.example2".into(),
        "user ls ## Show every account with UID, last login, admin power and lock state".into(),
    );
    m.insert(
        "help.user.help".into(),
        "user help ## Show this help".into(),
    );
    m.insert(
        "help.user.list".into(),
        "user ls | list [--all] ## Show username, UID, last login, sudo, lock and home (--all includes system accounts)"
            .into(),
    );
    m.insert(
        "help.user.lock".into(),
        "user lock <username> on|off ## Disable or enable OS logon for an account".into(),
    );
    m.insert(
        "help.user.login".into(),
        "user login <username> ## Verify the password with the operating system (another account's password needs root)"
            .into(),
    );
    m.insert(
        "help.user.migrate".into(),
        "user migrate [--dry-run] ## Create OS accounts from the legacy users.toml, then archive it"
            .into(),
    );
    m.insert(
        "help.user.note".into(),
        "Real operating-system accounts - managing them requires root/Administrator; login needs no elevation."
            .into(),
    );
    m.insert(
        "help.user.supow".into(),
        "user supow <username> on|off ## Add or remove administrator group membership".into(),
    );
    m.insert("help.user.title".into(), "USER:".into());
    m.insert("help.user.example3".into(), "user login alice ## Verify a password with the OS".into());
    m.insert("help.user.example4".into(), "user delete alice --purge ## Delete the account and home folder".into());
    m.insert("help.user.example5".into(), "user supow alice on ## Add alice to administrators".into());
    m.insert("help.user.example6".into(), "user lock alice on ## Disable logon for alice".into());
    m.insert("help.user.example7".into(), "user migrate --dry-run ## Preview migration from users.toml".into());
}
