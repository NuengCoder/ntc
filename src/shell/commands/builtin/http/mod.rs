pub(crate) mod completion;
pub(crate) mod help;
use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use crate::navigator::Navigator;
use crate::shell::commands::support::json as json_out;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

#[derive(Default)]
struct RequestConfig {
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
    silent: bool,
    output: Option<String>,
    verbose: bool,
    json_body: Option<String>,
    auth: Option<String>,
    bearer: Option<String>,
    query: Vec<(String, String)>,
    timeout: u64,
    no_pretty: bool,
    /// `--json-out`: emit the response envelope instead of the text view.
    json_out: bool,
}

const KNOWN_METHODS: &[&str] = &["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "QUERY"];

/// Returns `(method, remaining_args)`. Falls back to GET when the first word
/// is not a known method, so `http https://…` still works.
fn split_method(args: &str) -> (String, &str) {
    let args = args.trim();
    let (first, rest) = match args.split_once(char::is_whitespace) {
        Some((f, r)) => (f, r.trim()),
        None => (args, ""),
    };
    let upper = first.to_uppercase();
    if KNOWN_METHODS.contains(&upper.as_str()) {
        (upper, rest)
    } else {
        ("GET".to_string(), args)
    }
}

fn has_header(cfg: &RequestConfig, name: &str) -> bool {
    cfg.headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case(name))
}

pub fn cmd_http(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let first = args.split_whitespace().next().unwrap_or("");
    if first.is_empty() || first == "help" || first == "--help" || first == "-h" {
        print_help();
        return Ok(false);
    }

    let (method, rest) = split_method(args);
    // `--json-out` must be detected before parsing so even a bad argument list
    // reports a JSON envelope instead of a human error line.
    let wants_json = json_out::requested_flag(args, "--json-out");
    let cfg = match parse_request(&method, rest) {
        Ok(cfg) => cfg,
        Err(error) => {
            if wants_json {
                json_out::emit_error("http", "invalid_arguments", &format!("{error:#}"))?;
                return Ok(false);
            }
            return Err(error);
        }
    };
    match execute_request(&cfg) {
        Ok(()) => Ok(false),
        Err(error) => {
            if cfg.json_out {
                json_out::emit_error("http", "request_failed", &format!("{error:#}"))?;
                Ok(false)
            } else {
                Err(error)
            }
        }
    }
}

fn parse_request(method: &str, args: &str) -> Result<RequestConfig> {
    let tokens = tokenize(args);
    let mut cfg = RequestConfig {
        method: method.to_string(),
        timeout: 30,
        ..Default::default()
    };
    let mut i = 0;
    let mut url_found = false;

    while i < tokens.len() {
        let t = &tokens[i];
        match t.as_str() {
            "-H" | "--header" => {
                i += 1;
                let h = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.http.missing_header")))?;
                if let Some((k, v)) = h.split_once(':') {
                    cfg.headers
                        .push((k.trim().to_string(), v.trim().to_string()));
                } else {
                    anyhow::bail!("{}", t!("cmd.http.invalid_header", h));
                }
            }
            "-d" | "--data" | "--body" => {
                i += 1;
                cfg.body = Some(
                    tokens
                        .get(i)
                        .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.http.missing_body_data")))?
                        .clone(),
                );
            }
            "-s" | "--silent" => cfg.silent = true,
            "-o" | "--output" => {
                i += 1;
                cfg.output = Some(
                    tokens
                        .get(i)
                        .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.http.missing_filename")))?
                        .clone(),
                );
            }
            "-v" | "--verbose" => cfg.verbose = true,
            "--json-out" => cfg.json_out = true,
            "--json" => {
                i += 1;
                cfg.json_body = Some(
                    tokens
                        .get(i)
                        .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.http.missing_json")))?
                        .clone(),
                );
            }
            "-a" | "--auth" => {
                i += 1;
                cfg.auth = Some(
                    tokens
                        .get(i)
                        .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.http.missing_auth")))?
                        .clone(),
                );
            }
            "--bearer" => {
                i += 1;
                cfg.bearer = Some(
                    tokens
                        .get(i)
                        .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.http.missing_bearer")))?
                        .clone(),
                );
            }
            "-q" | "--query" => {
                i += 1;
                let q = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.http.missing_query")))?
                    .clone();
                if let Some((k, v)) = q.split_once('=') {
                    cfg.query.push((k.to_string(), v.to_string()));
                } else {
                    anyhow::bail!("{}", t!("cmd.http.invalid_query", q));
                }
            }
            "-t" | "--timeout" => {
                i += 1;
                let secs = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.http.missing_timeout")))?
                    .clone();
                cfg.timeout = secs
                    .parse()
                    .map_err(|_| anyhow::anyhow!("{}", t!("cmd.http.invalid_timeout", secs)))?;
            }
            "--no-pretty" => cfg.no_pretty = true,
            "--" => break,
            _ => {
                if !url_found {
                    cfg.url = tokens[i].clone();
                    url_found = true;
                }
            }
        }
        i += 1;
    }

    if cfg.url.is_empty() {
        anyhow::bail!("{}", t!("cmd.http.url_required"));
    }

    Ok(cfg)
}

fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single = false;
    let mut in_double = false;

    for ch in input.chars() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            ' ' | '\t' if !in_single && !in_double => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn build_url(base: &str, query: &[(String, String)]) -> String {
    if query.is_empty() {
        return base.to_string();
    }
    let params: Vec<String> = query
        .iter()
        .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
        .collect();
    let sep = if base.contains('?') { "&" } else { "?" };
    format!("{}{}{}", base, sep, params.join("&"))
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

/// One HTTP exchange, shared by the `http` command and the `serve network`
/// request builder so the terminal and the browser hit the wire the same way.
pub(crate) struct HttpCall<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: &'a [(String, String)],
    pub body: &'a str,
    /// `Authorization: Bearer ...`, already unwrapped.
    pub bearer: Option<&'a str>,
    /// `user:password` for HTTP basic auth.
    pub auth: Option<&'a str>,
    pub timeout: u64,
}

/// The parts of a response both front ends need.
pub(crate) struct HttpOutcome {
    pub status: u16,
    pub status_text: String,
    pub elapsed: Duration,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// Send one request and read the whole response. A non-2xx status is a normal
/// answer, not an error: only transport failures come back as `Err`.
pub(crate) fn send(call: &HttpCall<'_>) -> Result<HttpOutcome> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(call.timeout)))
        .http_status_as_error(false)
        .build()
        .new_agent();

    let mut req_builder = ureq::http::Request::builder()
        .method(call.method)
        .uri(call.url);

    for (k, v) in call.headers {
        req_builder = req_builder.header(k.as_str(), v.as_str());
    }

    if let Some(token) = call.bearer {
        req_builder = req_builder.header("Authorization", &format!("Bearer {}", token));
    }

    if let Some(up) = call.auth {
        let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, up);
        req_builder = req_builder.header("Authorization", &format!("Basic {}", encoded));
    }

    let start = Instant::now();
    let response = if call.body.is_empty() {
        agent.run(
            req_builder
                .body(())
                .map_err(|e| anyhow::anyhow!("{}", t!("cmd.http.invalid_request", e)))?,
        )
    } else {
        agent.run(
            req_builder
                .body(call.body.to_string())
                .map_err(|e| anyhow::anyhow!("{}", t!("cmd.http.invalid_body", e)))?,
        )
    }
    .with_context(|| {
        t!(
            "cmd.http.request_failed",
            call.method.to_string(),
            call.url.to_string()
        )
        .to_string()
    })?;

