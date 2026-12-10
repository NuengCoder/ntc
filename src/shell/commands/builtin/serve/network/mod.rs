//! `serve network` — a Postman-style bench in the browser.
//!
//! One page, many tools, and every one of them runs through the engine the
//! shell command of the same name uses:
//!
//! * **Request** — the HTTP builder (method, query, headers, auth, body,
//!   timeout) over [`http::send`].
//! * **DNS** — a typed lookup through `dns::resolve`.
//! * **Ports** — a TCP sweep with the `scan port` engine and its
//!   listening-socket check.
//! * **Web** — path enumeration with `scan waep` ([`webscan`]).
//! * **Ping** and **Trace** — the platform tools `ping` and `trace` delegate
//!   to, with their output captured ([`probes`]).
//! * **Mail** — one message through the `smtp` delivery path ([`mail`]).
//! * **Transfer** — download into a file here, upload one from here
//!   ([`transfer`]), the upload going through `up`'s own engine.
//! * **Tools** — nmap, tshark, hashcat and sqlmap, if they are installed
//!   ([`tools`]).
//!
//! The browser and the terminal therefore cannot disagree about what a
//! request means, how a record is rendered or which argv a probe runs.
//!
//! Requests leave from this machine, so the service starts on loopback.
//! Everything that starts a local program or touches the filesystem (the
//! probes, the transfer tools) additionally requires a loopback bind: a shared
//! bind would turn this page into a remote shell. Responses stay in the JSON
//! reply; the request history lives in the tab.

mod exec;
mod mail;
mod probes;
mod tools;
mod transfer;
mod webscan;

use super::share::public_base_url;
use super::web;
use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info};
use crate::shell::commands::builtin::dns::{dns_code, dns_error_text, query_error, query_ok};
use crate::shell::commands::builtin::http;
use crate::shell::commands::builtin::nssh::nssh::scan as portscan;
use crate::shell::commands::builtin::scan::netscan;
use crate::shell::commands::builtin::scan::netscan::listen;
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::net::dns;
use crate::shell::commands::support::net::http::respond;
use crate::shell::commands::support::net::tokenize;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const PAGE: &str = include_str!("../assets/network_web.html");

/// Methods the builder may send. The shell accepts the same list.
const ALLOWED_METHODS: &[&str] = &[
    "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "QUERY",
];

/// Request body cap, and the response preview cap: a browser panel cannot
/// usefully show more, and the JSON reply stays small.
const MAX_BODY: usize = 1024 * 1024;
const MAX_URL: usize = 8192;
const MAX_HEADERS: usize = 100;
const MAX_HEADER_LEN: usize = 8192;
const MAX_TIMEOUT: u64 = 120;
/// One sweep per request: a full 65K sweep would hold the page for hours.
const MAX_SCAN_PORTS: usize = 1024;

pub(crate) fn cmd_serve_network(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_network_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Network);
    let mut bind = Config::global_get_serve_bind(ServeService::Network);
    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "-p" | "--port" => {
                i += 1;
                port = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_port")))?
                    .parse()
                    .map_err(|_| anyhow::anyhow!("{}", t!("cmd.serve.invalid_port")))?;
            }
            "-b" | "--bind" => {
                i += 1;
                bind = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_bind")))?
                    .clone();
            }
            other => anyhow::bail!("{}", t!("cmd.serve.unknown_option", other)),
        }
        i += 1;
    }

    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    // The probes and the transfer tools run programs and touch files on this
    // machine; on any other bind the page keeps the engines that only talk
    // over the network and refuses the rest.
    let local = web::is_loopback(&bind);
    LOCAL_ONLY.store(local, Ordering::Relaxed);
    print_info(&t!(
        "cmd.serve.network_serving",
        public_base_url(&bind, port)
    ));
    if !local {
        print_info(&t!("cmd.serve.network_local_off"));
    }

    let shutdown = Arc::new(AtomicBool::new(false));
    crate::shell::commands::init_ctrlc_handler();
    crate::shell::commands::register_shutdown_flag(shutdown.clone());
    listener.set_nonblocking(true)?;
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                std::thread::spawn(move || handle(stream));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => print_error(&format!("Accept: {}", e)),
        }
    }
    print_info(&t!("cmd.serve.stopped"));
    crate::shell::commands::unregister_shutdown_flag(&shutdown);
    crate::shell::commands::init_ctrlc_handler();
    Ok(false)
}

