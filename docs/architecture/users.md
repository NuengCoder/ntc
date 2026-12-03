# User accounts

`user` manages the operating system's local accounts. The command keeps one
interface while the account database is chosen per platform behind
`UserBackend` in `src/shell/commands/builtin/user/backend/`.

## Backends

| Platform | Module | Underlying API |
| --- | --- | --- |
| Windows | `backend/windows.rs` | `NetUserAdd`, `NetUserDel`, `NetUserGetInfo`, `NetUserEnum`, `NetUserSetInfo` (level 1008) and `NetLocalGroup*Members`; `LogonUserW` for password verification |
| Linux and other Unix | `backend/unix.rs` | `useradd`, `chpasswd` (password on stdin), `usermod -L/-U`, `usermod -aG`, `gpasswd -d`, `userdel`; `/etc/passwd`, `/etc/shadow`, `/etc/group`; PAM for login |
| macOS | `backend/macos.rs` | `sysadminctl`, `dscl`, `dseditgroup`, `id`; PAM for login |
| Android, or `NTC_USER_BACKEND=local` | `backend/local.rs` | ntc's TOML list in `~/.config/ntc/user/users.toml` |

`backend()` in `backend/mod.rs` picks the implementation. An OS failure is
reported as-is; ntc never silently writes to the local list after an OS call
fails. `NTC_USER_BACKEND=local` exists for recovery and tests.

## Command mapping

| Command | OS effect |
| --- | --- |
| `user create <name> [password]` | Creates a local account and sets its password. Without an argument the password is prompted twice; a blank first answer asks `[y/N]` and then creates the account with no password. |
| `user ls [--all]` | Lists regular accounts (UID >= 1000, or the platform equivalent); `--all` includes system accounts. |
| `user delete\|rm\|remove <name> [--purge]` | Deletes the account after `[y/N]`. The home directory is kept unless `--purge` is passed. |
| `user supow <name> on\|off` | Adds or removes administrator membership (`sudo`/`wheel`, `Administrators`, `admin`). |
| `user lock <name> on\|off` | Disables or enables logon for the account. On Linux, `usermod -L` only locks the password; SSH keys may still work. |
| `user login <name>` | Verifies the password with `LogonUserW` or PAM. No session is opened and nothing is stored. On Unix another account's password can only be checked as root, which is reported before the prompt. |
| `user migrate [--dry-run]` | Creates OS accounts from legacy `users.toml` entries, applies `sudo`/`lock`, then renames the file to `users.toml.migrated`. |

Management verbs require root/Administrator. `login` and `help` do not.

## What `user ls` can show

OS accounts expose no plaintext password, so the earlier `PASSWORD` column was
replaced with `UID` and `HOME`. `LAST LOGIN` comes from the OS: `NetUserEnum`
level 3 on Windows and `lastlog` on Linux. `SUDO` is group membership and
`LOCKED` is the OS account flag.

The local backend fills `UID`/`HOME` with `-`.

## Security notes

- Passwords never go through a shell; `chpasswd` reads stdin and the Windows
  calls take UTF-16 buffers. macOS `sysadminctl` is the exception: it only
  accepts the password as an argument, which is visible to `ps`.
- `--purge` is opt-in and prints the account name before the confirmation.
- The legacy TOML file held plaintext passwords; `user migrate` archives it
  rather than deleting it, so review `users.toml.migrated` and remove it after
  a successful migration.
- Unix `login` verification needs a build with the `os-login` feature (on by
  default), which links `libpam`. Builds without it report that verification is
  unavailable instead of accepting any password.
- PAM reaches `/etc/shadow` through the setuid `unix_chkpwd` helper, and that
  helper only answers for the invoking account. `user login <other>` therefore
  reports "only root can verify another account's password" instead of asking
  for a password it would have to reject. The same check runs inside the backend,
  so a direct API call is refused too.
- An account created without a password (`!` in `/etc/shadow`) is reported as
  having none: `login` and `lock ... off` both refuse, because `usermod -U`
  would leave an empty password field, which allows logging in with no password.

## Testing

- Unit tests cover name rules, error mapping, timestamps and the TOML adapter.
- Real account creation is elevation-only and is not part of the default test
  run. On Windows, an elevated shell is required; on Linux/WSL run the binary
  as root and use disposable `ntc-test-*` accounts.
- `cargo ndk --target aarch64-linux-android --platform 26 build` must keep
  working: Android compiles only the local backend.
