//! Workspace confinement, file tree, file I/O, search/find and workspace
//! navigation for the web editor.
//!
//! Every path from the browser is resolved against the current workspace
//! root and canonicalized before use; symlinks that escape the root are
//! rejected. Writes are atomic (temp file + rename) and optional `base_hash`
//! checks detect external edits.

use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use encoding_rs::Encoding;
use serde_json::{json, Value};
use sha1::{Digest, Sha1};

use super::api::HttpRequest;
use super::state::{ApiError, ApiResult, EditorServer};
use crate::config::Config;
use crate::utils::{fuzzy, git, search};

pub const MAX_EDIT_FILE: u64 = 4 * 1024 * 1024;

fn outside_error() -> ApiError {
    ApiError::forbidden(crate::t!("cmd.serve.editor_path_outside"))
}

fn sha1_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn mtime_secs(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn is_abs_input(rel: &str) -> bool {
    let bytes = rel.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return true;
    }
    Path::new(rel).is_absolute()
}

fn strip_leading_sep(rel: &str) -> &str {
    rel.trim_start_matches(|c| c == '/' || c == '\\')
}

fn workspace_root(server: &EditorServer) -> PathBuf {
    let root = server.root();
    fs::canonicalize(&root).unwrap_or_else(|_| normalize_lexical(&root))
}

fn candidate_path(root: &Path, rel: &str) -> PathBuf {
    let raw = if is_abs_input(rel) {
        PathBuf::from(rel)
    } else {
        root.join(strip_leading_sep(rel))
    };
    normalize_lexical(&raw)
}

/// Path relative to the workspace root, always with `/` separators so the
/// browser sees one format on every OS.
pub fn rel_string(root: &Path, full: &Path) -> String {
    let rel = full.strip_prefix(root).unwrap_or(full);
    rel.components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Resolve a path that must already exist and stay inside the workspace.
pub fn resolve_existing(server: &EditorServer, rel: &str) -> Result<PathBuf, ApiError> {
    let root = workspace_root(server);
    let candidate = candidate_path(&root, rel);
    if !candidate.starts_with(&root) {
        return Err(outside_error());
    }
    let canon = fs::canonicalize(&candidate)
        .map_err(|e| ApiError::not_found(format!("{}: {}", rel, e)))?;
    if !canon.starts_with(&root) {
        return Err(outside_error());
    }
    Ok(canon)
}

/// Resolve a path that may not exist yet (create/save/rename target). The
/// parent must exist and stay inside the workspace.
pub fn resolve_new(server: &EditorServer, rel: &str) -> Result<PathBuf, ApiError> {
    let root = workspace_root(server);
    let candidate = candidate_path(&root, rel);
    if !candidate.starts_with(&root) || candidate == root {
        return Err(outside_error());
    }
    if candidate.exists() {
        let canon = fs::canonicalize(&candidate)
            .map_err(|e| ApiError::bad_request(format!("{}: {}", rel, e)))?;
        if !canon.starts_with(&root) {
            return Err(outside_error());
        }
        return Ok(canon);
    }
    let Some(name) = candidate.file_name() else {
        return Err(outside_error());
    };
    let parent = candidate.parent().ok_or_else(outside_error)?;
    let parent_canon = fs::canonicalize(parent)
        .map_err(|_| ApiError::not_found("parent directory not found"))?;
    if !parent_canon.starts_with(&root) {
        return Err(outside_error());
    }
    Ok(parent_canon.join(name))
}

fn parse_body(body: &[u8]) -> Result<Value, ApiError> {
    serde_json::from_slice(body).map_err(|_| ApiError::bad_request("invalid json"))
}

fn body_str<'a>(v: &'a Value, key: &str) -> Result<&'a str, ApiError> {
    v.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| ApiError::bad_request(format!("missing {}", key)))
}

fn encoding_of(label: &str) -> &'static Encoding {
    Encoding::for_label(label.trim().as_bytes()).unwrap_or(encoding_rs::UTF_8)
}

// ── Info ───────────────────────────────────────────────────────────────

