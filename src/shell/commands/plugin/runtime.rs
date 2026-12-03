//! Out-of-process plugin runtime: JSON-RPC 2.0 over the child's stdio.
//!
//! One request gets one response line. `command/run` inherits stderr so the
//! plugin's diagnostics reach the terminal; `command/complete` discards it and
//! uses a strict timeout because it runs from the hint pipeline. stdout is
//! protocol in both cases. The host enforces a timeout and a maximum response
//! size, and applies a run request's effect list itself (`chdir`, `set_env`,
//! `unset_env`) — a plugin can never mutate the `Navigator` or shell config
//! directly.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};

/// How long a plugin command may take before the host kills it.
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);
/// Hard cap for a completion callback; the hint path also runs this in the
/// background, so it never waits for the plugin.
pub(crate) const COMPLETION_TIMEOUT: Duration = Duration::from_millis(200);
/// Largest accepted run response line (protocol + output).
const MAX_RESPONSE: usize = 4 * 1024 * 1024;
/// Largest accepted completion response line. Candidates are capped again by
/// the hint cache before they reach the prompt.
const MAX_COMPLETION_RESPONSE: usize = 256 * 1024;

/// A state change the host applies after the command returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Effect {
    /// Change the shell working directory (relative paths resolve against the
    /// command's `cwd`).
    Chdir(String),
    /// Set an environment variable for the shell process.
    SetEnv { name: String, value: String },
    /// Remove an environment variable from the shell process.
    UnsetEnv(String),
}

/// A completed plugin command.
#[derive(Debug, Clone)]
pub(crate) struct RunResult {
    pub stdout: String,
    pub exit_code: i32,
    pub effects: Vec<Effect>,
}

/// Spawn `entry`, send `command/run`, and read the single JSON-RPC response.
pub(crate) fn run(
    entry: &Path,
    plugin_dir: &Path,
    command: &str,
    args: &str,
    cwd: &Path,
    locale: &str,
    interactive: bool,
    timeout: Duration,
) -> Result<RunResult> {
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "command/run",
        "params": {
            "command": command,
            "args": args,
            "cwd": cwd.to_string_lossy(),
            "locale": locale,
            "interactive": interactive,
            "caps": [],
        }
    });

    let response = exchange(
        entry,
        plugin_dir,
        &request,
        timeout,
        MAX_RESPONSE,
        Stdio::inherit(),
    )?;
    let result = result_object(&response)?;

    let exit_code = result
        .get("exit_code")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .clamp(i32::MIN as i64, i32::MAX as i64) as i32;
    let stdout = result
        .get("stdout")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let effects = parse_effects(result.get("effects"))?;

    Ok(RunResult {
        stdout,
        exit_code,
        effects,
    })
}

/// Ask an enabled direct command for live argument candidates.
///
/// This is deliberately separate from [`run`]: completion responses are data
/// only (no effects, no stdout), stderr is discarded so it cannot corrupt the
/// prompt, and the timeout is short. The caller runs this off the hint path.
pub(crate) fn complete(
    entry: &Path,
    plugin_dir: &Path,
    command: &str,
    line: &str,
    args: &str,
    cwd: &Path,
    locale: &str,
    timeout: Duration,
) -> Result<Vec<String>> {
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "command/complete",
        "params": {
            "command": command,
            "line": line,
            "args": args,
            "cursor": line.len(),
            "cwd": cwd.to_string_lossy(),
            "locale": locale,
        }
    });
    let response = exchange(
        entry,
        plugin_dir,
        &request,
        timeout,
        MAX_COMPLETION_RESPONSE,
        Stdio::null(),
    )?;
    parse_candidates(result_object(&response)?)
}

/// Spawn one plugin, send one request line, enforce the timeout/size limit and
/// return the parsed JSON response.
fn exchange(
    entry: &Path,
    plugin_dir: &Path,
    request: &Value,
    timeout: Duration,
    max_response: usize,
    stderr: Stdio,
) -> Result<Value> {
    let mut child = Command::new(entry)
        .current_dir(plugin_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(stderr)
        .spawn()
        .with_context(|| format!("cannot start '{}'", entry.display()))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| anyhow!("plugin stdin is unavailable"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("plugin stdout is unavailable"))?;
    let mut payload = request.to_string();
    payload.push('\n');
    stdin
        .write_all(payload.as_bytes())
        .context("cannot send the request to the plugin")?;
    drop(stdin);

    // Read on a worker so a hung plugin cannot block forever.
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let result = reader.read_line(&mut line).map(|_| line);
        let _ = tx.send(result);
    });

    let line = match rx.recv_timeout(timeout) {
        Ok(Ok(line)) if !line.trim().is_empty() => line,
        Ok(Ok(_)) => {
            let _ = child.kill();
            let _ = child.wait();
            bail!("plugin exited without a response");
        }
        Ok(Err(err)) => {
            let _ = child.kill();
            let _ = child.wait();
            bail!("cannot read the plugin response: {err}");
        }
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            if timeout.as_secs() > 0 {
                bail!("plugin timed out after {}s", timeout.as_secs());
            } else {
                bail!("plugin timed out after {}ms", timeout.as_millis());
            }
        }
    };

    // The contract is one response per request. Stop a plugin that lingers.
    if child.try_wait().ok().flatten().is_none() {
        let _ = child.kill();
    }
    let _ = child.wait();

    if line.len() > max_response {
        bail!("plugin response exceeds {max_response} bytes");
    }

    let response: Value = serde_json::from_str(&line).context("plugin returned invalid JSON")?;
    if let Some(error) = response.get("error") {
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("plugin reported an error");
        let code = error.get("code").and_then(Value::as_i64);
        return match code {
            Some(code) => Err(anyhow!("{message} (code {code})")),
            None => Err(anyhow!("{message}")),
        };
    }
    Ok(response)
}

