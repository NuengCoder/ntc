//! Shared helpers for file-operation commands.

use crate::navigator::Navigator;
use crate::shell::helpers::resolve_file_operand;
use crate::t;
use std::path::{Path, PathBuf};

/// Split a comma-separated operand list, trimming empty entries.
pub(crate) fn split_args(args: &str) -> Vec<String> {
    args.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Split the operand list of a file command (`mkf`, `mkd`, `rmf`, `rmd`)
/// into individual operands.
///
/// Separators are commas *and* whitespace. Commas are ntc's own convention
/// (`mkf a,b,c`, which brace expansion also produces), while whitespace
/// keeps a shell-shaped argument list working: `ntc mkf a b c` arrives with
/// the words already split by the OS, and `ntc rmf *.*` arrives as one
/// argument per matched file. Without whitespace splitting both collapse
/// into a single operand holding spaces and nothing is found.
///
/// Single and double quotes group a name that contains spaces
/// (`mkf "my file.txt"`) and are removed from the result. Backslashes are
/// kept as-is so Windows paths survive.
pub(crate) fn split_operands(args: &str) -> Vec<String> {
    let mut items: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for ch in args.chars() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else {
                current.push(ch);
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            ',' => {
                if !current.is_empty() {
                    items.push(std::mem::take(&mut current));
                }
            }
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    items.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        items.push(current);
    }
    items
}

/// True when running as root (Unix) or Administrator (Windows).
pub(crate) fn is_root_or_admin() -> bool {
    #[cfg(unix)]
    {
        // SAFETY: `geteuid` takes no arguments, cannot fail and has no
        // preconditions, so calling it is always sound.
        return unsafe { libc::geteuid() } == 0;
    }
    #[cfg(windows)]
    {
        // `net session` succeeds only when elevated.
        return std::process::Command::new("net")
            .args(["session"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    }
    #[cfg(not(any(unix, windows)))]
    {
        false
    }
}

/// `deadlock.vault` removal is restricted to root/administrator.
pub(crate) fn is_deadlock_vault(path: &Path) -> bool {
    let candidates = [
        crate::shell::commands::builtin::deadlock::deadlock::vault::vault_path(),
        crate::shell::commands::builtin::deadlock::deadlock::vault::legacy_vault_path(),
    ];
    // Direct match (same type / path).
    if candidates.iter().any(|vault| path == vault) {
        return true;
    }
    // Canonicalize both sides so different CWDs, relative paths and symlinks
    // all resolve to the real file location.
    let canon = match path.canonicalize() {
        Ok(c) => c,
        Err(_) => return false,
    };
    candidates
        .iter()
        .filter_map(|vault| vault.canonicalize().ok())
        .any(|vault| canon == vault)
}

/// True when `path` is the dedicated directory that holds the deadlock vault.
pub(crate) fn is_deadlock_vault_dir(path: &Path) -> bool {
    let vault = crate::shell::commands::builtin::deadlock::deadlock::vault::vault_path();
    let Some(vault_dir) = vault.parent() else {
        return false;
    };
    match (path.canonicalize(), vault_dir.canonicalize()) {
        (Ok(dir), Ok(vault_dir)) => dir == vault_dir,
        _ => false,
    }
}

/// Match the `*`-wildcard name pattern `pat` against the entries directly
/// inside `base`, keeping files (`want_dirs == false`) or directories.
/// The pattern is end-anchored so `*.log` means "ends with .log", not
/// "contains". Sorted. Pure for testability.
pub(crate) fn expand_glob_in_dir_filtered(base: &Path, pat: &str, want_dirs: bool) -> Vec<PathBuf> {
    let anchored = format!("{}$", pat);
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(base) {
        for entry in entries.flatten() {
            let keep = match entry.file_type() {
                Ok(t) if want_dirs => t.is_dir(),
                Ok(t) => t.is_file(),
                Err(_) => false,
            };
            if !keep {
                continue;
            }
            let name = match entry.file_name().into_string() {
                Ok(n) => n,
                Err(_) => continue,
            };
            if crate::search::matches_wildcard(&anchored, &name) {
                out.push(base.join(name));
            }
        }
    }
    out.sort();
    out
}

/// Match the `*`-wildcard file-name pattern `pat` against the files
/// directly inside `base`. Directories never match — patterns only ever
/// target files. Sorted. Pure for testability.
pub(crate) fn expand_glob_in_dir(base: &Path, pat: &str) -> Vec<PathBuf> {
    expand_glob_in_dir_filtered(base, pat, false)
}

/// Expand a `cp`/`mv` src operand containing a `*` wildcard. The parent
/// directory is resolved through `resolve_file_operand` so plain paths
/// (`dir/*.py`), CWD-relative patterns (`*.py`) and teleport subpaths
/// (`@tp/*.py`) all expand from the right base.
pub(crate) fn expand_operand_pattern(spec: &str, nav: &Navigator) -> Vec<PathBuf> {
    let raw = Path::new(spec);
    match raw.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(dir) => {
            let base = match resolve_file_operand(&dir.to_string_lossy(), nav) {
                Ok(p) => p,
                Err(_) => return Vec::new(),
            };
            let pat = raw.file_name().and_then(|n| n.to_str()).unwrap_or(spec);
            expand_glob_in_dir(&base, pat)
        }
        None => expand_glob_in_dir(nav.current_path(), spec),
    }
}

/// Why a rename-pattern expansion produced no usable batch.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RenamePatternError {
    /// `<old>` or `<new>` does not hold exactly one `*` in its file name.
    BadPattern,
    /// The `<old>` pattern matched no entry.
    NoMatch,
}

/// Split a `*` pattern into its literal segments: `a_*.txt` →
/// `["a_", ".txt"]`. Each `*` consumes the text before the next literal, so
/// `* *.{mp3,mp4}` can match names with spaces. `None` when there is no `*`.
fn split_stars(pat: &str) -> Option<Vec<String>> {
    if !pat.contains('*') {
        return None;
    }
    Some(pat.split('*').map(str::to_string).collect())
}

/// Expand `{a,b,c}` alternatives into one pattern per alternative:
/// `* *.{mp3,mp4}` → `["* *.mp3", "* *.mp4"]`. A pattern without braces is
/// returned unchanged; an unbalanced brace is `None`.
fn expand_braces(pat: &str) -> Option<Vec<String>> {
    let Some(open) = pat.find('{') else {
        return Some(vec![pat.to_string()]);
    };
    let close = open + pat[open..].find('}')?;
    let (prefix, body) = (&pat[..open], &pat[open + 1..close]);
    let suffix = &pat[close + 1..];
    let mut out = Vec::new();
    for alt in body.split(',') {
        for tail in expand_braces(suffix)? {
            out.push(format!("{prefix}{alt}{tail}"));
        }
    }
    Some(out)
}

/// The text each `*` captured when `name` matches `segments`, in order.
fn match_star_segments<'a>(name: &'a str, segments: &[String]) -> Option<Vec<&'a str>> {
    let prefix = segments.first()?;
    let suffix = segments.last()?;
    if !name.starts_with(prefix)
        || !name.ends_with(suffix)
        || prefix.len() + suffix.len() > name.len()
    {
        return None;
    }
    let mut rest = &name[prefix.len()..name.len() - suffix.len()];
    let mut captures = Vec::with_capacity(segments.len() - 1);
    for literal in &segments[1..segments.len() - 1] {
        let at = rest.find(literal.as_str())?;
        captures.push(&rest[..at]);
        rest = &rest[at + literal.len()..];
    }
    captures.push(rest);
    Some(captures)
}

