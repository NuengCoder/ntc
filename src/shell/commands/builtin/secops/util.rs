//! Shared helpers for the `secops` shell: command execution, the current
//! user, elevation state and text cleanup.

use std::process::Command;

/// Run a helper binary and return its trimmed stdout.
///
/// Windows children start without a console window. A non-zero exit returns
/// the first useful line of stderr (or stdout) as the error.
pub(super) fn run(exe: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("cannot run {}: {}", exe, e))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let detail = stderr.trim();
        let first = stdout
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("");
        let reason = if !detail.is_empty() {
            detail
        } else if !first.is_empty() {
            first
        } else {
            "no output"
        };
        // Keep the message on one clean line: OS tools mix CRLF and blanks.
        let reason = reason.split_whitespace().collect::<Vec<_>>().join(" ");
        return Err(format!("{} failed: {}", exe, reason));
    }
    Ok(stdout.trim_end().to_string())
}

/// Name of the account running this process.
pub(super) fn current_user() -> String {
    for key in ["USERNAME", "USER", "LOGNAME"] {
        if let Ok(name) = std::env::var(key) {
            if !name.trim().is_empty() {
                return name;
            }
        }
    }
    "unknown".to_string()
}

/// True when the process holds administrator (Windows) or root (Unix) rights.
pub(super) fn is_elevated() -> bool {
    if cfg!(windows) {
        // High integrity level token (S-1-16-12288) is an elevated admin.
        run("whoami", &["/groups"])
            .map(|text| text.contains("S-1-16-12288"))
            .unwrap_or(false)
    } else {
        run("id", &["-u"])
            .map(|text| text.trim() == "0")
            .unwrap_or(false)
    }
}

/// Split text into trimmed, non-empty lines and cap the result.
pub(super) fn lines(text: &str, max: usize) -> Vec<String> {
    let mut out: Vec<String> = text
        .lines()
        .map(|line| line.trim_end().to_string())
        .filter(|line| !line.trim().is_empty())
        .collect();
    if out.len() > max {
        let extra = out.len() - max;
        out.truncate(max);
        out.push(format!("... {} more line(s)", extra));
    }
    out
}

/// Keep the last `n` non-empty lines (newest log lines come last).
pub(super) fn tail(text: &str, n: usize) -> Vec<String> {
    let all: Vec<String> = text
        .lines()
        .map(|line| line.trim_end().to_string())
        .filter(|line| !line.trim().is_empty())
        .collect();
    let start = all.len().saturating_sub(n);
    all[start..].to_vec()
}

/// Remove ANSI SGR escape sequences from captured command output so a report
/// file never contains terminal colour codes.
pub(super) fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_ansi_keeps_plain_text() {
        let coloured = "\u{1b}[31mRED\u{1b}[0m plain";
        assert_eq!(strip_ansi(coloured), "RED plain");
    }

    #[test]
    fn tail_keeps_the_newest_lines() {
        assert_eq!(tail("a\nb\nc\n\n", 2), vec!["b".to_string(), "c".to_string()]);
    }

    #[test]
    fn lines_caps_and_reports_the_rest() {
        let out = lines("a\nb\nc\n", 2);
        assert_eq!(out[0], "a");
        assert_eq!(out[1], "b");
        assert!(out[2].contains("1 more"));
    }
}
