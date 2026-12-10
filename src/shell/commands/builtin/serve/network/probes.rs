//! `ping` and `trace` in the browser.
//!
//! Both mirror their shell commands: the page's fields are turned into the
//! same argument string the CLI accepts, parsed by the same parser, and mapped
//! to the platform's own `ping` / `tracert` / `traceroute` by the same argv
//! builder. The only difference is where the output goes — the JSON reply
//! instead of the terminal.
//!
//! When no traceroute tool is installed, `trace` falls back to the TTL walk
//! the CLI uses: one `ping` per hop, reading the IP that answers.

use super::exec::{self, Run};
use crate::shell::commands::support::net::diag::{
    fallback_ping_argv, parse_ping_args, parse_trace_args, ping_argv, ping_unsupported, trace_argv,
    trace_candidates, ttl_reply_ip, Os,
};
use crate::t;
use serde_json::{json, Value};
use std::time::Duration;

/// Longest one probe may run: a ping of 4 packets or a 30-hop trace fits
/// comfortably, and nothing is allowed to pin the page for minutes.
const PROBE_TIMEOUT: Duration = Duration::from_secs(45);

fn number(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(|v| v.as_u64())
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// `POST /api/network/ping` — the shell's `ping`, with the output captured.
pub(super) fn ping(body: &Value) -> Result<Value, (u16, String)> {
    let host = text(body, "host").ok_or((400, t!("cmd.serve.network_host_required")))?;

    // Build the CLI line the page is asking for, then let `ping`'s own parser
    // accept or reject it: the browser can never send a combination the
    // terminal would refuse.
    let mut line = vec![host.clone()];
    if let Some(count) = number(body, "count") {
        line.push("-c".into());
        line.push(count.clamp(1, 50).to_string());
    }
    if let Some(ms) = number(body, "timeout_ms") {
        line.push("-w".into());
        line.push(ms.clamp(100, 60_000).to_string());
    }
    if let Some(bytes) = number(body, "size") {
        line.push("-s".into());
        line.push(bytes.clamp(1, 65_500).to_string());
    }
    if let Some(ttl) = number(body, "ttl") {
        line.push("-t".into());
        line.push(ttl.clamp(1, 255).to_string());
    }
    match text(body, "family").as_deref() {
        Some("v4") => line.push("-4".into()),
        Some("v6") => line.push("-6".into()),
        _ => {}
    }
    let line = line.join(" ");

    let (opts, host) = parse_ping_args(&line).map_err(|e| (400, e))?;
    let os = Os::native();
    let unsupported = ping_unsupported(os, &opts);
    let (program, argv) = ping_argv(os, &opts, &host);
    let run = exec::capture(&program, &argv, PROBE_TIMEOUT)
        .map_err(|e| (502, t!("cmd.serve.network_tool_failed", program.clone(), e)))?;
    Ok(json!({
        "ok": true,
        "host": host,
        "command": run_line(&run),
        "output": run.output,
        "exit": run.exit,
        "elapsed_ms": run.elapsed_ms,
        "unsupported": unsupported,
        "truncated": run.truncated,
    }))
}

/// `POST /api/network/trace` — the platform traceroute, or the TTL walk.
pub(super) fn trace(body: &Value) -> Result<Value, (u16, String)> {
    let host = text(body, "host").ok_or((400, t!("cmd.serve.network_host_required")))?;

    let mut line = vec![host.clone()];
    if let Some(hops) = number(body, "max_hops") {
        line.push("-m".into());
        line.push(hops.clamp(1, 64).to_string());
    }
    if let Some(ms) = number(body, "timeout_ms") {
        line.push("-w".into());
        line.push(ms.clamp(100, 10_000).to_string());
    }
    if flag(body, "numeric") {
        line.push("-n".into());
    }
    match text(body, "family").as_deref() {
        Some("v4") => line.push("-4".into()),
        Some("v6") => line.push("-6".into()),
        _ => {}
    }
    if flag(body, "no_fallback") {
        line.push("--no-fallback".into());
    }
    let line = line.join(" ");

    let (opts, host) = parse_trace_args(&line).map_err(|e| (400, e))?;
    let os = Os::native();
    let program = trace_candidates(os)
        .iter()
        .find(|candidate| exec::locate(candidate).is_some())
        .copied();

    if let Some(program) = program {
        let (program, argv) = trace_argv(os, program, &opts, &host);
        let run = exec::capture(&program, &argv, PROBE_TIMEOUT)
            .map_err(|e| (502, t!("cmd.serve.network_tool_failed", program.clone(), e)))?;
        return Ok(json!({
            "ok": true,
            "host": host,
            "tool": program,
            "fallback": false,
            "command": run_line(&run),
            "output": run.output,
            "exit": run.exit,
            "elapsed_ms": run.elapsed_ms,
            "truncated": run.truncated,
            "hops": [],
        }));
    }
    if opts.no_fallback {
        return Err((502, t!("netdiag.trace_missing")));
    }

    // No traceroute installed: walk the TTL one hop at a time, exactly like
    // the CLI's fallback, and report the hops as data as well as text.
    let max = opts.max_hops.unwrap_or(30);
    let mut hops = Vec::new();
    let mut last: Option<String> = None;
    let mut lines = vec![t!("netdiag.trace_title", host, max)];
    for hop in 1..=max {
        let (program, argv) = fallback_ping_argv(os, hop, &host);
        let run = exec::capture(&program, &argv, Duration::from_secs(3))
            .map_err(|e| (502, t!("cmd.serve.network_tool_failed", program, e)))?;
        match ttl_reply_ip(&run.output) {
            Some(address) => {
                lines.push(format!("  {:>2}  {}", hop, address));
                hops.push(json!({ "hop": hop, "ip": address }));
                if last.as_deref() == Some(address.as_str()) || address == host {
                    break;
                }
                last = Some(address);
            }
            None => {
                lines.push(format!("  {:>2}  *", hop));
                hops.push(json!({ "hop": hop, "ip": Value::Null }));
            }
        }
    }
    Ok(json!({
        "ok": true,
        "host": host,
        "tool": Value::Null,
        "fallback": true,
        "command": format!("ping (TTL walk, {} hops)", max),
        "output": lines.join("\n"),
        "exit": 0,
        "elapsed_ms": 0,
        "truncated": false,
        "hops": hops,
    }))
}

/// The command line the run used, so the page can show what was executed.
fn run_line(run: &Run) -> String {
    if run.argv.is_empty() {
        run.program.clone()
    } else {
        format!("{} {}", run.program, run.argv.join(" "))
    }
}
