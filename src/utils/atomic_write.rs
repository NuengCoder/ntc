//! Crash-safe file writes.
//!
//! A config file must never be left truncated: a process killed between
//! `File::create` and the last byte would otherwise leave a 0-byte or partial
//! file that the next run cannot parse. Writing to a sibling temp file and
//! renaming it over the destination is atomic on every platform ntc supports
//! (Rust's `fs::rename` maps to `MoveFileExW(REPLACE_EXISTING)` on Windows).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Keeps two writes in the same process from picking the same temp name.
static SERIAL: AtomicU64 = AtomicU64::new(0);

fn temp_path(path: &Path) -> PathBuf {
    let seq = SERIAL.fetch_add(1, Ordering::Relaxed);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("ntc.tmp");
    path.with_file_name(format!("{}.{}.{}.tmp", name, std::process::id(), seq))
}

/// Write `bytes` to `path`, replacing any existing file atomically.
///
/// The parent directory must exist. On failure the temp file is removed and
/// the destination is left untouched.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = temp_path(path);
    let result = (|| {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// [`write_atomic`] for text.
pub(crate) fn write_atomic_str(path: &Path, text: &str) -> std::io::Result<()> {
    write_atomic(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ntc-atomic-{}-{}-{}",
            tag,
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn writes_a_new_file() {
        let dir = temp_dir("new");
        let path = dir.join("a.txt");
        write_atomic_str(&path, "hello").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn replaces_an_existing_file() {
        let dir = temp_dir("replace");
        let path = dir.join("a.txt");
        fs::write(&path, "old content that is longer").unwrap();
        write_atomic_str(&path, "new").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn leaves_no_temp_file_behind() {
        let dir = temp_dir("clean");
        let path = dir.join("a.txt");
        write_atomic_str(&path, "body").unwrap();
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temp files left: {leftovers:?}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_parent_is_an_error_and_writes_nothing() {
        let dir = temp_dir("noparent");
        let path = dir.join("missing").join("a.txt");
        assert!(write_atomic_str(&path, "body").is_err());
        assert!(!path.exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
