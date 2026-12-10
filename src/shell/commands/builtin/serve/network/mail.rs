//! The SMTP tester: send one message with explicit credentials.
//!
//! `smtp` in the terminal is profile-driven — you create a profile once, then
//! send through it. A browser tab that is being used to *test* a mail server
//! has the credentials at hand and nothing stored, so the page takes them per
//! request and hands them to the same delivery path `smtp send` uses. The port
//! still decides the transport (implicit TLS on 465, STARTTLS on 587), so a
//! successful test here means the same settings work in the shell.

use crate::shell::commands::builtin::smtp::send::send_test_mail;
use crate::t;
use serde_json::{json, Value};
use std::time::Instant;

/// Longest message the page may send.
const MAX_BODY: usize = 256 * 1024;

fn text(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// `POST /api/network/smtp` — deliver one message.
pub(super) fn send(body: &Value) -> Result<Value, (u16, String)> {
    let server = text(body, "server").ok_or((400, t!("cmd.serve.network_smtp_server")))?;
    let user = text(body, "user").ok_or((400, t!("cmd.serve.network_smtp_user")))?;
    let password = body
        .get("password")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let port = body
        .get("port")
        .and_then(|v| v.as_u64())
        .unwrap_or(587)
        .clamp(1, 65_535) as u16;
    let to: Vec<String> = text(body, "to")
        .map(|list| {
            list.split(',')
                .map(|address| address.trim().to_string())
                .filter(|address| !address.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if to.is_empty() {
        return Err((400, t!("cmd.serve.network_smtp_to")));
    }
    let subject = text(body, "subject").ok_or((400, t!("cmd.serve.network_smtp_subject")))?;
    let message = body
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if message.len() > MAX_BODY {
        return Err((400, t!("cmd.serve.network_body_too_large", MAX_BODY)));
    }
    let html = body.get("html").and_then(|v| v.as_bool()).unwrap_or(false);

    let started = Instant::now();
    send_test_mail(
        &server, port, &user, &password, &to, &subject, &message, html,
    )
    .map_err(|e| (502, t!("cmd.serve.network_smtp_failed", format!("{:#}", e))))?;

    Ok(json!({
        "ok": true,
        "server": server,
        "port": port,
        "to": to,
        "subject": subject,
        "elapsed_ms": started.elapsed().as_millis() as u64,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_needs_a_server_credentials_and_a_recipient() {
        assert!(send(&json!({})).is_err());
        assert!(send(&json!({"server": "smtp.example.com"})).is_err());
        assert!(send(&json!({"server": "smtp.example.com", "user": "me@example.com"})).is_err());
        assert!(send(&json!({
            "server": "smtp.example.com",
            "user": "me@example.com",
            "to": "you@example.com",
        }))
        .is_err());
    }

    #[test]
    fn an_oversized_body_is_refused_before_connecting() {
        let big = "x".repeat(MAX_BODY + 1);
        assert!(send(&json!({
            "server": "smtp.example.com",
            "user": "me@example.com",
            "to": "you@example.com",
            "subject": "hi",
            "body": big,
        }))
        .is_err());
    }
}
