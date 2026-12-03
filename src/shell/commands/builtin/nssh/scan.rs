use crate::output::{print_error, print_info, print_warning};
use crate::shell::commands::builtin::nssh::nssh::scan as portscan;
use crate::shell::commands::support::json as json_out;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
use serde_json::{json, Value};
use std::time::Duration;

pub(super) fn cmd_scan(tokens: &[String]) -> Result<bool> {
    // nssh scan <host> [--ports <spec> | --top <n>] [--timeout <ms>] [--json]
    let mut host: Option<String> = None;
    let mut ports_spec: Option<String> = None;
    let mut top: Option<usize> = None;
    let mut timeout_ms = 800u64;
    let mut json_mode = tokens.iter().any(|token| token == "--json");
    let mut i = 1;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "--ports" => {
                let v = tokens
                    .get(i + 1)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.nssh.missing_ports")))?;
                ports_spec = Some(v.clone());
                i += 2;
            }
            "--top" => {
                let v = tokens
                    .get(i + 1)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.nssh.missing_top")))?;
                top = Some(
                    v.parse()
                        .map_err(|_| anyhow::anyhow!("{}", t!("cmd.nssh.invalid_top", v)))?,
                );
                i += 2;
            }
            "--timeout" => {
                let v = tokens
                    .get(i + 1)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.nssh.missing_timeout")))?;
                timeout_ms = v
                    .parse()
                    .map_err(|_| anyhow::anyhow!("{}", t!("cmd.nssh.invalid_timeout", v)))?;
                i += 2;
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            _ => {
                if tokens[i].starts_with('-') {
                    let msg = t!("cmd.nssh.unknown_option", tokens[i]);
                    if json_mode {
                        json_out::emit_error("nssh.scan", "invalid_arguments", &msg)?;
                    } else {
                        print_error(&msg);
                    }
                    return Ok(false);
                }
                if host.is_some() {
                    let msg = t!("cmd.nssh.unknown_option", tokens[i]);
                    if json_mode {
                        json_out::emit_error("nssh.scan", "invalid_arguments", &msg)?;
                    } else {
                        print_error(&msg);
                    }
                    return Ok(false);
                }
                host = Some(tokens[i].clone());
                i += 1;
            }
        }
    }
    let host = match host {
        Some(h) => h,
        None => {
            let msg = t!("cmd.nssh.scan_usage");
            if json_mode {
                json_out::emit_error("nssh.scan", "missing_host", &msg)?;
            } else {
                print_error(&msg);
            }
            return Ok(false);
        }
    };
    let ports: Vec<u16> = if let Some(spec) = ports_spec {
        match portscan::parse_ports(&spec) {
            Ok(v) => v,
            Err(e) => {
                if json_mode {
                    json_out::emit_error("nssh.scan", "invalid_arguments", &e)?;
                } else {
                    print_error(&e);
                }
                return Ok(false);
            }
        }
    } else {
        let n = top.unwrap_or(20).clamp(1, portscan::TOP_PORTS.len());
        portscan::TOP_PORTS[..n].to_vec()
    };
    let ips = match portscan::resolve_host(&host, ports[0]) {
        Ok(v) => v,
        Err(e) => {
            if json_mode {
                json_out::emit_error("nssh.scan", "resolve_failed", &e)?;
            } else {
                print_error(&e);
            }
            return Ok(false);
        }
    };
    let timeout = Duration::from_millis(timeout_ms.max(50));
    let start_msg = t!("cmd.nssh.scan_start", host, ports.len().to_string());
    if json_mode {
        json_out::info_stderr(&start_msg);
    } else {
        print_info(&start_msg);
    }
    let hits = portscan::scan_ports_with_ip(&ips, &ports, timeout);
    if json_mode {
        let open: Vec<Value> = hits
            .iter()
            .map(|(ip, hit)| {
                json!({
                    "ip": ip.to_string(),
                    "port": hit.port,
                    "service": hit.service,
                })
            })
            .collect();
        let count = open.len();
        let mut ports_requested = ports.clone();
        ports_requested.sort_unstable();
        let data = json!({
            "host": host,
            "ips": ips.iter().map(|ip| ip.to_string()).collect::<Vec<_>>(),
            "ports_requested": ports_requested,
            "timeout_ms": timeout.as_millis() as u64,
            "open": open,
            "count": count,
        });
        json_out::emit("nssh.scan", data)?;
        return Ok(false);
    }
    // Text view has no IP column: one row per port, even when a hostname
    // resolved to several addresses.
    let mut seen = std::collections::BTreeSet::new();
    let mut rows: Vec<&portscan::ScanHit> = Vec::new();
    for (_, hit) in &hits {
        if seen.insert(hit.port) {
            rows.push(hit);
        }
    }
    rows.sort_by_key(|hit| hit.port);
    if rows.is_empty() {
        print_warning(&t!("cmd.nssh.scan_none", host));
    } else {
        println!("{}", t!("cmd.nssh.scan_title", host).cyan().bold());
        for h in &rows {
            println!("  {:<6} {}", h.port.to_string().green(), h.service.dimmed());
        }
        print_info(&t!(
            "cmd.nssh.scan_done",
            rows.len().to_string(),
            ports.len().to_string()
        ));
    }
    Ok(false)
}
