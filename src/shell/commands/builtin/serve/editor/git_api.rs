//! Git status, diff and blame endpoints for the web editor.
//!
//! All access goes through `utils::git` (the same git helpers the TUI uses)
//! so cached status and ignore rules stay consistent between interfaces.

use std::collections::HashMap;

use serde_json::{json, Value};

use super::fs_api;
use super::state::{ApiResult, EditorServer};
use crate::utils::git;

pub fn status(server: &EditorServer) -> ApiResult {
    let root = server.root();
    let Some(st) = git::status(&root) else {
        return Ok(json!({
            "is_repo": false,
            "branch": "",
            "ahead": 0,
            "behind": 0,
            "files": [],
        }));
    };
    let mut seen: HashMap<String, String> = HashMap::new();
    // conflicts win over everything, then unstaged, then staged, then untracked.
    for p in &st.untracked {
        seen.insert(p.clone(), "?".to_string());
    }
    for (c, p) in &st.staged {
        seen.insert(p.clone(), c.to_string());
    }
    for (c, p) in &st.unstaged {
        seen.insert(p.clone(), c.to_string());
    }
    for p in &st.conflicts {
        seen.insert(p.clone(), "U".to_string());
    }
    let mut files: Vec<Value> = seen
        .into_iter()
        .map(|(path, st)| json!({ "path": path, "status": st }))
        .collect();
    files.sort_by(|a, b| {
        a["path"]
            .as_str()
            .unwrap_or("")
            .cmp(b["path"].as_str().unwrap_or(""))
    });
    Ok(json!({
        "is_repo": true,
        "branch": st.branch.unwrap_or_default(),
        "ahead": st.ahead,
        "behind": st.behind,
        "files": files,
    }))
}

pub fn diff(server: &EditorServer, path: &str) -> ApiResult {
    let root = server.root();
    let full = fs_api::resolve_existing(server, path)?;
    let rel = fs_api::rel_string(&root, &full);
    let out = git::run_git(&root, &["diff", "--", &rel]).unwrap_or_default();
    Ok(json!({ "path": rel, "diff": out }))
}

/// Parse `git blame --line-porcelain` into one entry per final line.
fn parse_blame(out: &str) -> Vec<Value> {
    let mut lines: Vec<Value> = Vec::new();
    let mut commit = String::new();
    let mut author = String::new();
    let mut time = String::new();
    let mut summary = String::new();
    let mut final_line: usize = 0;
    for raw in out.lines() {
        if let Some(content) = raw.strip_prefix('\t') {
            let _ = content;
            if final_line > 0 {
                let short: String = commit.chars().take(7).collect();
                lines.push(json!({
                    "line": final_line,
                    "commit": short,
                    "author": author,
                    "time": time,
                    "summary": summary,
                }));
            }
            commit.clear();
            author.clear();
            time.clear();
            summary.clear();
            final_line = 0;
            continue;
        }
        if raw.starts_with("author ") {
            author = raw.trim_start_matches("author ").to_string();
        } else if raw.starts_with("author-time ") {
            if let Ok(secs) = raw.trim_start_matches("author-time ").trim().parse::<i64>() {
                use chrono::DateTime;
                if let Some(dt) = DateTime::from_timestamp(secs, 0) {
                    time = dt.format("%Y-%m-%d %H:%M").to_string();
                }
            }
        } else if raw.starts_with("summary ") {
            summary = raw.trim_start_matches("summary ").to_string();
        } else if !raw.starts_with(char::is_whitespace) {
            let mut parts = raw.split_whitespace();
            if let (Some(sha), Some(_orig), Some(fin)) =
                (parts.next(), parts.next(), parts.next())
            {
                if sha.len() >= 40 && sha.chars().all(|c| c.is_ascii_hexdigit()) {
                    if let Ok(n) = fin.parse::<usize>() {
                        commit = sha.to_string();
                        final_line = n;
                    }
                }
            }
        }
    }
    lines.sort_by_key(|v| v["line"].as_u64().unwrap_or(0));
    lines
}

pub fn blame(server: &EditorServer, path: &str) -> ApiResult {
    let root = server.root();
    let full = fs_api::resolve_existing(server, path)?;
    let rel = fs_api::rel_string(&root, &full);
    let out = git::git_output(&root, &["blame", "--line-porcelain", "--", &rel])
        .unwrap_or_default();
    let lines = parse_blame(&out);
    Ok(json!({ "lines": lines, "raw": out }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_blame_porcelain() {
        let out = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 1 1 1\n\
author Alice\nauthor-time 0\nsummary first\n\tone\n\
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb 2 2 1\n\
author Bob\nauthor-time 0\nsummary second\n\ttwo\n";
        let parsed = parse_blame(out);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0]["line"], 1);
        assert_eq!(parsed[0]["author"], "Alice");
        assert_eq!(parsed[0]["commit"], "aaaaaaa");
        assert_eq!(parsed[1]["line"], 2);
    }
}