pub fn info(server: &EditorServer) -> ApiResult {
    let root = server.root();
    let theme = super::theme_api::theme_payload();
    Ok(json!({
        "root": root.to_string_lossy(),
        "platform": std::env::consts::OS,
        "version": env!("CARGO_PKG_VERSION"),
        "local_only": server.local_only,
        "auth_required": server.auth.is_some(),
        "theme": theme["theme"],
        "theme_name": theme["name"],
        "themes": theme["themes"],
        "nfe": {
            "show_hidden": Config::global_get_nfe_show_hidden(),
            "sort": Config::global_get_nfe_sort(),
            "density": Config::global_get_nfe_density(),
        },
        "editor": {
            "max_tabs": 32,
            "max_file_bytes": MAX_EDIT_FILE,
        },
    }))
}

// ── Tree ───────────────────────────────────────────────────────────────

pub fn tree(server: &EditorServer, rel: &str) -> ApiResult {
    let root = workspace_root(server);
    let dir = if rel.trim().is_empty() || rel.trim() == "." {
        root.clone()
    } else {
        resolve_existing(server, rel)?
    };
    if !dir.is_dir() {
        return Err(ApiError::bad_request("not a directory"));
    }
    let git_map = git::status_map(&root);
    let ignored = git::ignored_paths(&root);
    let mut entries: Vec<Value> = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            let is_symlink = meta.file_type().is_symlink();
            let is_dir = if is_symlink {
                fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false)
            } else {
                meta.is_dir()
            };
            let size = if is_dir { 0 } else { meta.len() };
            let mtime = mtime_secs(&meta);
            let hidden = name.starts_with('.');
            let canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            let git_char = git_map
                .get(&path)
                .or_else(|| git_map.get(&canon))
                .map(|c| c.to_string());
            let ignored_flag = ignored.contains(&path) || ignored.contains(&canon);
            entries.push(json!({
                "name": name,
                "path": rel_string(&root, &path),
                "is_dir": is_dir,
                "is_symlink": is_symlink,
                "size": size,
                "mtime": mtime,
                "hidden": hidden,
                "ignored": ignored_flag,
                "git": git_char,
            }));
        }
    }
    entries.sort_by(|a, b| {
        let ad = a["is_dir"].as_bool().unwrap_or(false);
        let bd = b["is_dir"].as_bool().unwrap_or(false);
        bd.cmp(&ad).then_with(|| {
            a["name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .cmp(&b["name"].as_str().unwrap_or("").to_lowercase())
        })
    });
    let rel_dir = rel_string(&root, &dir);
    Ok(json!({ "path": rel_dir, "entries": entries }))
}

// ── Read / write ───────────────────────────────────────────────────────

pub fn read_file(server: &EditorServer, req: &HttpRequest) -> ApiResult {
    let path_q = req
        .query("path")
        .ok_or_else(|| ApiError::bad_request("missing path"))?;
    let full = resolve_existing(server, path_q)?;
    let meta = fs::metadata(&full)
        .map_err(|e| ApiError::not_found(format!("{}: {}", path_q, e)))?;
    if meta.is_dir() {
        return Err(ApiError::bad_request("path is a directory"));
    }
    if meta.len() > MAX_EDIT_FILE {
        return Err(ApiError::new(413, crate::t!("cmd.serve.editor_too_large")));
    }
    let bytes = fs::read(&full)
        .map_err(|e| ApiError::internal(format!("read failed: {}", e)))?;
    let hash = sha1_hex(&bytes);
    let binary = bytes.iter().take(8192).any(|b| *b == 0);
    let requested = req.query("encoding").unwrap_or("utf-8");
    let encoding = encoding_of(requested);
    let content = if binary {
        String::new()
    } else {
        let (cow, _, _) = encoding.decode(&bytes);
        cow.into_owned()
    };
    let eol = if content.contains("\r\n") { "crlf" } else { "lf" };
    let root = workspace_root(server);
    Ok(json!({
        "path": rel_string(&root, &full),
        "content": content,
        "encoding": encoding.name().to_lowercase(),
        "size": meta.len(),
        "mtime": mtime_secs(&meta),
        "hash": hash,
        "binary": binary,
        "eol": eol,
    }))
}

