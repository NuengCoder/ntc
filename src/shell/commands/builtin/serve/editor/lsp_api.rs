//! Completion, signature and hover endpoints for MQL and `.ntc` files.
//!
//! These call the same `ne::editor::complete`, `ne::mql` and `ne::ntc`
//! engines the TUI language service uses, so results match the terminal
//! editor without duplicating any parses.

use std::path::Path;

use serde_json::{json, Value};

use super::api::HttpRequest;
use super::state::{ApiError, ApiResult};
use crate::shell::commands::builtin::ne::editor::complete;
use crate::shell::commands::builtin::ne::mql;
use crate::shell::commands::builtin::ne::ntc::hover as ntc_hover;

fn body_content(req: &HttpRequest) -> Result<String, ApiError> {
    if req.body.is_empty() {
        return Ok(String::new());
    }
    let value: Value = serde_json::from_slice(&req.body)
        .map_err(|_| ApiError::bad_request("invalid json"))?;
    Ok(value
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string())
}

fn lines_of(content: &str) -> Vec<String> {
    content.lines().map(str::to_string).collect()
}

fn char_to_byte(line: &str, col0: usize) -> usize {
    line.char_indices()
        .nth(col0)
        .map(|(i, _)| i)
        .unwrap_or(line.len())
}

fn word_prefix(line: &str, byte: usize) -> (String, usize) {
    let upto = &line[..byte.min(line.len())];
    let start = upto
        .char_indices()
        .rev()
        .find(|(_, c)| !(c.is_alphanumeric() || *c == '_'))
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    (upto[start..].to_string(), start)
}

fn word_at(line: &str, byte: usize) -> String {
    let byte = byte.min(line.len());
    let mut start = byte;
    for (i, c) in line[..byte].char_indices().rev() {
        if c.is_alphanumeric() || c == '_' {
            start = i;
        } else {
            break;
        }
    }
    let mut end = byte;
    for (i, c) in line[byte..].char_indices() {
        if c.is_alphanumeric() || c == '_' {
            end = byte + i + c.len_utf8();
        } else {
            break;
        }
    }
    line[start..end].to_string()
}

fn item_json(item: &complete::Item) -> Value {
    json!({
        "label": item.label,
        "name": item.name,
        "kind": item.kind.tag(),
        "detail": item.detail,
        "doc": item.doc,
        "sig_params": item.sig_params,
        "return_type": item.return_type,
    })
}

pub fn complete_request(req: &HttpRequest) -> ApiResult {
    let path = req
        .query("path")
        .ok_or_else(|| ApiError::bad_request("missing path"))?;
    let line_no: usize = req
        .query("line")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let col_no: usize = req
        .query("col")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let content = body_content(req)?;
    let lines = lines_of(&content);
    let line_idx = line_no.saturating_sub(1);
    let line = lines.get(line_idx).cloned().unwrap_or_default();
    let byte = char_to_byte(&line, col_no.saturating_sub(1));
    let (prefix, _) = word_prefix(&line, byte);
    if prefix.is_empty() {
        return Ok(json!({ "items": [], "prefix": prefix }));
    }

    let lower_path = path.to_lowercase();
    let items: Vec<complete::Item> = if lower_path.ends_with(".ntc") {
        complete::build_ntc_items(&lines, &prefix)
    } else if let Some(dialect) = complete::dialect_for_path(Path::new(path)) {
        if let Some((class, member_prefix)) = complete::member_context(&lines, line_idx, byte) {
            complete::build_member_items(&lines, &class, &member_prefix)
        } else {
            complete::build_items(&lines, &prefix, Some(dialect))
        }
    } else {
        Vec::new()
    };
    let out: Vec<Value> = items.iter().take(120).map(item_json).collect();
    Ok(json!({ "items": out, "prefix": prefix }))
}

pub fn hover_request(req: &HttpRequest) -> ApiResult {
    let path = req
        .query("path")
        .ok_or_else(|| ApiError::bad_request("missing path"))?;
    let line_no: usize = req
        .query("line")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let col_no: usize = req
        .query("col")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let content = body_content(req)?;
    let lines = lines_of(&content);
    let line_idx = line_no.saturating_sub(1);
    let line = lines.get(line_idx).cloned().unwrap_or_default();
    let byte = char_to_byte(&line, col_no.saturating_sub(1));
    let word = word_at(&line, byte);
    if word.is_empty() {
        return Ok(json!({ "hover": Value::Null }));
    }

    let lower_path = path.to_lowercase();
    let hover: Option<String> = if lower_path.ends_with(".ntc") {
        // Active parameter: count top-level commas since the unmatched `(`.
        let before = &line[..byte.min(line.len())];
        let mut depth = 0usize;
        let mut active = 0usize;
        for c in before.chars().rev() {
            match c {
                ')' => depth += 1,
                '(' => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                ',' if depth == 0 => active += 1,
                _ => {}
            }
        }
        ntc_hover::call_hover(&word, active, &lines)
            .or_else(|| crate::shell::commands::builtin::ne::editor::complete::signature_for(
                &word,
                &lines,
                None,
            )
            .map(|(ret, params, desc)| {
                format!(
                    "{}({}) → {}{}",
                    word,
                    params.join(", "),
                    if ret.is_empty() { String::new() } else { format!("{} ", ret) },
                    desc
                )
            }))
    } else if let Some(dialect) = complete::dialect_for_path(Path::new(path)) {
        complete::signature_for(&word, &lines, Some(dialect))
            .map(|(ret, params, desc)| {
                format!(
                    "{}({}) → {}{}",
                    word,
                    params.join(", "),
                    if ret.is_empty() { String::new() } else { format!("{} ", ret) },
                    desc
                )
            })
            .or_else(|| mql::hover_info(&word).map(str::to_string))
    } else {
        None
    };
    Ok(json!({ "hover": hover }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_prefix_and_at_extract_identifiers() {
        let line = "OrderSen";
        assert_eq!(word_prefix(line, line.len()).0, "OrderSen");
        let line = "x = foo.bar";
        assert_eq!(word_at(line, 10), "bar");
        assert_eq!(word_prefix(line, 7).0, "foo");
    }
}
