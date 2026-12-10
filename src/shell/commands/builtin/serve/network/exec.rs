//! Running a local program for the browser bench.
//!
//! The probes behind `serve network` that are not ntc engines of their own
//! (`ping`, `trace`, `nmap`, …) are the platform tools the shell already
//! delegates to. They are started exactly the same way — same program, same
//! argv — but with piped output, because the page has no console to inherit.
//!
//! Nothing here goes through a shell: the program is spawned directly with an
//! argument vector, so a value typed into the page can never turn into a
//! second command.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Output cap for one run: a scanner can talk for a long time.
pub(crate) const MAX_OUTPUT: usize = 256 * 1024;

/// One finished run.
pub(crate) struct Run {
    pub(crate) program: String,
    pub(crate) argv: Vec<String>,
    /// stdout and stderr, in arrival order, with ANSI escapes removed.
    pub(crate) output: String,
    pub(crate) exit: i32,
    pub(crate) elapsed_ms: u64,
    pub(crate) truncated: bool,
}

/// Run `program` with `args`, capturing its output until it exits or `timeout`
/// passes. A timeout kills the child and reports what it had printed.
pub(crate) fn capture(
    program: &str,
    args: &[String],
    timeout: Duration,
) -> std::result::Result<Run, String> {
    let started = Instant::now();
    let mut child = Command::new(program)
        .args(args)
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{}", e))?;

    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let out_handle = std::thread::spawn(move || read_capped(stdout.as_mut()));
    let err_handle = std::thread::spawn(move || read_capped(stderr.as_mut()));

    let deadline = started + timeout;
    let mut exit = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                exit = Some(status.code().unwrap_or(0));
                break;
            }
            Ok(None) => {}
            Err(_) => break,
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }

    let (out, out_cut) = out_handle.join().unwrap_or_default();
    let (err, err_cut) = err_handle.join().unwrap_or_default();
    let mut text = String::from_utf8_lossy(&out).into_owned();
    if !err.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&String::from_utf8_lossy(&err));
    }

    Ok(Run {
        program: program.to_string(),
        argv: args.to_vec(),
        output: strip_ansi(&text).trim_end().to_string(),
        exit: exit.unwrap_or(-1),
        elapsed_ms: started.elapsed().as_millis() as u64,
        truncated: out_cut || err_cut,
    })
}

fn read_capped(reader: Option<&mut impl std::io::Read>) -> (Vec<u8>, bool) {
    use std::io::Read;
    let Some(reader) = reader else {
        return (Vec::new(), false);
    };
    let mut buf = Vec::new();
    let mut limited = reader.take(MAX_OUTPUT as u64);
    let _ = limited.read_to_end(&mut buf);
    // One extra byte tells us the cap was hit without keeping the rest.
    let mut probe = [0u8; 1];
    let cut = matches!(limited.read(&mut probe), Ok(1));
    (buf, cut)
}

/// Drop ANSI escape sequences: the page renders plain text.
pub(crate) fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    for c in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    for c in chars.by_ref() {
                        if c == '\u{7}' {
                            break;
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        out.push(ch);
    }
    out
}

/// Where a program lives, if it is installed. `None` is the normal answer for
/// a tool the user never installed, and the page says so.
pub(crate) fn locate(binary: &str) -> Option<String> {
    which::which(binary)
        .ok()
        .map(|path| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_sequences_are_stripped() {
        assert_eq!(strip_ansi("\u{1b}[31mred\u{1b}[0m text"), "red text");
        assert_eq!(strip_ansi("plain"), "plain");
    }

    #[test]
    fn a_missing_program_is_an_error_not_a_panic() {
        let error = capture("ntc-no-such-binary-xyzzy", &[], Duration::from_millis(500));
        assert!(error.is_err());
    }

    #[test]
    fn capture_returns_output_and_exit() {
        // `where`-style probing of a real shell builtin would vary per OS;
        // `echo` exists everywhere this ships.
        let (program, args) = if cfg!(windows) {
            ("cmd", vec!["/C".to_string(), "echo hi".to_string()])
        } else {
            ("echo", vec!["hi".to_string()])
        };
        let run = capture(program, &args, Duration::from_secs(10)).expect("run");
        assert_eq!(run.exit, 0);
        assert!(run.output.contains("hi"), "output: {}", run.output);
        assert!(!run.truncated);
    }
}
