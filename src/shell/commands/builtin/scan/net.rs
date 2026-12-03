//! `scan` network port scanning.

use crate::output::{print_error, print_info, print_success, print_warning};
use crate::shell::commands::builtin::nssh::nssh::scan as portscan;
use crate::shell::commands::builtin::scan::netscan::listen;
use crate::shell::commands::support::json as json_out;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::time::Duration;

/// Parse the `--top N | --ports <spec> | --all` + `--timeout MS` flags used
/// by `scan port`. Returns the port list, the timeout, and whether
/// `--timeout` was passed explicitly (huge sweeps without one get the fast
/// default instead of the interactive one).
///
/// Without `--ports` or `--top` every TCP port (1-65535) is probed; `--all`
/// only spells out that default.
pub(super) fn parse_net_flags(
    tokens: &[String],
    default_timeout_ms: u64,
) -> Result<(Vec<u16>, Duration, bool), String> {
    let mut ports_spec: Option<String> = None;
    let mut top: Option<usize> = None;
    let mut timeout_ms = default_timeout_ms;
    let mut timeout_given = false;
    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "--ports" => {
                let v = tokens
                    .get(i + 1)
                    .ok_or_else(|| t!("cmd.scan.missing_ports"))?;
                ports_spec = Some(v.clone());
                i += 2;
            }
            "--top" => {
                let v = tokens
                    .get(i + 1)
                    .ok_or_else(|| t!("cmd.scan.missing_top"))?;
                top = Some(v.parse().map_err(|_| t!("cmd.scan.invalid_top", v))?);
                i += 2;
            }
            // Kept for scripts: the full range is already the default.
            "--all" => {
                i += 1;
            }
            "--timeout" => {
                let v = tokens
                    .get(i + 1)
                    .ok_or_else(|| t!("cmd.scan.missing_timeout"))?;
                timeout_ms = v.parse().map_err(|_| t!("cmd.scan.invalid_timeout", v))?;
                timeout_given = true;
                i += 2;
            }
            other => {
                if other.starts_with('-') {
                    return Err(t!("cmd.scan.unknown_option", other));
                }
                return Err(t!("cmd.scan.unexpected_arg", other));
            }
        }
    }
    if timeout_ms < 50 {
        timeout_ms = 50;
    }
    let ports: Vec<u16> = if let Some(spec) = ports_spec {
        portscan::parse_ports(&spec).map_err(|e| e.to_string())?
    } else if let Some(n) = top {
        // `--top N`: the N most common ports, never past the curated list.
        let n = n.clamp(1, portscan::TOP_PORTS.len());
        portscan::TOP_PORTS[..n].to_vec()
    } else {
        // Default: every port a TCP listener can occupy.
        (1..=u16::MAX).collect()
    };
    Ok((ports, Duration::from_millis(timeout_ms), timeout_given))
}

/// Sorted port list for the JSON envelope (the display order of `--top`
/// is not stable enough to be a machine contract).
fn sorted_ports(ports: &[u16]) -> Vec<u16> {
    let mut out = ports.to_vec();
    out.sort_unstable();
    out
}

