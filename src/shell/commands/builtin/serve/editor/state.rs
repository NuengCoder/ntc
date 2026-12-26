//! Shared server state for `serve editor`.
//!
//! Everything that needs to know the workspace root, whether the bind is
//! loopback-only, or which auth token was issued lives here. The state is
//! created once per `serve editor` invocation and shared (via `Arc`) by every
//! connection thread.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde_json::Value;

/// A structured API error; `status` is the HTTP status code and `message`
/// is serialized as `{ "error": message }`.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
}

impl ApiError {
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(400, message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(403, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(404, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(409, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(500, message)
    }
}

pub type ApiResult = Result<Value, ApiError>;

/// `--auth user:pass` configuration. The expected Basic header is
/// precomputed so auth checks stay allocation-light.
#[derive(Debug, Clone)]
pub struct AuthConfig {
    // Kept for diagnostics/tests; the request path only needs the precomputed
    // Basic header and session token.
    #[allow(dead_code)]
    pub user: String,
    #[allow(dead_code)]
    pub pass: String,
    pub expected_basic: String,
    pub token: String,
}

/// Live state of one `serve editor` instance.
pub struct EditorServer {
    root: Mutex<PathBuf>,
    pub local_only: bool,
    pub auth: Option<AuthConfig>,
    pub shutdown: AtomicBool,
    pub terminals: Mutex<Vec<super::ws::WsWriter>>,
}

impl EditorServer {
    pub fn new(root: PathBuf, local_only: bool, auth: Option<AuthConfig>) -> Self {
        Self {
            root: Mutex::new(root),
            local_only,
            auth,
            shutdown: AtomicBool::new(false),
            terminals: Mutex::new(Vec::new()),
        }
    }

    pub fn root(&self) -> PathBuf {
        self.root
            .lock()
            .map(|r| r.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    pub fn set_root(&self, path: PathBuf) {
        if let Ok(mut root) = self.root.lock() {
            *root = path;
        }
    }

    /// Refuse local-only operations when the service was bound to a
    /// non-loopback address.
    pub fn require_local(&self) -> Result<(), ApiError> {
        if self.local_only {
            Ok(())
        } else {
            Err(ApiError::forbidden(crate::t!(
                "cmd.serve.editor_local_only"
            )))
        }
    }

    pub fn register_terminal(&self, writer: super::ws::WsWriter) {
        if let Ok(mut list) = self.terminals.lock() {
            list.retain(|w| !w.is_closed());
            if list.len() < 64 {
                list.push(writer);
            }
        }
    }

    /// Best-effort close of every live terminal socket during shutdown.
    pub fn close_terminals(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
        if let Ok(mut list) = self.terminals.lock() {
            for writer in list.drain(..) {
                writer.close_transport();
            }
        }
    }
}

/// Canonicalize a workspace root; kept here so CLI and tests agree.
pub fn canonical_dir(path: &Path) -> std::io::Result<PathBuf> {
    let canon = std::fs::canonicalize(path)?;
    if canon.is_dir() {
        Ok(canon)
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not a directory",
        ))
    }
}
