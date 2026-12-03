//! Password verification through PAM (Unix `os-login` builds).

use crate::shell::commands::builtin::user::store::UserError;

/// Authenticate `name` with `password` against the `login` PAM service.
///
/// Only the authentication stage runs; no session is opened and no state is
/// kept afterwards.
pub(crate) fn verify(name: &str, password: &str) -> Result<(), UserError> {
    let mut client = pam::Client::with_password("login")
        .map_err(|error| UserError::Backend(format!("PAM: {error}")))?;
    client.conversation_mut().set_credentials(name, password);
    match client.authenticate() {
        Ok(()) => Ok(()),
        // A wrong password is only one of the ways PAM can refuse: report the
        // rest instead of blaming the password.
        Err(pam::PamError(code)) => Err(match code {
            pam::PamReturnCode::Auth_Err => UserError::WrongPassword,
            pam::PamReturnCode::User_Unknown => UserError::NotFound,
            pam::PamReturnCode::MaxTries
            | pam::PamReturnCode::Acct_Expired
            | pam::PamReturnCode::Cred_Expired => UserError::Locked,
            other => UserError::Backend(format!("PAM: {}", pam::PamError(other))),
        }),
    }
}
