//! `scan waep` in the browser: web-path enumeration.
//!
//! The same engine as the shell command — `parse_target`, the built-in word
//! list, the link harvesting on the base page, the soft-404 baseline and the
//! concurrent prober — with the hits returned as data instead of printed rows.
//! The page can therefore offer filters the terminal cannot: sort by status,
//! hide redirects, copy a hit as a URL.

use crate::shell::commands::builtin::scan::netscan::webpath::{self, Options, Target};
use crate::t;
use serde_json::{json, Value};
use std::collections::HashSet;

/// One request may not probe more paths than this: the page has to answer in
/// a browser-friendly time, and a bigger word list belongs to the CLI.
const MAX_WORDS: usize = 2000;
/// Hits kept in the reply.
const MAX_HITS: usize = 500;
/// Deepest descent the page offers.
const MAX_DEPTH: usize = 3;
/// A recursive level only follows this many directory-looking hits.
const LEVEL_FANOUT: usize = 8;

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

/// `POST /api/network/web` — enumerate paths under one target.
pub(super) fn run(body: &Value) -> Result<Value, (u16, String)> {
    let spec = text(body, "target").ok_or((400, t!("cmd.serve.network_target_required")))?;
    let target =
        webpath::parse_target(&spec).map_err(|e| (400, t!("cmd.serve.network_bad_target", e)))?;

    let mut opts = Options::default();
    if let Some(ms) = number(body, "timeout_ms") {
        opts.timeout_ms = ms.clamp(200, 30_000);
    }
    if let Some(n) = number(body, "concurrency") {
        opts.concurrency = n.clamp(1, 64) as usize;
    }
    match text(body, "method").as_deref() {
        Some(method) => {
            let method = method.to_uppercase();
            if method != "GET" && method != "HEAD" {
                return Err((400, t!("cmd.scan.waep_bad_method", method)));
            }
            opts.method = method;
        }
        None => {}
    }
    if let Some(agent) = text(body, "user_agent") {
        opts.user_agent = agent;
    }
    if let Some(headers) = body.get("headers").and_then(|v| v.as_array()) {
        for header in headers.iter().take(32) {
            let name = header.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let value = header.get("value").and_then(|v| v.as_str()).unwrap_or("");
            if name.trim().is_empty() || name.contains(['\r', '\n']) || value.contains(['\r', '\n'])
            {
                return Err((400, t!("cmd.serve.network_headers_invalid")));
            }
            opts.headers
                .push((name.trim().to_string(), value.trim().to_string()));
        }
    }

    // Words: the built-in list, plus whatever the page pasted, plus the links
    // the base page itself shows.
    let mut words: Vec<String> = webpath::default_words()
        .iter()
        .map(|word| word.to_string())
        .collect();
    if let Some(extra) = text(body, "words") {
        let parsed = webpath::parse_words(&extra);
        if !parsed.is_empty() {
            words = parsed;
        }
    }
    if let Some(html) = webpath::fetch_page(&target, &opts) {
        let links = webpath::extract_links(&html, &target);
        if !links.is_empty() {
            let mut merged = links;
            merged.extend(words);
            words = merged;
        }
    }
    let exts: Vec<String> = text(body, "exts")
        .map(|list| {
            list.split(',')
                .map(|ext| ext.trim().trim_start_matches('.').to_string())
                .filter(|ext| !ext.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let words = webpath::adapt_words_to_base(&words, &target.base_path);
    let words = webpath::expand_suffixes(&words, &exts);
    if words.is_empty() {
        return Err((400, t!("cmd.scan.waep_empty_wordlist", target.base_url())));
    }
    let capped = words.len() > MAX_WORDS;
    let words: Vec<String> = words.into_iter().take(MAX_WORDS).collect();

    let accept: Vec<u16> = match text(body, "status") {
        Some(list) => {
            let parsed: Vec<u16> = list
                .split(',')
                .filter_map(|code| code.trim().parse::<u16>().ok())
                .collect();
            if parsed.is_empty() {
                return Err((400, t!("cmd.scan.waep_bad_status", list)));
            }
            parsed
        }
        None => webpath::DEFAULT_STATUS.to_vec(),
    };
    let show_all = flag(body, "all");
    let accept_fn = move |status: u16| show_all || accept.contains(&status);

    let depth = if flag(body, "recursive") {
        number(body, "depth")
            .unwrap_or(2)
            .clamp(1, MAX_DEPTH as u64) as usize
    } else {
        1
    };

    let started = std::time::Instant::now();
    let mut probed = 0usize;
    let mut errors = 0usize;
    let mut hits: Vec<Value> = Vec::new();
    let mut seen_urls: HashSet<String> = HashSet::new();
    let mut frontier: Vec<Target> = vec![target.clone()];
    let mut seen_bases: HashSet<String> = HashSet::new();
    seen_bases.insert(target.base_path.clone());

    for level in 1..=depth {
        let mut next: Vec<Target> = Vec::new();
        for base in &frontier {
            let sub_words = webpath::adapt_words_to_base(&words, &base.base_path);
            // Base-relative paths of this level's hits, in probe order: only
            // these can become the next level's folders.
            let mut found: Vec<String> = Vec::new();
            let summary = webpath::enumerate(base, &sub_words, &opts, &accept_fn, &mut |hit| {
                if !seen_urls.insert(hit.url.clone()) {
                    return;
                }
                found.push(hit.path.clone());
                if hits.len() >= MAX_HITS {
                    return;
                }
                hits.push(json!({
                    "path": webpath::join_path(&base.base_path, &hit.path),
                    "url": hit.url,
                    "status": hit.probe.status,
                    "ms": hit.probe.ms,
                    "content_type": hit.probe.content_type.split(';').next().unwrap_or("").trim(),
                    "location": hit.probe.location,
                }));
            });
            probed += summary.probed;
            errors += summary.errors;
            if level >= depth {
                continue;
            }
            // Only directory-looking hits can have children, and only a few of
            // them, so a recursive run stays bounded.
            for path in found.iter().take(LEVEL_FANOUT) {
                let trimmed = path.trim_end_matches('/');
                let last = trimmed.rsplit('/').next().unwrap_or("");
                if last.is_empty() || last.contains('.') {
                    continue;
                }
                let mut deeper = base.clone();
                deeper.base_path = webpath::join_path(&base.base_path, path);
                if deeper.base_path.len() > 200 || !seen_bases.insert(deeper.base_path.clone()) {
                    continue;
                }
                next.push(deeper);
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }

    let elapsed = started.elapsed().as_millis() as u64;
    Ok(json!({
        "ok": true,
        "target": target.base_url(),
        "method": opts.method,
        "words": words.len(),
        "probed": probed,
        "errors": errors,
        "elapsed_ms": elapsed,
        "hits": hits,
        "truncated": capped || hits.len() >= MAX_HITS,
        "reachable": errors < probed.max(1),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_required_and_parsed() {
        assert!(run(&json!({})).is_err());
        // One word against a closed port: the run finishes, reports the
        // failure and never claims the site is empty.
        let value = run(&json!({
            "target": "http://127.0.0.1:1/api",
            "words": "admin",
            "timeout_ms": 200,
        }))
        .expect("run");
        assert_eq!(value["target"], json!("http://127.0.0.1:1/api"));
        assert_eq!(value["reachable"], json!(false));
        assert_eq!(value["hits"], json!([]));
    }

    #[test]
    fn bad_filters_are_rejected_before_probing() {
        assert!(run(&json!({"target": "example.com", "method": "POST"})).is_err());
        assert!(run(&json!({"target": "example.com", "status": "nope"})).is_err());
        assert!(run(
            &json!({"target": "example.com", "headers": [{"name": "x", "value": "a\nb"}]})
        )
        .is_err());
    }
}
