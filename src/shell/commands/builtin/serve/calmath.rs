//! `serve calmath` — browser calculator: math, encode, decode and convert.
//!
//! The page is embedded (no build step) and posts to a small JSON API. Every
//! answer comes from the same engines the shell uses — the `math` evaluator and
//! the shared `codec` helpers behind `encode`, `decode` and `cvcode` — so the
//! browser and the CLI can never disagree about a result. Nothing is written to
//! disk and no expression can reach a file or a process.

use super::share::public_base_url;
use super::web;
use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info};
use crate::shell::commands::builtin::enhash;
use crate::shell::commands::support::args::is_help_request;
use crate::shell::commands::support::codec;
use crate::shell::commands::support::net::http::respond;
use crate::shell::commands::support::net::tokenize;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const PAGE: &str = include_str!("assets/calmath_web.html");

/// Formats `encode`, `decode` and `cvcode` understand. `plaintext` (alias
/// `pt`) is the unencoded form: raw text in, raw bytes out.
const FORMATS: &[&str] = &[
    "b64",
    "hex",
    "url",
    "b2",
    "b10",
    "utf8",
    "utf16",
    "ascii",
    "plaintext",
];

/// Hash algorithms `enhash` supports, offered by the Hash tab.
const HASHES: &[&str] = enhash::ALGORITHMS;

/// Longest expression the browser may submit. The parser is recursive and the
/// CLI assumes a human is typing, so the cap keeps a deeply nested `((((…))))`
/// from exhausting a worker thread's stack.
const MAX_EXPR: usize = 512;

pub(crate) fn cmd_serve_calmath(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if is_help_request(&tokens) {
        print_calmath_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Calmath);
    let mut bind = Config::global_get_serve_bind(ServeService::Calmath);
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
    print_info(&t!(
        "cmd.serve.calmath_serving",
        public_base_url(&bind, port)
    ));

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
        ("POST", "/api/calmath/math") => {
            let expr = field(&request.body, "expr").unwrap_or_default();
            answer(stream, math_answer(&expr));
        }
        ("POST", "/api/calmath/codec") => {
            let mode = field(&request.body, "mode").unwrap_or_default();
            let format = field(&request.body, "format")
                .unwrap_or_else(|| "b64".to_string())
                .to_lowercase();
            let to = field(&request.body, "to")
                .unwrap_or_else(|| "hex".to_string())
                .to_lowercase();
            let input = field(&request.body, "input").unwrap_or_default();
            answer(stream, codec_answer(&mode, &format, &to, &input));
        }
        // The page builds its algorithm picker from this list, so the browser
        // and `enhash` can never disagree about what is supported.
        ("GET", "/api/calmath/hash") => {
            answer(stream, Ok(json!({ "ok": true, "algorithms": HASHES })));
        }
        ("POST", "/api/calmath/hash") => {
            let algorithm = field(&request.body, "algorithm").unwrap_or_default();
            let input = field(&request.body, "input").unwrap_or_default();
            answer(stream, hash_answer(&algorithm, &input));
        }
        _ => web::error_response(stream, 404, "not found"),
    }
}

fn answer(stream: &mut TcpStream, result: Result<Value, String>) {
    match result {
        Ok(value) => web::json_response(stream, 200, &value),
        Err(message) => web::error_response(stream, 400, &message),
    }
}

fn field(body: &[u8], key: &str) -> Option<String> {
    web::body_json(body)?.get(key)?.as_str().map(str::to_string)
}

fn is_format(format: &str) -> bool {
    FORMATS.contains(&format)
}

/// `math` tab: one expression in, the rendered result out. Errors keep the
/// engine's message, which already names the offending token.
fn math_answer(expr: &str) -> Result<Value, String> {
    let expr = expr.trim();
    if expr.is_empty() {
        return Err(t!("cmd.serve.calmath_empty_expression"));
    }
    if expr.chars().count() > MAX_EXPR {
        return Err(t!("cmd.serve.calmath_expression_too_long", MAX_EXPR));
    }
    match crate::shell::commands::builtin::math::math::evaluate(expr) {
        Ok(result) => Ok(json!({ "ok": true, "expr": expr, "result": result })),
        Err(e) => Err(e.to_string()),
    }
}

/// Encode / decode / convert tabs. `format` is the source format and `to` the
/// conversion target (`convert` only).
fn codec_answer(mode: &str, format: &str, to: &str, input: &str) -> Result<Value, String> {
    if !is_format(format) {
        return Err(t!("encode.unknown_format_generic", format));
    }
    match mode {
        "encode" => {
            // Encoding to the unencoded form is the identity.
            if codec::is_plaintext_type(format) {
                return Ok(json!({
                    "ok": true,
                    "output": input,
                    "bytes": input.len(),
                    "binary": false,
                }));
            }
            let output =
                codec::encode_by_format(input.as_bytes(), format).map_err(|e| e.to_string())?;
            Ok(json!({
                "ok": true,
                "output": output,
                "bytes": input.len(),
                "binary": false,
            }))
        }
        "decode" => {
            let decoded = codec::decode_by_format(input, format).map_err(|e| e.to_string())?;
            Ok(byte_answer(decoded))
        }
        "convert" => {
            if !is_format(to) {
                return Err(t!("encode.unknown_format_generic", to));
            }
            let decoded = codec::decode_by_format(input, format).map_err(|e| e.to_string())?;
            if codec::is_plaintext_type(to) {
                return Ok(byte_answer(decoded));
            }
            let output = codec::encode_by_format(&decoded, to).map_err(|e| e.to_string())?;
            Ok(json!({
                "ok": true,
                "output": output,
                "bytes": decoded.len(),
                "binary": false,
            }))
        }
        other => Err(t!("cmd.serve.calmath_unknown_mode", other)),
    }
}