pub fn write_file(server: &EditorServer, body: &[u8]) -> ApiResult {
    let value = parse_body(body)?;
    let path = body_str(&value, "path")?;
    let content = value.get("content").and_then(Value::as_str).unwrap_or("");
    let base_hash = value.get("base_hash").and_then(Value::as_str);
    let encoding_label = value
        .get("encoding")
        .and_then(Value::as_str)
        .unwrap_or("utf-8");
    let full = resolve_new(server, path)?;
    if full.exists() {
        let meta = fs::metadata(&full).map_err(|e| ApiError::internal(format!("stat: {}", e)))?;
        if meta.is_dir() {
            return Err(ApiError::bad_request("path is a directory"));
        }
        if let Some(base) = base_hash {
            if !base.is_empty() {
                let current = fs::read(&full).map_err(|e| ApiError::internal(format!("read: {}", e)))?;
                if sha1_hex(&current) != base {
                    return Err(ApiError::conflict(
                        "File changed on disk since it was opened (reload with :e!)",
                    ));
                }
            }
        }
    }
    let bytes: Vec<u8> = if encoding_label.eq_ignore_ascii_case("utf-8")
        || encoding_label.eq_ignore_ascii_case("utf8")
    {
        content.as_bytes().to_vec()
    } else {
        let enc = encoding_of(encoding_label);
        let (cow, _, had_errors) = enc.encode(content);
        if had_errors {
            return Err(ApiError::bad_request(format!(
                "content cannot be encoded as {}",
                encoding_label
            )));
        }
        cow.into_owned()
    };
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| ApiError::internal(format!("mkdir: {}", e)))?;
    }
    let file_name = full
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let tmp = full.with_file_name(format!(".{}.ntc-tmp-{}", file_name, std::process::id()));
    {
        let mut f = fs::File::create(&tmp)
            .map_err(|e| ApiError::internal(format!("write temp: {}", e)))?;
        f.write_all(&bytes)
            .map_err(|e| ApiError::internal(format!("write temp: {}", e)))?;
        f.flush().ok();
    }
    if fs::rename(&tmp, &full).is_err() {
        fs::write(&full, &bytes)
            .map_err(|e| ApiError::new(500, crate::t!("cmd.serve.editor_write_failed", e)))?;
        let _ = fs::remove_file(&tmp);
    }
    git::invalidate();
    let meta = fs::metadata(&full).map_err(|e| ApiError::internal(format!("stat: {}", e)))?;
    let root = workspace_root(server);
    Ok(json!({
        "path": rel_string(&root, &full),
        "hash": sha1_hex(&bytes),
        "mtime": mtime_secs(&meta),
        "size": meta.len(),
        "encoding": encoding_label,
        "eol": if content.contains("\r\n") { "crlf" } else { "lf" },
    }))
}

// ── Create / rename / delete / copy ───────────────────────────────────

pub fn create(server: &EditorServer, body: &[u8]) -> ApiResult {
    let value = parse_body(body)?;
    let path = body_str(&value, "path")?;
    let kind = value.get("kind").and_then(Value::as_str).unwrap_or("file");
    let full = resolve_new(server, path)?;
    if full.exists() {
        return Err(ApiError::conflict(format!("{} already exists", path)));
    }
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| ApiError::internal(format!("mkdir: {}", e)))?;
    }
    match kind {
        "dir" => {
            fs::create_dir(&full).map_err(|e| ApiError::internal(format!("mkdir: {}", e)))?;
        }
        "template_simple" | "template_super" => {
            let res = if kind == "template_simple" {
                crate::shell::commands::builtin::ne::editor::init_file(&full)
            } else {
                crate::shell::commands::builtin::ne::editor::init_super_file(&full)
            };
            res.map_err(|e| ApiError::internal(format!("template: {}", e)))?;
        }
        _ => {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&full)
                .map_err(|e| ApiError::internal(format!("create: {}", e)))?;
        }
    }
    git::invalidate();
    let root = workspace_root(server);
    Ok(json!({ "path": rel_string(&root, &full) }))
}