fn handle(mut stream: TcpStream) {
    let request = match web::read_request(&mut stream) {
        Ok(request) => request,
        Err(status) => {
            web::error_response(&mut stream, status, "invalid request");
            return;
        }
    };
    route(&mut stream, &request);
}

fn route(stream: &mut TcpStream, request: &web::Request) {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            respond(stream, 200, "text/html; charset=utf-8", PAGE.as_bytes());
        }
        ("POST", "/api/network/http") => reply(stream, http_request(&request.body)),
        ("POST", "/api/network/dns") => reply(stream, dns_request(&request.body)),
        ("POST", "/api/network/scan") => reply(stream, scan_request(&request.body)),
        ("POST", "/api/network/web") => reply(stream, web_request(&request.body)),
        ("POST", "/api/network/ping") => reply(stream, ping_request(&request.body)),
        ("POST", "/api/network/trace") => reply(stream, trace_request(&request.body)),
        ("POST", "/api/network/smtp") => reply(stream, mail_request(&request.body)),
        ("POST", "/api/network/dl") => reply(stream, download_request(&request.body)),
        ("POST", "/api/network/up") => reply(stream, upload_request(&request.body)),
        ("GET", "/api/network/tools") => web::json_response(stream, 200, &tools::list()),
        ("POST", "/api/network/tools") => reply(stream, tool_request(&request.body)),
        _ => web::error_response(stream, 404, "not found"),
    }
}

// ── tools that need this machine ──────────────────────────────────────────

/// True while the page is bound to loopback. Anything that starts a local
/// program or reads and writes local files is refused otherwise: the same page
/// on a LAN address would be a remote shell for whoever can reach it.
static LOCAL_ONLY: AtomicBool = AtomicBool::new(true);

fn require_local() -> Result<(), (u16, String)> {
    if LOCAL_ONLY.load(Ordering::Relaxed) {
        Ok(())
    } else {
        Err((403, t!("cmd.serve.network_local_only")))
    }
}

fn web_request(body: &[u8]) -> ApiResult {
    require_local()?;
    let value = payload(body)?;
    webscan::run(&value)
}

fn ping_request(body: &[u8]) -> ApiResult {
    require_local()?;
    let value = payload(body)?;
    probes::ping(&value)
}

fn trace_request(body: &[u8]) -> ApiResult {
    require_local()?;
    let value = payload(body)?;
    probes::trace(&value)
}

fn mail_request(body: &[u8]) -> ApiResult {
    let value = payload(body)?;
    mail::send(&value)
}

fn download_request(body: &[u8]) -> ApiResult {
    require_local()?;
    let value = payload(body)?;
    transfer::download(&value)
}

fn upload_request(body: &[u8]) -> ApiResult {
    require_local()?;
    let value = payload(body)?;
    transfer::upload(&value)
}

fn tool_request(body: &[u8]) -> ApiResult {
    require_local()?;
    let value = payload(body)?;
    tools::run(&value)
}

type ApiResult = Result<Value, (u16, String)>;

fn reply(stream: &mut TcpStream, result: ApiResult) {
    match result {
        Ok(value) => web::json_response(stream, 200, &value),
        Err((status, message)) => web::error_response(stream, status, &message),
    }
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_string)
}

/// Expand what the shell would expand in a typed value: `$NAME`, `${NAME}` and
/// a leading `~`. This is how a variable set with `config env rockyou=/…/
/// rockyou.txt` reaches a page form (e.g. hashcat's wordlist argument).
/// Unknown names stay literal, so a `$` that is not a variable survives.
pub(super) fn expand_input(value: &str) -> String {
    crate::utils::paths::expand_path_str(value)
}

fn payload(body: &[u8]) -> Result<Value, (u16, String)> {
    web::body_json(body).ok_or((400, t!("cmd.serve.network_invalid_payload")))
}

// ── HTTP builder ──────────────────────────────────────────────────────────

