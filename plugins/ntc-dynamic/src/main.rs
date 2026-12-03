//! Minimal example of an ntc plugin with dynamic completion.
//!
//! Build with:
//!
//! ```text
//! rustc --edition=2021 src/main.rs -o ntc-dynamic.exe
//! ```
//!
//! The host sends one JSON-RPC request on stdin and reads one response line
//! from stdout. This demo intentionally has no dependencies, so it reads only
//! the few string fields it needs instead of pulling in a JSON library.

use std::io::{self, BufRead, Write};

fn main() {
    let mut request = String::new();
    if io::stdin().lock().read_line(&mut request).is_err() || request.trim().is_empty() {
        return;
    }

    let method = string_field(&request, "method").unwrap_or_default();
    let args = string_field(&request, "args").unwrap_or_default();
    let response = match method.as_str() {
        "command/complete" => format!(
            r#"{{"jsonrpc":"2.0","id":1,"result":{{"candidates":{}}}}}"#,
            candidates(&args)
        ),
        "command/run" => {
            let output = if args.trim().is_empty() {
                "dyncomp: pass a query\n".to_string()
            } else {
                format!("dyncomp: {args}\n")
            };
            format!(
                r#"{{"jsonrpc":"2.0","id":1,"result":{{"exit_code":0,"stdout":{},"effects":[]}}}}"#,
                json_string(&output)
            )
        }
        _ => r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"unsupported method"}}"#
            .to_string(),
    };

    let mut stdout = io::stdout().lock();
    let _ = writeln!(stdout, "{response}");
}

/// Candidates are data only; the host filters them by the current word.
fn candidates(args: &str) -> &'static str {
    if args.is_empty() {
        r#"["alpha","beta"]"#
    } else if args.starts_with("https://exa") {
        r#"["https://example.com","https://example.org"]"#
    } else {
        r#"["alpha"]"#
    }
}

/// Read a top-level string field from the compact JSON request.
fn string_field(input: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let start = input.find(&needle)? + needle.len();
    let mut out = String::new();
    let mut chars = input[start..].chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{8}'),
                'f' => out.push('\u{c}'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}

fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch.is_control() => out.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}