    let elapsed = start.elapsed();
    let status = response.status();
    let unknown = t!("cmd.http.unknown_status");
    let status_text = status.canonical_reason().unwrap_or(&unknown).to_string();
    let headers: Vec<(String, String)> = response
        .headers()
        .iter()
        .map(|(n, v)| {
            (
                n.as_str().to_string(),
                v.to_str().unwrap_or("<binary>").to_string(),
            )
        })
        .collect();
    let body = response.into_body().read_to_string().unwrap_or_default();

    Ok(HttpOutcome {
        status: status.as_u16(),
        status_text,
        elapsed,
        headers,
        body,
    })
}

fn execute_request(cfg: &RequestConfig) -> Result<()> {
    let url = build_url(&cfg.url, &cfg.query);

    // A JSON body gets its content type unless the caller already set one.
    let mut headers = cfg.headers.clone();
    if cfg.json_body.is_some() && !has_header(cfg, "content-type") {
        headers.push(("Content-Type".to_string(), "application/json".to_string()));
    }
    let body_to_send = cfg
        .json_body
        .clone()
        .or_else(|| cfg.body.clone())
        .unwrap_or_default();

    if cfg.method == "QUERY" {
        if body_to_send.is_empty() {
            eprintln!("{}", t!("cmd.http.query_no_body").yellow());
        } else if cfg.json_body.is_none() && !has_header(cfg, "content-type") {
            eprintln!("{}", t!("cmd.http.query_no_content_type").yellow());
        }
    }

    if cfg.verbose {
        eprintln!(
            "{} {} {}",
            t!("cmd.http.verbose_prefix").blue().bold(),
            cfg.method.blue().bold(),
            url.blue()
        );
        for (k, v) in &headers {
            eprintln!(
                "{} {}: {}",
                t!("cmd.http.verbose_prefix").blue(),
                k.cyan(),
                v
            );
        }
        if cfg.bearer.is_some() {
            eprintln!(
                "{} {} {}",
                t!("cmd.http.verbose_prefix").blue(),
                t!("cmd.http.authorization_label"),
                t!("cmd.http.bearer_placeholder").dimmed()
            );
        }
        if cfg.auth.is_some() {
            eprintln!(
                "{} {} {}",
                t!("cmd.http.verbose_prefix").blue(),
                t!("cmd.http.authorization_label"),
                t!("cmd.http.basic_placeholder").dimmed()
            );
        }
        if !body_to_send.is_empty() {
            let preview: String = body_to_send.chars().take(500).collect();
            eprintln!("{}", t!("cmd.http.verbose_prefix").blue());
            if body_to_send.chars().count() <= 500 {
                eprintln!(
                    "{} {}",
                    t!("cmd.http.verbose_prefix").blue(),
                    preview.dimmed()
                );
            } else {
                eprintln!(
                    "{} {}...",
                    t!("cmd.http.verbose_prefix").blue(),
                    preview.dimmed()
                );
            }
        }
    }

    let outcome = send(&HttpCall {
        method: &cfg.method,
        url: &url,
        headers: &headers,
        body: &body_to_send,
        bearer: cfg.bearer.as_deref(),
        auth: cfg.auth.as_deref(),
        timeout: cfg.timeout,
    })?;

    let status = outcome.status;
    let status_text = outcome.status_text;
    let headers = outcome.headers;
    let body = outcome.body;
    let byte_count = body.len();
    let elapsed = outcome.elapsed;

    if cfg.json_out {
        const MAX_JSON_BODY: usize = 1024 * 1024;
        let (shown, truncated) = truncate_utf8(&body, MAX_JSON_BODY);
        let body_json = if truncated {
            Value::Null
        } else {
            serde_json::from_str::<Value>(&body).unwrap_or(Value::Null)
        };
        if let Some(path) = &cfg.output {
            std::fs::write(path, &body)
                .with_context(|| t!("cmd.http.write_fail", path).to_string())?;
        }
        // Deterministic order for machine consumers (the wire order is not a
        // contract).
        let mut sorted_headers = headers.clone();
        sorted_headers.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        let data = json!({
            "method": &cfg.method,
            "url": &url,
            "status": status,
            "status_text": status_text,
            "elapsed_ms": elapsed.as_millis() as u64,
            "headers": sorted_headers
                .iter()
                .map(|(name, value)| json!([name, value]))
                .collect::<Vec<_>>(),
            "body": shown,
            "body_json": body_json,
            "truncated": truncated,
        });
        json_out::emit("http", data)?;
        return Ok(());
    }

    if !cfg.silent {
        let status_line = t!("cmd.http.status_line", &cfg.method, &cfg.url, status);
        if (200..300).contains(&status) {
            print!("{}", status_line.green().bold());
        } else if status >= 500 {
            print!("{}", status_line.red().bold());
        } else if (400..500).contains(&status) {
            print!("{}", status_line.yellow().bold());
        } else {
            print!("{}", status_line.cyan().bold());
        }
        println!(
            "{}  {}",
            format_elapsed(elapsed).dimmed(),
            t!("cmd.http.byte_count", byte_count).dimmed()
        );

        println!("{}", format!("{} {}", status, status_text).dimmed());
        for (name, value) in &headers {
            println!("{}: {}", name.cyan(), value);
        }
        println!();
    }

    if let Some(path) = &cfg.output {
        std::fs::write(path, &body).with_context(|| t!("cmd.http.write_fail", path).to_string())?;
        if !cfg.silent {
            crate::output::print_success(&t!("cmd.http.saved_bytes", byte_count, path));
        }
    } else if cfg.silent {
        println!("{}", body);
    } else if !body.is_empty() {
        if cfg.no_pretty {
            println!("{}", body);
        } else {
            let should_pretty = body.trim().starts_with('{') || body.trim().starts_with('[');
            if should_pretty {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
                    if let Ok(pretty) = serde_json::to_string_pretty(&v) {
                        highlight_json(&pretty);
                    } else {
                        println!("{}", body);
                    }
                } else {
                    println!("{}", body);
                }
            } else {
                println!("{}", body);
            }
        }
    }

    Ok(())
}