fn http_request(body: &[u8]) -> ApiResult {
    let value = payload(body)?;
    let method = text(&value, "method")
        .unwrap_or_else(|| "GET".to_string())
        .to_uppercase();
    if !ALLOWED_METHODS.contains(&method.as_str()) {
        return Err((400, t!("cmd.serve.network_bad_method", method)));
    }
    let url = text(&value, "url").unwrap_or_default().trim().to_string();
    if url.is_empty() {
        return Err((400, t!("cmd.serve.network_url_required")));
    }
    if url.len() > MAX_URL {
        return Err((400, t!("cmd.serve.network_url_too_long", MAX_URL)));
    }
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err((400, t!("cmd.serve.network_url_scheme")));
    }

    let headers = headers_from(&value)?;
    let body_text = text(&value, "body").unwrap_or_default();
    if body_text.len() > MAX_BODY {
        return Err((400, t!("cmd.serve.network_body_too_large", MAX_BODY)));
    }

    let auth = text(&value, "auth").unwrap_or_else(|| "none".to_string());
    let (bearer, basic) = match auth.as_str() {
        "bearer" => {
            let token = text(&value, "token").unwrap_or_default();
            if token.trim().is_empty() {
                return Err((400, t!("cmd.serve.network_token_required")));
            }
            (Some(token), None)
        }
        "basic" => {
            let user = text(&value, "user").unwrap_or_default();
            if user.trim().is_empty() {
                return Err((400, t!("cmd.serve.network_user_required")));
            }
            let password = text(&value, "password").unwrap_or_default();
            (None, Some(format!("{}:{}", user, password)))
        }
        _ => (None, None),
    };

    let timeout = value
        .get("timeout")
        .and_then(|v| v.as_u64())
        .unwrap_or(30)
        .clamp(1, MAX_TIMEOUT);

    let outcome = http::send(&http::HttpCall {
        method: &method,
        url: &url,
        headers: &headers,
        body: &body_text,
        bearer: bearer.as_deref(),
        auth: basic.as_deref(),
        timeout,
    })
    .map_err(|error| {
        (
            502,
            t!("cmd.serve.network_request_failed", format!("{:#}", error)),
        )
    })?;

    let (shown, truncated) = http::truncate_utf8(&outcome.body, MAX_BODY);
    let parsed = if truncated {
        Value::Null
    } else {
        serde_json::from_str::<Value>(&outcome.body).unwrap_or(Value::Null)
    };
    Ok(json!({
        "ok": true,
        "method": method,
        "url": url,
        "status": outcome.status,
        "status_text": outcome.status_text,
        "elapsed_ms": outcome.elapsed.as_millis() as u64,
        "size": outcome.body.len(),
        "headers": outcome
            .headers
            .iter()
            .map(|(name, value)| json!([name, value]))
            .collect::<Vec<_>>(),
        "body": shown,
        "json": parsed,
        "truncated": truncated,
    }))
}

/// `[{ "name": "...", "value": "..." }]` from the Params/Headers grid.
fn headers_from(value: &Value) -> Result<Vec<(String, String)>, (u16, String)> {
    let Some(items) = value.get("headers").and_then(|v| v.as_array()) else {
        return Ok(Vec::new());
    };
    if items.len() > MAX_HEADERS {
        return Err((400, t!("cmd.serve.network_headers_invalid")));
    }
    let mut out = Vec::new();
    for item in items {
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let header_value = item.get("value").and_then(|v| v.as_str()).unwrap_or("");
        if name.is_empty() {
            continue;
        }
        if name.len() + header_value.len() > MAX_HEADER_LEN
            || name.contains(['\r', '\n'])
            || header_value.contains(['\r', '\n'])
        {
            return Err((400, t!("cmd.serve.network_headers_invalid")));
        }
        out.push((name.to_string(), header_value.to_string()));
    }
    Ok(out)
}

// ── DNS ───────────────────────────────────────────────────────────────────

fn dns_request(body: &[u8]) -> ApiResult {
    let value = payload(body)?;
    let host = text(&value, "host").unwrap_or_default().trim().to_string();
    if host.is_empty() {
        return Err((400, t!("cmd.serve.network_host_required")));
    }
    let record = text(&value, "type")
        .unwrap_or_else(|| "A".to_string())
        .to_uppercase();

    let mut queries = Vec::new();
    match record.as_str() {
        "A" => queries.push(address_query(&host, "A")),
        "AAAA" => queries.push(address_query(&host, "AAAA")),
        "ALL" => {
            queries.push(address_query(&host, "A"));
            queries.push(address_query(&host, "AAAA"));
            for rtype in [
                dns::RRType::Mx,
                dns::RRType::Ns,
                dns::RRType::Txt,
                dns::RRType::Soa,
            ] {
                queries.push(typed_query(&host, rtype));
            }
        }
        other => match dns::RRType::from_label(other) {
            Some(rtype) => queries.push(typed_query(&host, rtype)),
            None => return Err((400, t!("cmd.serve.network_bad_record", record))),
        },
    }

    Ok(json!({
        "ok": true,
        "host": host,
        "type": record,
        "supported": dns::SUPPORTED_TYPES,
        "queries": queries,
    }))
}