/// Put the captures back where the `*` sit in `segments`.
fn apply_star_segments(segments: &[String], captures: &[&str]) -> String {
    let mut out = String::from(segments[0].as_str());
    for (index, literal) in segments[1..].iter().enumerate() {
        out.push_str(captures.get(index).copied().unwrap_or(""));
        out.push_str(literal);
    }
    out
}

/// Resolve a pattern operand into its base directory and file-name pattern.
/// The parent goes through `resolve_file_operand`, so plain paths
/// (`dir/*.ral`), CWD-relative patterns (`*.ral`) and teleport subpaths
/// (`@tp/*.ral`) all expand from the right base.
fn split_pattern_operand(spec: &str, nav: &Navigator) -> Option<(PathBuf, String)> {
    let raw = Path::new(spec);
    match raw.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(dir) => {
            let base = resolve_file_operand(&dir.to_string_lossy(), nav).ok()?;
            let pat = raw.file_name()?.to_str()?.to_string();
            Some((base, pat))
        }
        None => Some((nav.current_path().to_path_buf(), spec.to_string())),
    }
}

/// Expand `<old>` (`*` pattern) into `(source, target)` pairs, keeping the
/// text the `*` captured and putting it where `<new>`'s `*` sits:
/// `*.ntc.ral` + `*.ntc_ral` turns `a.ntc.ral` into `a.ntc_ral`.
/// `want_dirs` selects directories (`rnmd`) instead of files (`rnmf`).
/// `Ok(vec![])` is never returned: an empty expansion is `NoMatch`.
pub(crate) fn expand_rename_pairs(
    old_spec: &str,
    new_pat: &str,
    want_dirs: bool,
    nav: &Navigator,
) -> Result<Vec<(PathBuf, PathBuf)>, RenamePatternError> {
    let (old_dir, old_name_pat) =
        split_pattern_operand(old_spec, nav).ok_or(RenamePatternError::BadPattern)?;
    let new_raw = Path::new(new_pat);
    let new_name_pat = new_raw
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(RenamePatternError::BadPattern)?;
    let new_dir = match new_raw.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(dir) => resolve_file_operand(&dir.to_string_lossy(), nav)
            .map_err(|_| RenamePatternError::BadPattern)?,
        None => old_dir.clone(),
    };

    // `{mp3,mp4}` gives one concrete pattern per extension; the new side is
    // paired by position, so each file keeps the extension it matched.
    let old_alts = expand_braces(&old_name_pat).ok_or(RenamePatternError::BadPattern)?;
    let new_alts = expand_braces(new_name_pat).ok_or(RenamePatternError::BadPattern)?;
    if new_alts.len() > 1 && new_alts.len() != old_alts.len() {
        return Err(RenamePatternError::BadPattern);
    }
    let old_patterns: Vec<Vec<String>> = old_alts
        .iter()
        .map(|alt| split_stars(alt).ok_or(RenamePatternError::BadPattern))
        .collect::<Result<_, _>>()?;
    let new_patterns: Vec<Vec<String>> = new_alts
        .iter()
        .map(|alt| split_stars(alt).ok_or(RenamePatternError::BadPattern))
        .collect::<Result<_, _>>()?;
    // Only patterns with the same number of `*` can exchange captures.
    if new_patterns
        .iter()
        .any(|new| old_patterns.iter().any(|old| old.len() != new.len()))
    {
        return Err(RenamePatternError::BadPattern);
    }

    let mut pairs: Vec<(PathBuf, PathBuf)> = Vec::new();
    let Ok(entries) = std::fs::read_dir(&old_dir) else {
        return Err(RenamePatternError::NoMatch);
    };
    for entry in entries.flatten() {
        let keep = match entry.file_type() {
            Ok(t) if want_dirs => t.is_dir(),
            Ok(t) => t.is_file(),
            Err(_) => false,
        };
        if !keep {
            continue;
        }
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        for (index, old_segments) in old_patterns.iter().enumerate() {
            let Some(captures) = match_star_segments(&name, old_segments) else {
                continue;
            };
            let new_segments = if new_patterns.len() == 1 {
                &new_patterns[0]
            } else {
                &new_patterns[index]
            };
            let new_name = apply_star_segments(new_segments, &captures);
            pairs.push((old_dir.join(&name), new_dir.join(new_name)));
            break;
        }
    }
    pairs.sort();
    if pairs.is_empty() {
        return Err(RenamePatternError::NoMatch);
    }
    Ok(pairs)
}