fn result_object(response: &Value) -> Result<&Value> {
    let result = response
        .get("result")
        .ok_or_else(|| anyhow!("plugin response has no result"))?;
    if !result.is_object() {
        bail!("plugin result is not an object");
    }
    Ok(result)
}

fn parse_candidates(result: &Value) -> Result<Vec<String>> {
    let list = result
        .get("candidates")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("plugin result has no candidates array"))?;
    let mut candidates = Vec::with_capacity(list.len());
    for item in list {
        let text = item
            .as_str()
            .ok_or_else(|| anyhow!("completion candidate is not a string"))?;
        candidates.push(text.to_string());
    }
    Ok(candidates)
}

fn parse_effects(value: Option<&Value>) -> Result<Vec<Effect>> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let list = value
        .as_array()
        .ok_or_else(|| anyhow!("'effects' must be an array"))?;
    let mut effects = Vec::with_capacity(list.len());
    for item in list {
        let object = item
            .as_object()
            .ok_or_else(|| anyhow!("each effect must be an object"))?;
        if let Some(path) = object.get("chdir") {
            let path = path
                .as_str()
                .ok_or_else(|| anyhow!("'chdir' must be a string"))?;
            if path.trim().is_empty() {
                bail!("'chdir' must not be empty");
            }
            effects.push(Effect::Chdir(path.to_string()));
        } else if let Some(set) = object.get("set_env") {
            let name = set
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("'set_env' needs a name"))?;
            let value = set
                .get("value")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("'set_env' needs a value"))?;
            validate_env_name(name)?;
            effects.push(Effect::SetEnv {
                name: name.to_string(),
                value: value.to_string(),
            });
        } else if let Some(name) = object.get("unset_env") {
            let name = name
                .as_str()
                .ok_or_else(|| anyhow!("'unset_env' must be a string"))?;
            validate_env_name(name)?;
            effects.push(Effect::UnsetEnv(name.to_string()));
        } else {
            bail!("unknown effect (allowed: chdir, set_env, unset_env)");
        }
    }
    Ok(effects)
}

fn validate_env_name(name: &str) -> Result<()> {
    if name.is_empty() || name.contains('=') || name.contains('\0') {
        bail!("invalid environment variable name '{name}'");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_parse_all_allowed_shapes() {
        let value = json!([
            {"chdir": "sub"},
            {"set_env": {"name": "A", "value": "1"}},
            {"unset_env": "B"}
        ]);
        assert_eq!(
            parse_effects(Some(&value)).unwrap(),
            vec![
                Effect::Chdir("sub".into()),
                Effect::SetEnv {
                    name: "A".into(),
                    value: "1".into()
                },
                Effect::UnsetEnv("B".into()),
            ]
        );
        assert!(parse_effects(None).unwrap().is_empty());
    }

    #[test]
    fn effects_reject_unknown_or_malformed_entries() {
        for value in [
            json!([{"reboot": true}]),
            json!([{"chdir": ""}]),
            json!([{"chdir": 3}]),
            json!([{"set_env": {"name": "A"}}]),
            json!([{"unset_env": 3}]),
            json!({"chdir": "x"}),
        ] {
            assert!(parse_effects(Some(&value)).is_err(), "{value} accepted");
        }
    }

    #[test]
    fn env_effect_names_are_validated() {
        for name in ["", "A=B", "A\0B"] {
            assert!(validate_env_name(name).is_err(), "{name:?} accepted");
        }
        assert!(validate_env_name("PATH").is_ok());
    }

    #[test]
    fn completion_candidates_are_strings_only() {
        let result = json!({"candidates": ["one", "two"]});
        assert_eq!(parse_candidates(&result).unwrap(), vec!["one", "two"]);
        assert!(parse_candidates(&json!({"candidates": []}))
            .unwrap()
            .is_empty());
        for bad in [
            json!({}),
            json!({"candidates": "one"}),
            json!({"candidates": ["one", 2]}),
        ] {
            assert!(parse_candidates(&bad).is_err(), "{bad} accepted");
        }
    }

    #[test]
    fn completion_and_run_share_response_shape_checks() {
        assert_eq!(result_object(&json!({"result": {}})).unwrap(), &json!({}));
        for bad in [json!({}), json!({"result": []}), json!({"result": 3})] {
            assert!(result_object(&bad).is_err(), "{bad} accepted");
        }
    }
}
