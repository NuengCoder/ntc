//! Machine-readable (`--json`) output shared by network commands.
//!
//! Contract (see `docs/` and the changelog): exactly one JSON object on
//! stdout and nothing else. Human-facing progress, info and warnings go to
//! stderr while JSON mode is on, so a pipeline can pipe stdout straight into a
//! parser.
//!
//! ```json
//! {
//!   "schema_version": 1,
//!   "command": "scan.port",
//!   "ok": true,
//!   "error": null,
//!   "data": { }
//! }
//! ```

use anyhow::Result;
use serde::Serialize;
use serde_json::{json, Value};

/// Bumped only when a field is removed or changes meaning.
pub(crate) const SCHEMA_VERSION: u32 = 1;

/// True when a raw command line contains an exact `flag` token.
///
/// `http` uses this for `--json-out`, which is distinct from its `--json`
/// request-body option.
pub(crate) fn requested_flag(args: &str, flag: &str) -> bool {
    args.split_whitespace().any(|arg| arg == flag)
}

/// True when the token list contains `--json`.
///
/// Exact match matters: `--json=1` is not the flag, mirroring
/// `sys --json` (`src/shell/commands/builtin/sys/no_tui.rs`).
pub(crate) fn requested_tokens(tokens: &[String]) -> bool {
    tokens.iter().any(|token| token == "--json")
}

/// Drop every `--json` token so the remaining flag parser never sees it.
pub(crate) fn without_flag(tokens: &[String]) -> Vec<String> {
    tokens
        .iter()
        .filter(|token| token.as_str() != "--json")
        .cloned()
        .collect()
}

/// Build the success envelope. Pure, so tests can assert the shape.
pub(crate) fn envelope<T: Serialize>(command: &str, data: T) -> Value {
    json!({
        "schema_version": SCHEMA_VERSION,
        "command": command,
        "ok": true,
        "error": Value::Null,
        "data": data,
    })
}

/// Build the failure envelope. Pure, so tests can assert the shape.
pub(crate) fn error_envelope(command: &str, code: &str, message: &str) -> Value {
    json!({
        "schema_version": SCHEMA_VERSION,
        "command": command,
        "ok": false,
        "error": { "code": code, "message": message },
        "data": Value::Null,
    })
}

/// Print the success envelope on stdout.
pub(crate) fn emit<T: Serialize>(command: &str, data: T) -> Result<()> {
    println!(
        "{}",
        serde_json::to_string_pretty(&envelope(command, data))?
    );
    Ok(())
}

/// Print the failure envelope on stdout and keep the shell status non-zero.
pub(crate) fn emit_error(command: &str, code: &str, message: &str) -> Result<()> {
    println!(
        "{}",
        serde_json::to_string_pretty(&error_envelope(command, code, message))?
    );
    crate::shell::pipeline::mark_failed();
    Ok(())
}

/// Informational line for JSON mode: stderr only, so stdout stays parseable.
pub(crate) fn info_stderr(msg: &str) {
    eprintln!("i {}", msg);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requested_flag_is_exact_match() {
        assert!(requested_flag("example.com --json", "--json"));
        assert!(requested_flag("--json example.com", "--json"));
        assert!(!requested_flag("--json=1", "--json"));
        assert!(!requested_flag("--json-out", "--json"));
        assert!(!requested_flag("example.com", "--json"));
    }

    #[test]
    fn requested_flag_distinguishes_json_out_from_json() {
        assert!(requested_flag(
            "GET https://example.com --json-out",
            "--json-out"
        ));
        assert!(!requested_flag("--json '{\"a\":1}'", "--json-out"));
    }

    #[test]
    fn requested_tokens_is_exact_match() {
        let tokens = vec!["host".to_string(), "--json".to_string()];
        assert!(requested_tokens(&tokens));
        let tokens = vec!["host".to_string(), "--json=1".to_string()];
        assert!(!requested_tokens(&tokens));
    }

    #[test]
    fn without_flag_removes_every_occurrence() {
        let tokens = vec![
            "--json".to_string(),
            "host".to_string(),
            "--json".to_string(),
        ];
        assert_eq!(without_flag(&tokens), vec!["host".to_string()]);
    }

    #[test]
    fn success_envelope_has_the_documented_keys() {
        let value = envelope("scan.port", json!({ "count": 0 }));
        assert_eq!(value["schema_version"], json!(SCHEMA_VERSION));
        assert_eq!(value["command"], json!("scan.port"));
        assert_eq!(value["ok"], json!(true));
        assert!(value["error"].is_null());
        assert_eq!(value["data"]["count"], json!(0));
    }

    #[test]
    fn error_envelope_carries_a_code_and_no_data() {
        let value = error_envelope("scan.port", "resolve_failed", "no such host");
        assert_eq!(value["ok"], json!(false));
        assert_eq!(value["error"]["code"], json!("resolve_failed"));
        assert_eq!(value["error"]["message"], json!("no such host"));
        assert!(value["data"].is_null());
    }
}