/// A/AAAA through the system resolver, exactly like `dns -t A`: it exposes no
/// TTL, so the record carries none.
fn address_query(host: &str, rtype: &str) -> Value {
    let addr = format!("{}:1", host);
    let addrs: Vec<std::net::SocketAddr> = match addr.to_socket_addrs() {
        Ok(addrs) => addrs.collect(),
        Err(error) => return query_error(rtype, "resolve_failed", &error.to_string()),
    };
    let found: Vec<&std::net::SocketAddr> = if rtype.eq_ignore_ascii_case("AAAA") {
        addrs.iter().filter(|a| a.is_ipv6()).collect()
    } else {
        addrs.iter().filter(|a| a.is_ipv4()).collect()
    };
    query_ok(
        rtype,
        found
            .iter()
            .map(|addr| (addr.ip().to_string(), None))
            .collect(),
    )
}

/// Every other type goes through the same UDP resolver `ntc dns` uses.
fn typed_query(host: &str, rtype: dns::RRType) -> Value {
    let label = rtype.label();
    let query = if rtype == dns::RRType::Ptr {
        dns::reverse_name(host).unwrap_or_else(|| host.to_string())
    } else {
        host.to_string()
    };
    match dns::resolve(&query, rtype) {
        Ok(records) => {
            let matching: Vec<dns::Record> = records
                .into_iter()
                .filter(|record| record.rtype == rtype)
                .collect();
            query_ok(
                label,
                matching
                    .iter()
                    .map(|record| (record.render(), Some(record.ttl)))
                    .collect(),
            )
        }
        Err(error) => query_error(label, dns_code(&error), &dns_error_text(&error)),
    }
}

// ── Port sweep ────────────────────────────────────────────────────────────

