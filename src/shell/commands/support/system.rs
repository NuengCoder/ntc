//! System-command execution: spawn, capture, Ctrl-C handling and shutdown
//! flags shared by the fallback dispatcher and `run`/`scr`/`ran`.

use crate::config::Config;
use crate::output::{print_error, print_info, print_success, print_warning};
use crate::t;
use anyhow::Result;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

/// Execute a system command
pub(crate) fn execute_system_command(cmd: &str, cwd: &Path) -> Result<bool> {
    let info_enabled = Config::global_get_exec_info_enabled();
    let show_info = !crate::shell::pipeline::is_quiet() && info_enabled;
    if show_info {
        print_info(&format!("Executing: {}", cmd));
        println!();
    }

    let status = run_system_command(cmd, cwd);
    if show_info {
        println!();
    }

    match status {
        Ok(exit_status) => {
            if exit_status.success() {
                if show_info {
                    print_success(&t!("cmd.completed"));
                }
            } else {
                // Non-zero exit counts as a failure for `&&` / `||`.
                crate::shell::pipeline::mark_failed();
                if info_enabled {
                    match exit_status.code() {
                        Some(code) => print_error(&format!("Command exited with code: {}", code)),
                        None => print_warning(&t!("cmd.terminated")),
                    }
                }
            }
            Ok(false)
        }
        Err(e) => {
            crate::shell::pipeline::mark_failed();
            print_error(&format!("Failed to execute command: {}", e));
            Ok(false)
        }
    }
}

static CHILD_PID: AtomicU32 = AtomicU32::new(0);

static SHUTDOWN_FLAGS: Mutex<Vec<Arc<AtomicBool>>> = Mutex::new(Vec::new());

pub fn register_shutdown_flag(flag: Arc<AtomicBool>) {
    if let Ok(mut v) = SHUTDOWN_FLAGS.lock() {
        v.push(flag);
    }
}

pub fn unregister_shutdown_flag(flag: &Arc<AtomicBool>) {
    if let Ok(mut v) = SHUTDOWN_FLAGS.lock() {
        v.retain(|f| !Arc::ptr_eq(f, flag));
    }
}

pub fn init_ctrlc_handler() {
    use std::sync::atomic::AtomicBool;
    static INIT: AtomicBool = AtomicBool::new(false);
    if INIT.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = ctrlc::set_handler(move || {
        // In `ntc ps`, Ctrl-C drops the PowerShell host (state is lost, the
        // next command starts a fresh one) so a runaway command can always
        // be aborted.
        if crate::shell::ext_complete::ps_mode_active() {
            crate::shell::ext_complete::kill_host();
        } else if crate::shell::ext_complete::bash_mode_active() {
            // Same contract for the integrated bash host: state is lost, the
            // next command starts a fresh shell.
            crate::shell::ext_complete::bash_kill_host();
        } else if crate::shell::ext_complete::zsh_mode_active() {
            // Same contract for the integrated zsh host on macOS.
            crate::shell::ext_complete::zsh_kill_host();
        }
        let pid = CHILD_PID.load(Ordering::SeqCst);
        if pid > 0 {
            #[cfg(windows)]
            {
                let _ = std::process::Command::new("taskkill")
                    .args(["/F", "/T", "/PID", &pid.to_string()])
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
            }
            #[cfg(not(windows))]
            {
                let _ = std::process::Command::new("kill")
                    .args(["-TERM", &pid.to_string()])
                    .status();
            }
        }
        if let Ok(flags) = SHUTDOWN_FLAGS.lock() {
            for f in flags.iter() {
                f.store(true, Ordering::SeqCst);
            }
        }
    });
}

/// Build the platform shell for one command line.
///
/// Windows uses `raw_arg` so cmd gets the line exactly as the user typed it.
/// Passing the same line through normal `args` makes Rust quote the whole
/// string and escape its quotes again, so `git commit -m "a b"` reaches git
/// as `-m a b` (and fails). The `/S /C "<line>"` form also keeps a quoted
/// executable path intact; plain `/C` drops its first quote. `sh -c` already
/// takes the line verbatim.
#[cfg(windows)]
fn system_command(args: &str) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("cmd");
    cmd.raw_arg("/S");
    cmd.raw_arg("/C");
    cmd.raw_arg(format!("\"{}\"", args));
    cmd
}

#[cfg(not(windows))]
fn system_command(args: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new("sh");
    cmd.args(["-c", args]);
    cmd
}

pub(crate) fn run_system_command(args: &str, cwd: &Path) -> Result<std::process::ExitStatus> {
    init_ctrlc_handler();

    // Input installed by a pipeline/`<` redirect (or piped process stdin).
    let input = crate::shell::stdin::take_input();
    let stdin_cfg = if input.is_some() {
        std::process::Stdio::piped()
    } else if crate::shell::stdin::script_mode() {
        // The shell is reading commands from this stdin; a child inheriting
        // it would consume the rest of the script.
        std::process::Stdio::null()
    } else {
        std::process::Stdio::inherit()
    };

    let mut child = system_command(args)
        .current_dir(cwd)
        .stdin(stdin_cfg)
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .spawn()?;

    if let Some(bytes) = input {
        if let Some(mut si) = child.stdin.take() {
            use std::io::Write;
            let _ = si.write_all(&bytes);
            // dropping `si` closes the pipe, signalling EOF to the child
        }
    }

    CHILD_PID.store(child.id(), Ordering::SeqCst);
    let status = child.wait()?;
    CHILD_PID.store(0, Ordering::SeqCst);
    Ok(status)
}

pub(crate) fn capture_system_command(args: &str, cwd: &Path) -> Result<std::process::Output> {
    let output = system_command(args).current_dir(cwd).output()?;
    Ok(output)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn cmd_keeps_quoted_args_and_quoted_exe_paths() {
        let dir = tempfile::tempdir().unwrap();
        let script_dir = dir.path().join("space dir");
        std::fs::create_dir(&script_dir).unwrap();
        let script = script_dir.join("args.bat");
        std::fs::write(&script, "@echo off\r\necho [%~1]\r\n").unwrap();

        let line = format!("\"{}\" \"nice [skip ci]\"", script.display());
        let output = capture_system_command(&line, dir.path()).unwrap();
        assert!(output.status.success(), "status: {:?}", output.status);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("[nice [skip ci]]"), "stdout: {stdout:?}");
    }
}