fn format_elapsed(d: Duration) -> String {
    let ms = d.as_millis();
    if ms < 1000 {
        format!("{}ms", ms)
    } else {
        let secs = ms as f64 / 1000.0;
        format!("{:.1}s", secs)
    }
}

/// Split `text` at `max` bytes without breaking a UTF-8 character.
/// Returns the kept prefix and whether anything was dropped.
pub(crate) fn truncate_utf8(text: &str, max: usize) -> (&str, bool) {
    if text.len() <= max {
        return (text, false);
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    (&text[..end], true)
}

fn highlight_json(text: &str) {
    for line in text.lines() {
        let trimmed = line.trim();
        let prefix = &line[..line.len() - trimmed.len()];
        if trimmed.starts_with('"') {
            let mut after_key = String::new();
            let mut colon = false;
            for (i, ch) in trimmed.char_indices() {
                if ch == ':' {
                    let key = &trimmed[..i];
                    let rest = &trimmed[i..];
                    after_key = format!("{}{}", key.cyan().bold(), rest);
                    colon = true;
                    break;
                }
            }
            if colon {
                println!("{}{}", prefix, after_key);
            } else {
                println!("{}{}", prefix, trimmed.cyan());
            }
        } else if trimmed.starts_with('{')
            || trimmed.starts_with('}')
            || trimmed.starts_with('[')
            || trimmed.starts_with(']')
        {
            println!("{}{}", prefix, trimmed.dimmed());
        } else if trimmed.starts_with("null") {
            println!("{}{}", prefix, trimmed.dimmed().italic());
        } else if trimmed.starts_with("true") || trimmed.starts_with("false") {
            println!("{}{}", prefix, trimmed.yellow().bold());
        } else {
            println!("{}{}", prefix, trimmed.green());
        }
    }
}

fn print_help() {
    println!("{}", t!("cmd.http.help_title").bold());
    println!();
    println!("{}", t!("cmd.http.help_usage_title").bold());
    println!("  {}", t!("cmd.http.help_usage_line"));
    println!("  {}", t!("cmd.http.help_usage_default"));
    println!();
    println!("{}", t!("cmd.http.help_methods_title").bold());
    println!("  {}", t!("cmd.http.help_methods"));
    println!();
    println!("{}", t!("cmd.http.help_options_title").bold());
    println!("  {}", t!("cmd.http.help_header"));
    println!("  {}", t!("cmd.http.help_body"));
    println!("  {}", t!("cmd.http.help_json"));
    println!("  {}", t!("cmd.http.help_json_out"));
    println!("  {}", t!("cmd.http.help_query"));
    println!("  {}", t!("cmd.http.help_auth"));
    println!("  {}", t!("cmd.http.help_bearer"));
    println!("  {}", t!("cmd.http.help_timeout"));
    println!("  {}", t!("cmd.http.help_silent"));
    println!("  {}", t!("cmd.http.help_output"));
    println!("  {}", t!("cmd.http.help_verbose"));
    println!("  {}", t!("cmd.http.help_no_pretty"));
    println!("  {}", t!("cmd.http.help_help"));
    println!();
    println!("{}", t!("cmd.http.help_examples_title").bold());
    println!("  {}", t!("cmd.http.help_example1"));
    println!("  {}", t!("cmd.http.help_example2"));
    println!("  {}", t!("cmd.http.help_example3"));
    println!("  {}", t!("cmd.http.help_example4"));
    println!("  {}", t!("cmd.http.help_example5"));
    println!("  {}", t!("cmd.http.help_example6"));
    println!("  {}", t!("cmd.http.help_example7"));
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "http",
    aliases: &[],
    help_topic: None,
    flags: FlagPolicy::CommandOwnsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: true,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_http),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_simple() {
        let t = tokenize("GET https://example.com");
        assert_eq!(t, vec!["GET", "https://example.com"]);
    }

    #[test]
    fn test_tokenize_quoted() {
        let t = tokenize("GET -H \"Content-Type: application/json\" -d 'hello world'");
        assert_eq!(
            t,
            vec![
                "GET",
                "-H",
                "Content-Type: application/json",
                "-d",
                "hello world"
            ]
        );
    }

    #[test]
    fn test_tokenize_mixed_quotes() {
        let t = tokenize("-H \"key: value\" -d '{\"name\":\"test\"}'");
        assert_eq!(t, vec!["-H", "key: value", "-d", "{\"name\":\"test\"}"]);
    }

    #[test]
    fn test_tokenize_empty() {
        let t = tokenize("");
        assert!(t.is_empty());
    }

    #[test]
    fn test_build_url_no_query() {
        assert_eq!(build_url("https://example.com", &[]), "https://example.com");
    }

    #[test]
    fn test_build_url_with_query() {
        let q = vec![("q".into(), "hello".into()), ("page".into(), "1".into())];
        let url = build_url("https://example.com/search", &q);
        assert_eq!(url, "https://example.com/search?q=hello&page=1");
    }

    #[test]
    fn test_build_url_existing_query() {
        let q = vec![("page".into(), "2".into())];
        let url = build_url("https://example.com/search?q=test", &q);
        assert_eq!(url, "https://example.com/search?q=test&page=2");
    }

    #[test]
    fn test_url_encode_safe() {
        assert_eq!(url_encode("hello"), "hello");
        assert_eq!(url_encode("a b"), "a%20b");
    }

    #[test]
    fn test_url_encode_special() {
        assert_eq!(url_encode("hello world!"), "hello%20world%21");
        assert_eq!(url_encode("a/b?c"), "a%2Fb%3Fc");
    }

    #[test]
    fn test_format_elapsed_ms() {
        assert_eq!(format_elapsed(Duration::from_millis(0)), "0ms");
        assert_eq!(format_elapsed(Duration::from_millis(500)), "500ms");
        assert_eq!(format_elapsed(Duration::from_millis(999)), "999ms");
    }

    #[test]
    fn test_format_elapsed_seconds() {
        assert_eq!(format_elapsed(Duration::from_secs(1)), "1.0s");
        assert_eq!(format_elapsed(Duration::from_secs(2)), "2.0s");
        assert_eq!(format_elapsed(Duration::from_millis(1500)), "1.5s");
    }

    #[test]
    fn test_highlight_json_no_panic() {
        // Just ensure it doesn't panic on various inputs
        highlight_json("{}");
        highlight_json("{\"key\": \"value\"}");
        highlight_json("[1, 2, 3]");
        highlight_json("null");
        highlight_json("true");
        highlight_json("");
        highlight_json("plain text");
    }

    #[test]
    fn test_split_method_query() {
        let (m, rest) = split_method("QUERY https://example.com -v");
        assert_eq!(m, "QUERY");
        assert_eq!(rest, "https://example.com -v");
    }

    #[test]
    fn test_split_method_lowercase() {
        let (m, rest) = split_method("query https://example.com");
        assert_eq!(m, "QUERY");
        assert_eq!(rest, "https://example.com");
    }

    #[test]
    fn test_split_method_tab_separator() {
        let (m, rest) = split_method("QUERY\thttps://example.com");
        assert_eq!(m, "QUERY");
        assert_eq!(rest, "https://example.com");
    }

    #[test]
    fn test_split_method_default_get() {
        let (m, rest) = split_method("https://example.com -v");
        assert_eq!(m, "GET");
        assert_eq!(rest, "https://example.com -v");
    }

    #[test]
    fn test_split_method_only_method() {
        let (m, rest) = split_method("QUERY");
        assert_eq!(m, "QUERY");
        assert_eq!(rest, "");
    }

    #[test]
    fn test_parse_request_query_json() {
        let cfg = parse_request("QUERY", "https://example.com --json '{\"q\":1}'").unwrap();
        assert_eq!(cfg.method, "QUERY");
        assert_eq!(cfg.url, "https://example.com");
        assert_eq!(cfg.json_body.as_deref(), Some("{\"q\":1}"));
    }

    #[test]
    fn test_has_header_case_insensitive() {
        let cfg = RequestConfig {
            headers: vec![("Content-Type".into(), "application/json".into())],
            ..Default::default()
        };
        assert!(has_header(&cfg, "content-type"));
        assert!(!has_header(&cfg, "accept"));
    }

    #[test]
    fn test_parse_request_json_out() {
        let cfg = parse_request("GET", "https://example.com --json-out").unwrap();
        assert!(cfg.json_out);
        assert!(cfg.json_body.is_none());
    }

    #[test]
    fn test_json_out_does_not_consume_a_body() {
        let cfg =
            parse_request("POST", "https://example.com --json '{\"a\":1}' --json-out").unwrap();
        assert_eq!(cfg.json_body.as_deref(), Some("{\"a\":1}"));
        assert!(cfg.json_out);
    }

    #[test]
    fn test_truncate_utf8_short_text_is_untouched() {
        assert_eq!(truncate_utf8("hello", 10), ("hello", false));
        assert_eq!(truncate_utf8("hello", 5), ("hello", false));
    }

    #[test]
    fn test_truncate_utf8_stops_on_a_char_boundary() {
        assert_eq!(truncate_utf8("hello", 3), ("hel", true));
        // "é" is two bytes, so a 3-byte cut must fall back to 2.
        assert_eq!(truncate_utf8("ééé", 3), ("é", true));
        assert_eq!(truncate_utf8("ééé", 4), ("éé", true));
    }
}