/// Pairs for the flag form of `rnmf`/`rnmd`: every entry of `dir` whose
/// extension is in `exts` (all of them when the list is empty), with every
/// occurrence of `search` in its name replaced by `replace`. The substitution
/// runs on the stem, so `good old day.mp3` becomes `good_old_day.mp3` even
/// with several spaces.
pub(crate) fn rename_substitute_pairs(
    dir: &Path,
    want_dirs: bool,
    search: &str,
    replace: &str,
    exts: &[String],
) -> Result<Vec<(PathBuf, PathBuf)>, RenamePatternError> {
    if search.is_empty() {
        return Err(RenamePatternError::BadPattern);
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Err(RenamePatternError::NoMatch);
    };
    let mut pairs: Vec<(PathBuf, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let keep = match entry.file_type() {
            Ok(t) if want_dirs => t.is_dir(),
            Ok(t) => t.is_file(),
            Err(_) => false,
        };
        if !keep {
            continue;
        }
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let (stem, extension) = split_extension(&name);
        if !exts.is_empty() {
            let ext = extension.trim_start_matches('.').to_ascii_lowercase();
            if !exts.iter().any(|wanted| wanted == &ext) {
                continue;
            }
        }
        let new_stem = stem.replace(search, replace);
        if new_stem == stem {
            continue;
        }
        pairs.push((dir.join(&name), dir.join(format!("{new_stem}{extension}"))));
    }
    pairs.sort();
    if pairs.is_empty() {
        return Err(RenamePatternError::NoMatch);
    }
    Ok(pairs)
}