/// Hash tab: the same `enhash` engines the CLI uses, over the raw bytes of the
/// textarea. The canonical name is echoed back so the UI can label the result.
fn hash_answer(algorithm: &str, input: &str) -> Result<Value, String> {
    let algorithm = algorithm.trim().to_ascii_lowercase();
    let Some(canonical) = enhash::canonical_algorithm(&algorithm) else {
        return Err(t!("enhash.unknown_algorithm", algorithm));
    };
    let output = enhash::digest(canonical, input.as_bytes())
        .ok_or_else(|| t!("enhash.unknown_algorithm", &algorithm))?;
    Ok(json!({
        "ok": true,
        "algorithm": canonical,
        "output": output,
        "bytes": input.len(),
        "algorithms": HASHES,
    }))
}

/// Decoded bytes that are not text are shown as the same hex preview the CLI
/// prints, so binary payloads stay readable instead of turning into mojibake.
fn byte_answer(bytes: Vec<u8>) -> Value {
    match String::from_utf8(bytes) {
        Ok(text) => json!({
            "ok": true,
            "output": text,
            "bytes": text.len(),
            "binary": false,
        }),
        Err(e) => {
            let bytes = e.into_bytes();
            json!({
                "ok": true,
                "output": codec::hex_preview(&bytes),
                "bytes": bytes.len(),
                "binary": true,
            })
        }
    }
}

fn print_calmath_help() {
    println!("{}", t!("cmd.serve.calmath_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.calmath_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!(
        "  {}",
        t!(
            "cmd.serve.calmath_help_port",
            Config::global_get_serve_port(ServeService::Calmath)
        )
    );
    println!(
        "  {}",
        t!(
            "cmd.serve.calmath_help_bind",
            Config::global_get_serve_bind(ServeService::Calmath)
        )
    );
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.calmath_example"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_is_the_calmath_ui() {
        assert!(PAGE.contains("ntc calmath"));
        assert!(PAGE.contains("/api/calmath/math"));
        assert!(PAGE.contains("/api/calmath/codec"));
        assert!(PAGE.contains("/api/calmath/hash"));
        assert!(!PAGE.contains("<script src="));
    }

    #[test]
    fn hash_answers_every_algorithm() {
        for algorithm in HASHES {
            let answer = hash_answer(algorithm, "abc").expect(algorithm);
            assert_eq!(answer["algorithm"], *algorithm);
            assert_eq!(answer["bytes"], 3);
            assert!(!answer["output"].as_str().expect("digest").is_empty());
            assert_eq!(
                answer["algorithms"].as_array().expect("list").len(),
                HASHES.len()
            );
        }
        assert_eq!(
            hash_answer("SHA-256", "abc").expect("sha256")["output"],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hash_answer("sha", "abc").expect("alias")["algorithm"],
            "sha256"
        );
        assert!(hash_answer("nope", "abc").is_err());
        assert!(hash_answer("", "abc").is_err());
    }

    /// The page's format selects are plain HTML, so keep them in step with the
    /// list the API accepts.
    #[test]
    fn page_offers_every_supported_format() {
        for format in FORMATS {
            assert!(
                PAGE.contains(&format!("value=\"{}\"", format)),
                "page has no option for {}",
                format
            );
        }
    }

    #[test]
    fn math_answers_and_rejects_bad_input() {
        let ok = math_answer("(2^8 - 1) / 7").expect("result");
        let value: f64 = ok["result"]
            .as_str()
            .expect("rendered result")
            .parse()
            .expect("number");
        assert!((value - 255.0 / 7.0).abs() < 1e-9, "got {}", value);
        assert!(math_answer("sqrt(144)").is_ok());
        assert!(math_answer("1+/2").is_err());
        assert!(math_answer("").is_err());
        assert!(math_answer(&"(".repeat(MAX_EXPR + 1)).is_err());
    }

    #[test]
    fn codec_round_trips_all_three_modes() {
        let encoded = codec_answer("encode", "b64", "hex", "hello").expect("encode");
        assert_eq!(encoded["output"], "aGVsbG8=");
        let decoded = codec_answer("decode", "b64", "hex", "aGVsbG8=").expect("decode");
        assert_eq!(decoded["output"], "hello");
        assert_eq!(decoded["bytes"], 5);
        let converted = codec_answer("convert", "b64", "hex", "aGVsbG8=").expect("convert");
        assert_eq!(converted["output"], "68656c6c6f");
        let plain = codec_answer("convert", "hex", "plaintext", "68656c6c6f").expect("plaintext");
        assert_eq!(plain["output"], "hello");
    }

    #[test]
    fn codec_reports_binary_and_rejects_unknown_formats() {
        let binary = codec_answer("decode", "hex", "hex", "ff00").expect("binary");
        assert_eq!(binary["binary"], true);
        assert_eq!(binary["bytes"], 2);
        assert!(binary["output"]
            .as_str()
            .expect("preview")
            .starts_with("ff 00"));
        assert!(codec_answer("encode", "nope", "hex", "hi").is_err());
        assert!(codec_answer("convert", "b64", "nope", "aGk=").is_err());
        assert!(codec_answer("nope", "b64", "hex", "hi").is_err());
    }
}