pub fn rename(server: &EditorServer, body: &[u8]) -> ApiResult {
    let value = parse_body(body)?;
    let from = body_str(&value, "from")?;
    let to = body_str(&value, "to")?;
    let root = workspace_root(server);
    let src = resolve_existing(server, from)?;
    if src == root {
        return Err(ApiError::forbidden("cannot rename the workspace root"));
    }
    let dst = resolve_new(server, to)?;
    if dst.exists() {
        return Err(ApiError::conflict(format!("{} already exists", to)));
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| ApiError::internal(format!("mkdir: {}", e)))?;
    }
    fs::rename(&src, &dst).map_err(|e| ApiError::internal(format!("rename: {}", e)))?;
    git::invalidate();
    Ok(json!({ "path": rel_string(&root, &dst) }))
}

pub fn delete(server: &EditorServer, body: &[u8]) -> ApiResult {
    let value = parse_body(body)?;
    let path = body_str(&value, "path")?;
    let root = workspace_root(server);
    let full = resolve_existing(server, path)?;
    if full == root {
        return Err(ApiError::forbidden("cannot delete the workspace root"));
    }
    if full.is_dir() {
        fs::remove_dir_all(&full)
            .map_err(|e| ApiError::internal(format!("delete: {}", e)))?;
    } else {
        fs::remove_file(&full).map_err(|e| ApiError::internal(format!("delete: {}", e)))?;
    }
    git::invalidate();
    Ok(json!({ "ok": true }))
}

fn copy_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            copy_recursive(&entry.path(), &dst.join(entry.file_name()))?;
        }
    } else {
        fs::copy(src, dst)?;
    }
    Ok(())
}

pub fn copy(server: &EditorServer, body: &[u8]) -> ApiResult {
    let value = parse_body(body)?;
    let from = body_str(&value, "from")?;
    let to = body_str(&value, "to")?;
    let root = workspace_root(server);
    let src = resolve_existing(server, from)?;
    if src == root {
        return Err(ApiError::forbidden("cannot copy the workspace root"));
    }
    let dst = resolve_new(server, to)?;
    if dst.exists() {
        return Err(ApiError::conflict(format!("{} already exists", to)));
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| ApiError::internal(format!("mkdir: {}", e)))?;
    }
    copy_recursive(&src, &dst).map_err(|e| ApiError::internal(format!("copy: {}", e)))?;
    git::invalidate();
    Ok(json!({ "path": rel_string(&root, &dst) }))
}

// ── Find / search / stat ───────────────────────────────────────────────

fn collect_files(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > 12 || out.len() >= 8000 {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                if matches!(
                    name_str.as_ref(),
                    ".git" | "node_modules" | "target" | "dist" | ".svn" | ".hg"
                ) {
                    continue;
                }
                stack.push((path, depth + 1));
            } else if meta.is_file() {
                out.push(rel_string(root, &path));
                if out.len() >= 8000 {
                    return out;
                }
            }
        }
    }
    out
}

pub fn find(server: &EditorServer, q: &str) -> ApiResult {
    let root = workspace_root(server);
    let files = collect_files(&root);
    let query = q.trim().to_lowercase();
    let mut scored: Vec<(String, String, f64)> = Vec::new();
    if query.is_empty() {
        for f in files.into_iter().take(60) {
            let name = f.rsplit('/').next().unwrap_or(&f).to_string();
            scored.push((f, name, 0.0));
        }
    } else {
        for f in files {
            let name = f.rsplit('/').next().unwrap_or(&f).to_string();
            let name_score = fuzzy::jaro_winkler(&name.to_lowercase(), &query);
            let path_score = fuzzy::jaro_winkler(&f.to_lowercase(), &query);
            let score = name_score.max(path_score);
            let contains = name.to_lowercase().contains(&query) || f.to_lowercase().contains(&query);
            if contains || score >= 0.72 {
                scored.push((f, name, score));
            }
        }
        scored.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
        scored.truncate(60);
    }
    let results: Vec<Value> = scored
        .into_iter()
        .map(|(path, name, score)| json!({ "path": path, "name": name, "score": score }))
        .collect();
    Ok(json!({ "results": results }))
}