/// Build the `scan.port` payload. Pure, so tests can assert the shape.
fn port_report(
    host: &str,
    ips: &[IpAddr],
    ports: &[u16],
    timeout_ms: u64,
    swept: &[(IpAddr, Vec<portscan::ScanHit>)],
) -> Value {
    let mut rows: Vec<(IpAddr, u16, &'static str)> = swept
        .iter()
        .flat_map(|(ip, hits)| hits.iter().map(move |h| (*ip, h.port, h.service)))
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let open: Vec<Value> = rows
        .iter()
        .map(|(ip, port, service)| {
            json!({
                "ip": ip.to_string(),
                "port": port,
                "service": service,
            })
        })
        .collect();
    let count = open.len();
    json!({
        "host": host,
        "ips": ips.iter().map(|ip| ip.to_string()).collect::<Vec<_>>(),
        "ports_requested": sorted_ports(ports),
        "timeout_ms": timeout_ms,
        "open": open,
        "count": count,
    })
}

/// `scan port [host] [--top N | --ports <spec> | --all] [--timeout MS] [--json]`.
/// Default host is localhost; default range is every TCP port.
pub(super) fn cmd_scan_port(tokens: &[String]) -> Result<bool> {
    let json_mode = json_out::requested_tokens(tokens);
    let tokens = json_out::without_flag(tokens);
    let mut host = "127.0.0.1".to_string();
    let mut rest: Vec<String> = Vec::new();
    for tok in &tokens {
        if rest.is_empty() && !tok.starts_with('-') && host == "127.0.0.1" {
            // First bare token is the host — but `all`/`top` style words
            // are flags, handled below; a bare host never collides since
            // flag parsing rejects unknown bare tokens anyway. Keep the
            // simple rule: first bare token wins.
            host = tok.clone();
        } else {
            rest.push(tok.clone());
        }
    }
    let (ports, timeout, timeout_given) = match parse_net_flags(&rest, 800) {
        Ok(v) => v,
        Err(e) => {
            if json_mode {
                json_out::emit_error("scan.port", "invalid_arguments", &e)?;
            } else {
                print_error(&e);
            }
            return Ok(false);
        }
    };
    // Huge sweeps without an explicit --timeout get the fast default
    // (a full 65K sweep at 800ms would take over an hour).
    let timeout = if !timeout_given
        && ports.len() > crate::shell::commands::builtin::scan::netscan::FAST_TIMEOUT_ABOVE
    {
        Duration::from_millis(crate::shell::commands::builtin::scan::netscan::FAST_TIMEOUT_MS)
    } else {
        timeout
    };
    let ips = match portscan::resolve_host(&host, ports[0]) {
        Ok(v) => v,
        Err(e) => {
            if json_mode {
                json_out::emit_error("scan.port", "resolve_failed", &e)?;
            } else {
                print_error(&e);
            }
            return Ok(false);
        }
    };
    // A TCP connect only proves that something answered. When the target is
    // this machine the kernel knows which sockets are listening, so hits the
    // OS does not list are dropped after the sweep.
    let listening = if listen::is_local_host(&host) {
        match listen::local_listening_ports() {
            Ok(set) => Some(set),
            Err(e) => {
                let msg = t!("cmd.scan.listen_unavailable", e);
                if json_mode {
                    json_out::info_stderr(&msg);
                } else {
                    print_warning(&msg);
                }
                None
            }
        }
    } else {
        None
    };
    let start_msg = t!("cmd.scan.port_start", host, ports.len());
    if json_mode {
        json_out::info_stderr(&start_msg);
    } else {
        print_info(&start_msg);
    }
    let total = ips.len() * ports.len();
    let progress = if json_mode {
        crate::shell::commands::builtin::scan::netscan::SweepProgress::silent(host.clone(), total)
    } else {
        crate::shell::commands::builtin::scan::netscan::SweepProgress::new(host.clone(), total)
    };
    let swept = crate::shell::commands::builtin::scan::netscan::sweep_hosts_async(
        &ips,
        &ports,
        timeout,
        crate::shell::commands::builtin::scan::netscan::SCAN_CONCURRENCY,
        &progress,
        |_, _| {},
    );
    let swept = match &listening {
        Some(set) => listen::retain_listening(swept, set),
        None => swept,
    };
    if json_mode {
        let data = port_report(&host, &ips, &ports, timeout.as_millis() as u64, &swept);
        json_out::emit("scan.port", data)?;
        return Ok(false);
    }
    // One row per listening port. A name that resolves to several addresses
    // (localhost -> 127.0.0.1 and ::1) answers on each, but the table lists
    // the port once, and only ports that accepted a TCP connection appear at
    // all: a closed or unbound port is refused and never reaches this map.
    let mut open: BTreeMap<u16, &'static str> = BTreeMap::new();
    for hit in swept.iter().flat_map(|(_, hits)| hits.iter()) {
        open.entry(hit.port).or_insert(hit.service);
    }
    if open.is_empty() {
        print_warning(&t!("cmd.scan.port_none", host));
    } else {
        println!("{}", t!("cmd.scan.port_title", host).cyan().bold());
        for (port, service) in &open {
            println!("  {:<6} {}", port.to_string().green(), service.dimmed());
        }
        print_success(&t!("cmd.scan.port_done", open.len(), ports.len()));
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::commands::builtin::nssh::nssh::scan::ScanHit;

    fn hit(port: u16, service: &'static str) -> ScanHit {
        ScanHit { port, service }
    }

    #[test]
    fn port_report_is_sorted_and_counts_open_ports() {
        let ips: Vec<IpAddr> = vec!["10.0.0.2".parse().unwrap(), "10.0.0.1".parse().unwrap()];
        let swept = vec![
            ("10.0.0.2".parse().unwrap(), vec![hit(443, "https")]),
            (
                "10.0.0.1".parse().unwrap(),
                vec![hit(22, "ssh"), hit(80, "http")],
            ),
        ];
        let value = port_report("example.com", &ips, &[443, 22, 80], 800, &swept);
        assert_eq!(value["count"], json!(3));
        assert_eq!(value["ports_requested"], json!([22, 80, 443]));
        assert_eq!(value["open"][0]["ip"], json!("10.0.0.1"));
        assert_eq!(value["open"][0]["port"], json!(22));
        assert_eq!(value["open"][2]["ip"], json!("10.0.0.2"));
        assert_eq!(value["timeout_ms"], json!(800));
    }

    #[test]
    fn port_report_keeps_an_empty_array() {
        let value = port_report("127.0.0.1", &[], &[80], 50, &[]);
        assert_eq!(value["open"], json!([]));
        assert_eq!(value["count"], json!(0));
    }
}