fn scan_request(body: &[u8]) -> ApiResult {
    let value = payload(body)?;
    let host = text(&value, "host")
        .map(|host| host.trim().to_string())
        .filter(|host| !host.is_empty())
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let timeout_ms = value
        .get("timeout_ms")
        .and_then(|v| v.as_u64())
        .unwrap_or(400)
        .clamp(100, 2000);

    // An explicit `ports` field is taken literally: a blank one is a mistake in
    // the request, not a request for the default range.
    let ports = match value.get("ports").and_then(|v| v.as_str()) {
        Some(spec) => {
            let spec = spec.trim();
            if spec.is_empty() {
                return Err((400, t!("cmd.serve.network_bad_ports", spec)));
            }
            portscan::parse_ports(spec).map_err(|e| (400, t!("cmd.serve.network_bad_ports", e)))?
        }
        None => {
            let top = value.get("top").and_then(|v| v.as_u64()).unwrap_or(100) as usize;
            portscan::TOP_PORTS[..top.clamp(1, portscan::TOP_PORTS.len())].to_vec()
        }
    };
    if ports.is_empty() {
        return Err((400, t!("cmd.serve.network_bad_ports", "empty")));
    }
    if ports.len() > MAX_SCAN_PORTS {
        return Err((400, t!("cmd.serve.network_too_many_ports", MAX_SCAN_PORTS)));
    }

    let ips = portscan::resolve_host(&host, ports[0])
        .map_err(|e| (400, t!("cmd.serve.network_resolve_failed", e)))?;
    // A TCP connect only proves something answered; on this machine the kernel
    // knows which sockets are actually listening.
    let listening = if listen::is_local_host(&host) {
        listen::local_listening_ports().ok()
    } else {
        None
    };
    let timeout = Duration::from_millis(timeout_ms);
    let progress = netscan::SweepProgress::silent(host.clone(), ips.len() * ports.len());
    let swept = netscan::sweep_hosts_async(
        &ips,
        &ports,
        timeout,
        netscan::SCAN_CONCURRENCY,
        &progress,
        |_, _| {},
    );
    let swept = match &listening {
        Some(set) => listen::retain_listening(swept, set),
        None => swept,
    };

    let mut rows: Vec<(u16, &'static str)> = swept
        .iter()
        .flat_map(|(_, hits)| hits.iter().map(|hit| (hit.port, hit.service)))
        .collect();
    rows.sort_by_key(|(port, _)| *port);
    rows.dedup_by_key(|(port, _)| *port);

    let mut requested = ports.clone();
    requested.sort_unstable();
    requested.dedup();

    Ok(json!({
        "ok": true,
        "host": host,
        "ips": ips.iter().map(|ip| ip.to_string()).collect::<Vec<_>>(),
        "ports": requested,
        "timeout_ms": timeout_ms,
        "open": rows
            .iter()
            .map(|(port, service)| json!({ "port": port, "service": service }))
            .collect::<Vec<_>>(),
        "count": rows.len(),
    }))
}

fn print_network_help() {
    println!("{}", t!("cmd.serve.network_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.network_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!(
        "  {}",
        t!(
            "cmd.serve.network_help_port",
            Config::global_get_serve_port(ServeService::Network)
        )
    );
    println!(
        "  {}",
        t!(
            "cmd.serve.network_help_bind",
            Config::global_get_serve_bind(ServeService::Network)
        )
    );
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.network_example"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_is_the_request_builder() {
        assert!(PAGE.contains("ntc network"));
        assert!(PAGE.contains("/api/network/http"));
        assert!(PAGE.contains("/api/network/dns"));
        assert!(PAGE.contains("/api/network/scan"));
        // Every tool the bench offers has a view and a call behind it.
        for endpoint in [
            "/api/network/web",
            "/api/network/ping",
            "/api/network/trace",
            "/api/network/dl",
            "/api/network/up",
            "/api/network/smtp",
            "/api/network/tools",
        ] {
            assert!(PAGE.contains(endpoint), "{} is not on the page", endpoint);
        }
        assert!(!PAGE.contains("<script src="));
        // External tools carry their own explanation and one-click examples.
        for marker in [
            "tool-desc",
            "tool-arglabel",
            "tool-examples",
            "data-example",
        ] {
            assert!(PAGE.contains(marker), "{} is not on the page", marker);
        }
    }

    /// Everything that can be rejected without touching the network must be,
    /// so a malformed body never opens a socket.
    #[test]
    fn http_request_validates_before_sending() {
        let cases = [
            ("not json", 400),
            (r#"{"url":""}"#, 400),
            (r#"{"method":"TRACE","url":"https://example.com"}"#, 400),
            (r#"{"url":"ftp://example.com"}"#, 400),
            (r#"{"url":"example.com"}"#, 400),
            (r#"{"url":"https://example.com","auth":"bearer"}"#, 400),
            (r#"{"url":"https://example.com","auth":"basic"}"#, 400),
            (
                r#"{"url":"https://example.com","headers":[{"name":"x","value":"a\nb"}]}"#,
                400,
            ),
        ];
        for (body, expected) in cases {
            match http_request(body.as_bytes()) {
                Err((status, _)) => assert_eq!(status, expected, "body: {}", body),
                Ok(_) => panic!("accepted {}", body),
            }
        }
    }

    #[test]
    fn dns_request_needs_a_host_and_a_known_type() {
        for body in [
            r#"{"host":"  "}"#,
            r#"{}"#,
            r#"not json"#,
            r#"{"host":"example.com","type":"NOPE"}"#,
        ] {
            match dns_request(body.as_bytes()) {
                Err((400, _)) => {}
                other => panic!("expected a 400 for {}", body),
            }
        }
    }

    #[test]
    fn scan_request_rejects_bad_ranges() {
        for body in [
            r#"{"ports":"99999"}"#,
            r#"{"ports":""}"#,
            r#"{"ports":"1-5000"}"#,
            r#"not json"#,
        ] {
            match scan_request(body.as_bytes()) {
                Err((400, _)) => {}
                other => panic!("expected a 400 for {}", body),
            }
        }
    }

    #[test]
    fn headers_drop_blank_names_and_keep_order() {
        let value: Value = serde_json::from_str(
            r#"{"headers":[{"name":"Accept","value":"*/*"},{"name":"","value":"x"},{"name":"X-A","value":"1"}]}"#,
        )
        .unwrap();
        assert_eq!(
            headers_from(&value).unwrap(),
            vec![
                ("Accept".to_string(), "*/*".to_string()),
                ("X-A".to_string(), "1".to_string())
            ]
        );
    }

    #[test]
    fn address_queries_filter_by_family() {
        let v4 = address_query("127.0.0.1", "A");
        assert_eq!(v4["status"], json!("ok"));
        assert_eq!(v4["records"][0]["value"], json!("127.0.0.1"));
        assert_eq!(v4["records"][0]["ttl"], Value::Null);
        let v6 = address_query("127.0.0.1", "AAAA");
        assert_eq!(v6["records"], json!([]));
    }
}