pub fn search_files(server: &EditorServer, q: &str, dir: &str) -> ApiResult {
    let root = workspace_root(server);
    let base = if dir.trim().is_empty() || dir.trim() == "." {
        root.clone()
    } else {
        let p = resolve_existing(server, dir)?;
        if !p.is_dir() {
            return Err(ApiError::bad_request("search root is not a directory"));
        }
        p
    };
    let matches = search::search_content(&base, q, 24);
    let results: Vec<Value> = matches
        .into_iter()
        .take(600)
        .map(|m| {
            let file = if m.file_path.is_absolute() {
                rel_string(&root, &m.file_path)
            } else {
                m.file_path.to_string_lossy().replace('\\', "/")
            };
            json!({ "file": file, "line": m.line_number, "text": m.line })
        })
        .collect();
    Ok(json!({ "results": results }))
}

pub fn stat(server: &EditorServer, req: &HttpRequest) -> ApiResult {
    let path_q = req
        .query("path")
        .ok_or_else(|| ApiError::bad_request("missing path"))?;
    let root = workspace_root(server);
    let full = resolve_new(server, path_q)?;
    if !full.exists() {
        return Ok(json!({
            "path": rel_string(&root, &full),
            "exists": false,
            "mtime": 0,
            "size": 0,
            "hash": "",
            "is_dir": false,
        }));
    }
    let meta = fs::metadata(&full)
        .map_err(|e| ApiError::internal(format!("stat: {}", e)))?;
    let hash = if meta.is_file() && meta.len() <= MAX_EDIT_FILE {
        fs::read(&full).map(|b| sha1_hex(&b)).unwrap_or_default()
    } else {
        String::new()
    };
    Ok(json!({
        "path": rel_string(&root, &full),
        "exists": true,
        "mtime": mtime_secs(&meta),
        "size": meta.len(),
        "hash": hash,
        "is_dir": meta.is_dir(),
    }))
}

// ── Workspace navigation ───────────────────────────────────────────────

pub fn workspace_cd(server: &EditorServer, body: &[u8]) -> ApiResult {
    let value = parse_body(body)?;
    let path = body_str(&value, "path")?;
    let current = workspace_root(server);
    let raw = if is_abs_input(path) {
        PathBuf::from(path)
    } else {
        current.join(strip_leading_sep(path))
    };
    let canon = fs::canonicalize(&raw)
        .map_err(|e| ApiError::not_found(format!("{}: {}", path, e)))?;
    if !canon.is_dir() {
        return Err(ApiError::bad_request("not a directory"));
    }
    server.set_root(canon.clone());
    git::invalidate();
    Ok(json!({ "root": canon.to_string_lossy() }))
}

pub fn gosc(server: &EditorServer, q: &str) -> ApiResult {
    let root = workspace_root(server);
    let mut dirs: Vec<String> = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.clone(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        if depth >= 4 || dirs.len() >= 2000 {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if !meta.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if matches!(
                name.as_str(),
                ".git" | "node_modules" | "target" | "dist"
            ) {
                continue;
            }
            dirs.push(rel_string(&root, &path));
            stack.push((path, depth + 1));
        }
    }
    let query = q.trim().to_lowercase();
    let mut matches: Vec<String> = if query.is_empty() {
        dirs
    } else {
        let mut scored: Vec<(String, f64)> = dirs
            .into_iter()
            .filter_map(|d| {
                let name = d.rsplit('/').next().unwrap_or(&d).to_lowercase();
                let score = fuzzy::jaro_winkler(&name, &query).max(fuzzy::jaro_winkler(
                    &d.to_lowercase(),
                    &query,
                ));
                let contains = name.contains(&query) || d.to_lowercase().contains(&query);
                if contains || score >= 0.6 {
                    Some((d, score))
                } else {
                    None
                }
            })
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        scored.into_iter().map(|(d, _)| d).collect()
    };
    matches.truncate(60);
    Ok(json!({ "root": root.to_string_lossy(), "matches": matches }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_paths_use_forward_slashes() {
        let root = Path::new("/tmp/work");
        let full = Path::new("/tmp/work/a/b.txt");
        assert_eq!(rel_string(root, full), "a/b.txt");
    }

    #[test]
    fn lexical_normalization_removes_dotdot() {
        let p = normalize_lexical(Path::new("/a/b/../c/./d"));
        assert_eq!(p, PathBuf::from("/a/c/d"));
    }

    #[test]
    fn sha1_hash_matches_known_value() {
        assert_eq!(
            sha1_hex(b"abc"),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
    }
}