/// `good old day.mp3` → (`good old day`, `.mp3`); a dotfile or a name without
/// a dot keeps everything in the stem.
fn split_extension(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(at) if at > 0 => (&name[..at], &name[at..]),
        _ => (name, ""),
    }
}

/// True when both paths point at the same file (guards `cp` onto itself).
pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// Copy `src` to `dst` then remove `src` (cross-device `mv` fallback).
pub(crate) fn move_by_copy(src: &Path, dst: &Path) -> std::io::Result<()> {
    copy_path(src, dst)?;
    if src.is_dir() {
        std::fs::remove_dir_all(src)?;
    } else {
        std::fs::remove_file(src)?;
    }
    Ok(())
}

/// Copy a file or directory tree to `dst` (no removal).
pub(crate) fn copy_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    if src.is_dir() {
        copy_dir_all(src, dst)?;
    } else {
        if let Some(parent) = dst.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::copy(src, dst)?;
    }
    Ok(())
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in walkdir::WalkDir::new(src).min_depth(1) {
        let entry =
            entry.map_err(|e| std::io::Error::other(format!("walk {}: {}", src.display(), e)))?;
        let rel = entry
            .path()
            .strip_prefix(src)
            .map_err(std::io::Error::other)?;
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Shared wildcard prelude for `cp`/`mv`: expand `src_pat` into files and
/// require `dst` to be a directory (created when missing). Returns the
/// destination directory and the matched sources, or `None` after printing
/// a localized error (`no_match_key` / `dst_dir_key`).
pub(crate) fn expand_wildcard_src(
    src_pat: &str,
    dst: &Path,
    nav: &Navigator,
    no_match_key: &str,
    dst_dir_key: &str,
) -> Option<(PathBuf, Vec<PathBuf>)> {
    let sources = expand_operand_pattern(src_pat, nav);
    if sources.is_empty() {
        crate::output::print_error(&t!(no_match_key, src_pat));
        return None;
    }
    if dst.is_dir() {
        return Some((dst.to_path_buf(), sources));
    }
    if dst.exists() {
        crate::output::print_error(&t!(dst_dir_key, dst.display()));
        return None;
    }
    if std::fs::create_dir_all(dst).is_err() {
        crate::output::print_error(&t!(dst_dir_key, dst.display()));
        return None;
    }
    Some((dst.to_path_buf(), sources))
}

/// `cp <pattern> <dir>`: copy every file matched by a `*` source into
/// `dst_spec` (which must be, or become, a directory). `-f` overwrites an
/// existing target file; a target directory is never replaced by a file.
pub(crate) fn copy_wildcard_batch(
    src_pat: &str,
    dst_spec: &str,
    dst: &Path,
    force: bool,
    nav: &Navigator,
) {
    let Some((dst_dir, sources)) =
        expand_wildcard_src(src_pat, dst, nav, "misc.cp.no_match", "misc.cp.dst_dir")
    else {
        return;
    };
    let mut done = 0usize;
    for src in sources {
        let name = match src.file_name() {
            Some(n) => n,
            None => continue,
        };
        let target = dst_dir.join(name);
        if same_file(&src, &target) {
            crate::output::print_error(&t!("misc.cp.same", src.display()));
            continue;
        }
        if target.exists() && !force {
            crate::output::print_error(&t!("misc.cp.exists", target.display()));
            continue;
        }
        if force && target.exists() {
            if target.is_dir() {
                // Never replace a directory with a file.
                crate::output::print_error(&t!(
                    "misc.cp.error",
                    "cannot overwrite directory with file"
                ));
                continue;
            }
            if std::fs::remove_file(&target).is_err() {
                crate::output::print_error(&t!("misc.cp.error", "cannot clear existing target"));
                continue;
            }
        }
        match copy_path(&src, &target) {
            Ok(()) => done += 1,
            Err(e) => crate::output::print_error(&t!("misc.cp.error", e)),
        }
    }
    if done > 0 {
        crate::output::print_success(&t!("misc.cp.wild_done", done, dst_spec));
    }
}

/// `mv <pattern> <dir>`: move every file matched by a `*` source into
/// `dst_spec` (which must be, or become, a directory). Mirrors
/// `copy_wildcard_batch`'s overwrite rules, with a copy+delete fallback.
pub(crate) fn move_wildcard_batch(
    src_pat: &str,
    dst_spec: &str,
    dst: &Path,
    force: bool,
    nav: &Navigator,
) {
    let Some((dst_dir, sources)) =
        expand_wildcard_src(src_pat, dst, nav, "misc.mv.no_match", "misc.mv.dst_dir")
    else {
        return;
    };
    let mut done = 0usize;
    for src in sources {
        let name = match src.file_name() {
            Some(n) => n,
            None => continue,
        };
        let target = dst_dir.join(name);
        if target.exists() && !force {
            crate::output::print_error(&t!("misc.mv.exists", target.display()));
            continue;
        }
        if force && target.exists() {
            if target.is_dir() {
                crate::output::print_error(&t!(
                    "misc.mv.error",
                    "cannot overwrite directory with file"
                ));
                continue;
            }
            if std::fs::remove_file(&target).is_err() {
                crate::output::print_error(&t!("misc.mv.error", "cannot clear existing target"));
                continue;
            }
        }
        match std::fs::rename(&src, &target) {
            Ok(()) => done += 1,
            Err(_) => match move_by_copy(&src, &target) {
                Ok(()) => done += 1,
                Err(e) => crate::output::print_error(&t!("misc.mv.error", e)),
            },
        }
    }
    if done > 0 {
        crate::output::print_success(&t!("misc.mv.wild_done", done, dst_spec));
    }
}

/// Split an argument line into tokens, respecting double quotes so
/// `mv "my file.txt" sub/` keeps the space. A quoted empty token is kept.
fn tokenize_args(args: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quoted = false;
    for ch in args.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                quoted = true;
            }
            ' ' | '\t' if !in_quotes => {
                if !current.is_empty() || quoted {
                    tokens.push(std::mem::take(&mut current));
                    quoted = false;
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() || quoted {
        tokens.push(current);
    }
    tokens
}

/// Split `mv` args into operands + force flag.
/// Respects double quotes: `mv "my file.txt" sub/ -f`.
pub(crate) fn parse_mv_args(args: &str) -> (Vec<String>, bool) {
    let mut operands: Vec<String> = Vec::new();
    let mut force = false;
    for tok in tokenize_args(args) {
        if tok == "-f" || tok == "--force" {
            force = true;
        } else if !tok.is_empty() {
            operands.push(tok);
        }
    }
    (operands, force)
}

/// Parsed `rnmf`/`rnmd` arguments. Either the classic `<old> <new>` operands,
/// or the flag form that replaces text in names:
/// `rnmf -s " " -rp "_" -e "{mp3,mp4}"`.
pub(crate) struct RenameArgs {
    pub operands: Vec<String>,
    pub force: bool,
    pub search: Option<String>,
    pub replace: Option<String>,
    pub exts: Vec<String>,
}

pub(crate) fn parse_rename_args(args: &str) -> RenameArgs {
    let mut parsed = RenameArgs {
        operands: Vec::new(),
        force: false,
        search: None,
        replace: None,
        exts: Vec::new(),
    };
    let mut tokens = tokenize_args(args).into_iter();
    while let Some(tok) = tokens.next() {
        match tok.as_str() {
            "-f" | "--force" => parsed.force = true,
            "-s" | "--search" => parsed.search = tokens.next(),
            "-rp" | "--replace" => parsed.replace = Some(tokens.next().unwrap_or_default()),
            "-e" | "--ext" => {
                if let Some(list) = tokens.next() {
                    parsed.exts.extend(parse_ext_list(&list));
                }
            }
            other => parsed.operands.push(other.to_string()),
        }
    }
    parsed
}

/// `"{exe,mp3,MP4}"`, `"mp3, mp4"` and `".mp4"` → `["exe", "mp3", "mp4"]`.
fn parse_ext_list(list: &str) -> Vec<String> {
    list.trim_matches(|c| c == '{' || c == '}' || c == '"')
        .split(',')
        .map(|ext| ext.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|ext| !ext.is_empty())
        .collect()
}

/// Fixture with two savepoints (`tp1` holding files, empty `tp2`) in a
/// temp cwd. Returns the fixture root; the caller seeds `cfg.teleports`.
#[cfg(test)]
pub(crate) fn tp_pair_fixture() -> (crate::utils::test_support::TempCwd, std::path::PathBuf) {
    let cwd = crate::utils::test_support::TempCwd::with_fixture(
        &[("tp1/file.txt", "hello"), ("tp1/sub/deep.txt", "deep")],
        &["tp1", "tp1/sub", "tp2"],
    );
    let root = std::env::current_dir().unwrap();
    (cwd, root)
}

#[cfg(test)]
pub(crate) fn tp_pair_config(root: &std::path::Path) -> crate::config::Config {
    let mut cfg = crate::config::Config::default();
    cfg.teleports.insert("tp1".to_string(), root.join("tp1"));
    cfg.teleports.insert("tp2".to_string(), root.join("tp2"));
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_segments_capture_in_order() {
        let segments = split_stars("* *").unwrap();
        assert_eq!(
            match_star_segments("good old day", &segments),
            Some(vec!["good", "old day"])
        );
        let segments = split_stars("a_*.txt").unwrap();
        assert_eq!(match_star_segments("a_1.txt", &segments), Some(vec!["1"]));
        assert_eq!(match_star_segments("b_1.txt", &segments), None);
        assert_eq!(split_stars("plain.txt"), None);
        assert_eq!(split_stars("*"), Some(vec!["".to_string(), "".to_string()]));
    }

    #[test]
    fn brace_alternatives_expand() {
        assert_eq!(
            expand_braces("* *.{mp3,mp4}").unwrap(),
            vec!["* *.mp3", "* *.mp4"]
        );
        assert_eq!(expand_braces("*.txt").unwrap(), vec!["*.txt"]);
        assert_eq!(expand_braces("*.{mp3"), None);
    }

    #[test]
    fn rename_args_parse_the_flag_form() {
        let parsed = parse_rename_args(r#"-s " " -rp "_" -e "{mp3,mp4}" -f Music"#);
        assert_eq!(parsed.search.as_deref(), Some(" "));
        assert_eq!(parsed.replace.as_deref(), Some("_"));
        assert_eq!(parsed.exts, vec!["mp3".to_string(), "mp4".to_string()]);
        assert!(parsed.force);
        assert_eq!(parsed.operands, vec!["Music".to_string()]);
        // A quoted empty replacement survives the tokenizer.
        let parsed = parse_rename_args(r#"-s " " -rp """#);
        assert_eq!(parsed.search.as_deref(), Some(" "));
        assert_eq!(parsed.replace.as_deref(), Some(""));
    }

    #[test]
    fn expand_rename_pairs_requires_matching_star_counts() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[("good old day.mp3", "1"), ("keep.txt", "k")],
            &[],
        );
        let nav = Navigator::new().unwrap();
        let pairs = expand_rename_pairs("* *.mp3", "*_*.mp3", false, &nav).unwrap();
        assert_eq!(pairs.len(), 1);
        assert_eq!(
            pairs[0].1.file_name().unwrap().to_string_lossy(),
            "good_old day.mp3"
        );
        assert_eq!(
            expand_rename_pairs("*.mp3", "*_*", false, &nav),
            Err(RenamePatternError::BadPattern)
        );
    }

    #[test]
    fn expand_rename_pairs_keeps_the_captured_text() {
        let _cwd = crate::utils::test_support::TempCwd::with_fixture(
            &[
                ("one.ntc.ral", "1"),
                ("two.ntc.ral", "2"),
                ("keep.txt", "k"),
            ],
            &["dir.ntc.ral"],
        );
        let nav = Navigator::new().unwrap();
        let pairs = expand_rename_pairs("*.ntc.ral", "*.ntc_ral", false, &nav).unwrap();
        let names: Vec<String> = pairs
            .iter()
            .map(|(_, d)| d.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["one.ntc_ral", "two.ntc_ral"]);
        // Directories never match a file pattern.
        assert_eq!(
            expand_rename_pairs("*.ral", "*.x", true, &nav)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            expand_rename_pairs("*.zzz", "*.yyy", false, &nav),
            Err(RenamePatternError::NoMatch)
        );
        assert_eq!(
            expand_rename_pairs("*.ral", "fixed.txt", false, &nav),
            Err(RenamePatternError::BadPattern)
        );
    }

    #[test]
    fn parse_mv_args_basic_and_force() {
        let (ops, force) = parse_mv_args("a.txt b.txt");
        assert_eq!(ops, vec!["a.txt", "b.txt"]);
        assert!(!force);
        let (ops, force) = parse_mv_args("a.txt sub/ -f");
        assert_eq!(ops, vec!["a.txt", "sub/"]);
        assert!(force);
        let (ops, force) = parse_mv_args("--force \"my file.txt\" \"new name.txt\"");
        assert_eq!(ops, vec!["my file.txt", "new name.txt"]);
        assert!(force);
    }

    #[test]
    fn parse_mv_args_needs_two_operands() {
        let (ops, _) = parse_mv_args("only-one");
        assert_eq!(ops.len(), 1);
        let (ops, _) = parse_mv_args("");
        assert!(ops.is_empty());
    }

    #[test]
    fn split_operands_takes_commas_and_spaces() {
        // ntc's own comma convention keeps working.
        assert_eq!(split_operands("a.txt,b.txt"), vec!["a.txt", "b.txt"]);
        assert_eq!(split_operands(" a.txt , b.txt "), vec!["a.txt", "b.txt"]);
        // A shell-expanded argv (`ntc mkf a b c`, `ntc rmf *.*`) arrives
        // space-separated and must yield one operand per word.
        assert_eq!(
            split_operands("file1 file2 file3"),
            vec!["file1", "file2", "file3"]
        );
        assert_eq!(
            split_operands("a.txt b.rs c.md"),
            vec!["a.txt", "b.rs", "c.md"]
        );
        // Mixed separators, repeated blanks and newlines collapse cleanly.
        assert_eq!(split_operands("a,b  c\n\td"), vec!["a", "b", "c", "d"]);
        assert!(split_operands("   ").is_empty());
        // Quotes keep a name with spaces whole and are stripped.
        assert_eq!(
            split_operands("\"my file.txt\" plain.txt"),
            vec!["my file.txt", "plain.txt"]
        );
        assert_eq!(split_operands("'a b c.txt'"), vec!["a b c.txt"]);
        // Windows paths keep their backslashes.
        assert_eq!(
            split_operands("C:\\dir\\file.txt"),
            vec!["C:\\dir\\file.txt"]
        );
        // Wildcards survive as single operands so pattern expansion still runs.
        assert_eq!(split_operands("*.log"), vec!["*.log"]);
    }

    #[test]
    fn is_deadlock_vault_matches_canonical_path() {
        // Isolate first: this test creates files next to `vault_path()`, which
        // must never be the real user vault.
        let home = crate::utils::test_support::IsolatedConfigHome::new();
        let vault = crate::shell::commands::builtin::deadlock::deadlock::vault::vault_path();
        assert!(
            vault.starts_with(home.path()),
            "test isolation failed: {} is outside {}",
            vault.display(),
            home.path().display()
        );
        // Direct path equality.
        assert!(is_deadlock_vault(&vault));
        std::fs::create_dir_all(vault.parent().unwrap()).unwrap();
        std::fs::write(&vault, "x").ok();
        assert!(is_deadlock_vault(&vault));
        // A different file is not the vault.
        let other = vault.with_file_name("not_the_vault.txt");
        std::fs::write(&other, "x").ok();
        assert!(!is_deadlock_vault(&other));
    }

    #[test]
    fn deadlock_vault_path_is_isolated_in_tests() {
        // Snapshot the real config root first: the isolation helper points
        // XDG_CONFIG_HOME at its tempdir, and on Linux `dirs::config_dir()`
        // follows it, which made the "real user data" check below compare the
        // vault against the isolated directory.
        let real_config = dirs::config_dir();
        let home = crate::utils::test_support::IsolatedConfigHome::new();
        let vault = crate::shell::commands::builtin::deadlock::deadlock::vault::vault_path();
        assert!(
            vault.starts_with(home.path()),
            "vault path escaped the temp config home: {}",
            vault.display()
        );
        // And it must not point into the real user config directory, even
        // though `dirs::config_dir()` ignores NTC_CONFIG_HOME on Windows.
        if let Some(real) = real_config {
            let real_vault_dir = real.join("ntc").join("deadlock");
            assert!(
                !vault.starts_with(&real_vault_dir),
                "vault path resolves to real user data: {}",
                vault.display()
            );
        }
    }
}
