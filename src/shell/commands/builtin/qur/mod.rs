//! `qur` — query files by glob, select content, display like `gs`, replace.
//!
//! Syntax:
//!   qur [glob] [-s "<pattern>"] [-rp "<replacement>"] [-dp] [-d <depth>] [-l <limit>]
//!              [-x] [-z] [-h|-g|-w]
//!
//! The glob defaults to `*.*`. `-s a|b` means `a` OR `b`; `-x` makes the
//! pattern literal, `-z` keeps case, and `-h` / `-g` / `-w` anchor the match.
//! Combined select flags are accepted, so `-sxzg a|b` == `-x -z -g -s a|b`.
//!
//! Modes:
//!   qur                         → list files matching `*.*`
//!   qur <glob>                  → list matching files (single existing file → cat it)
//!   qur <glob> -s "<pat>"       → summary per file (match counts)
//!   qur <glob> -s "<pat>" -dp   → detailed gs-style lines
//!   qur <glob> -s "<old>" -rp "<new>" → preview → confirm → in-place replace

pub(crate) mod completion;
pub(crate) mod help;

use crate::config::Config;
use crate::filetype::FormatConfig;
use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_success, print_warning};
use crate::search;
use crate::search::{MatchMode, MatchOptions};
use crate::shell::helpers::run_with_spinner;
use crate::t;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Binary / app extensions always skipped by `qur` (per user request:
/// exe, iso, zip, gz, tar + other non-text app/archive/media types).
/// The ignore/care filters (`FormatConfig`) still apply on top of this.
const QUR_SKIP_EXTS: &[&str] = &[
    "exe", "dll", "so", "bin", "iso", "img", "msi", "deb", "rpm", "apk", "jar", "war", "zip", "gz",
    "tar", "xz", "7z", "rar", "pdf", "png", "jpg", "jpeg", "gif", "bmp", "ico", "webp", "mp3",
    "wav", "ogg", "flac", "mp4", "avi", "mkv", "mov", "o", "obj", "a", "lib", "pyc", "pyo",
    "class", "sqlite", "db", "db3", "vhd", "vhdx", "dmg",
];

#[derive(Debug, Clone)]
pub(crate) struct QurArgs {
    pub globs: Vec<String>,
    pub select: Option<String>,
    pub replace: Option<String>,
    pub display: bool,
    pub max_depth: usize,
    pub limit: Option<usize>,
    pub help: bool,
    pub options: MatchOptions,
    pub ignore: crate::explorer::IgnoreRules,
    /// `-c` / `--care`: search normally ignored directories and files too.
    pub care: bool,
}

/// Tokenize respecting both double and single quotes.
fn tokenize_qur_args(args: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for ch in args.chars() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                } else {
                    current.push(ch);
                }
            }
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                ' ' | '\t' => {
                    if !current.is_empty() {
                        parts.push(std::mem::take(&mut current));
                    }
                }
                _ => current.push(ch),
            },
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}

fn parse_usize_value(v: Option<&String>) -> Option<usize> {
    v.and_then(|s| s.parse::<usize>().ok())
}

/// `-sxzg` style combinations: `-s` followed by any of `x z h g w`.
fn is_select_combo(flag: &str) -> bool {
    flag.strip_prefix("-s")
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| "xzhgw".contains(c)))
}

fn set_match_mode(opts: &mut MatchOptions, mode: MatchMode) -> std::result::Result<(), String> {
    if opts.mode != MatchMode::Contains && opts.mode != mode {
        return Err("mode_conflict".into());
    }
    opts.mode = mode;
    Ok(())
}

fn apply_match_flags(flags: &str, opts: &mut MatchOptions) -> std::result::Result<(), String> {
    for ch in flags.chars() {
        match ch {
            'x' => opts.literal = true,
            'z' => opts.case_sensitive = true,
            'h' => set_match_mode(opts, MatchMode::StartsWith)?,
            'g' => set_match_mode(opts, MatchMode::EndsWith)?,
            'w' => set_match_mode(opts, MatchMode::Whole)?,
            _ => {}
        }
    }
    Ok(())
}

/// True when a token is a valid `qur` flag, so a value-taking flag never
/// consumes it as its value.
fn is_known_flag(token: &str) -> bool {
    let base = token.split_once('=').map(|(f, _)| f).unwrap_or(token);
    matches!(
        base,
        "-s" | "--select"
            | "-rp"
            | "--replace"
            | "-dp"
            | "--display"
            | "-d"
            | "--depth"
            | "-l"
            | "--limit"
            | "-c"
            | "--care"
            | "--help"
            | "-x"
            | "-z"
            | "-h"
            | "-g"
            | "-w"
    ) || is_select_combo(base)
}

/// Parse `qur` args in any flag order. Returns Err(usage_key) on error.
pub(crate) fn parse_qur_args(args: &str) -> std::result::Result<QurArgs, String> {
    use crate::shell::commands::support::report_view::{extract_ignore_filters, ViewMode};

    let default_depth = Config::global_get_max_depth();
    // Ignore flags take a name value, so they are removed before the globs
    // and the other value-taking flags are read.
    let (ignore, cleaned) =
        extract_ignore_filters(args, ViewMode::All).map_err(|_| "empty_ignore".to_string())?;
    let parts = tokenize_qur_args(&cleaned);
    let mut globs: Vec<String> = Vec::new();
    let mut select: Option<String> = None;
    let mut replace: Option<String> = None;
    let mut display = false;
    let mut max_depth = default_depth;
    let mut limit: Option<usize> = None;
    let mut help = false;
    let mut care = false;
    let mut options = MatchOptions::default();

    let mut i = 0;
    while i < parts.len() {
        let p = parts[i].as_str();
        // Support `-flag=value` form.
        let (flag, inline_val) = match p.split_once('=') {
            Some((f, v)) => (f, Some(v.to_string())),
            None => (p, None),
        };
        match flag {
            f if f == "-s" || f == "--select" || is_select_combo(f) => {
                if is_select_combo(f) {
                    apply_match_flags(&f[2..], &mut options)?;
                }
                let has_inline = inline_val.is_some();
                let val = inline_val
                    .clone()
                    .or_else(|| parts.get(i + 1).cloned().filter(|nxt| !is_known_flag(nxt)));
                match val {
                    Some(v) => {
                        select = Some(v);
                        if !has_inline {
                            i += 1;
                        }
                    }
                    None => return Err("empty_select".into()),
                }
            }
            "-rp" | "--replace" => {
                let has_inline = inline_val.is_some();
                let val = inline_val
                    .clone()
                    .or_else(|| parts.get(i + 1).cloned().filter(|nxt| !is_known_flag(nxt)));
                match val {
                    Some(v) => {
                        replace = Some(v);
                        if !has_inline {
                            i += 1;
                        }
                    }
                    None => return Err("empty_replace".into()),
                }
            }
            "-dp" | "--display" => display = true,
            "-c" | "--care" => care = true,
            "-x" => options.literal = true,
            "-z" => options.case_sensitive = true,
            "-h" => set_match_mode(&mut options, MatchMode::StartsWith)?,
            "-g" => set_match_mode(&mut options, MatchMode::EndsWith)?,
            "-w" => set_match_mode(&mut options, MatchMode::Whole)?,
            "-d" | "--depth" => {
                let has_inline = inline_val.is_some();
                let raw = inline_val.clone().or_else(|| parts.get(i + 1).cloned());
                match parse_usize_value(raw.as_ref()) {
                    Some(v) => {
                        max_depth = v;
                        if !has_inline {
                            i += 1;
                        }
                    }
                    None => {
                        // Treat as positional glob (e.g. a file literally named "-d").
                        globs.push(parts[i].clone());
                    }
                }
            }
            "-l" | "--limit" => {
                let has_inline = inline_val.is_some();
                let raw = inline_val.clone().or_else(|| parts.get(i + 1).cloned());
                match parse_usize_value(raw.as_ref()).filter(|v| *v > 0) {
                    Some(v) => {
                        limit = Some(v);
                        if !has_inline {
                            i += 1;
                        }
                    }
                    None => globs.push(parts[i].clone()),
                }
            }
            s if s.starts_with("--limit=") => {
                if let Some(v) = s["--limit=".len()..]
                    .parse::<usize>()
                    .ok()
                    .filter(|v| *v > 0)
                {
                    limit = Some(v);
                } else {
                    globs.push(parts[i].clone());
                }
            }
            "--help" => help = true,
            other => globs.push(other.to_string()),
        }
        i += 1;
    }

    if !help && globs.is_empty() {
        globs.push("*.*".to_string());
    }
    if replace.is_some() && select.is_none() {
        return Err("replace_needs_select".into());
    }
    if display && select.is_none() {
        return Err("display_needs_select".into());
    }

    Ok(QurArgs {
        globs,
        select,
        replace,
        display,
        max_depth,
        limit,
        help,
        options,
        ignore,
        care,
    })
}

/// True if the file extension is in the binary/app skip list.
fn is_qur_skipped_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| QUR_SKIP_EXTS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// Pure glob matcher used by `resolve_qur_files` (unit-testable).
/// - `rel` is the `/`-separated path relative to the search root.
/// - If the glob contains `/` or `\`, match against the relative path;
///   otherwise match against the file name.
/// - With wildcards → [`search::matches_wildcard`]; without → case-insensitive substring.
pub(crate) fn file_matches_glob(file_name: &str, rel: &str, glob: &str) -> bool {
    let norm = glob.replace('\\', "/");
    if norm.contains('/') {
        if search::has_wildcards(&norm) {
            search::matches_wildcard(&norm, rel)
                || search::matches_wildcard(norm.rsplit('/').next().unwrap_or(&norm), file_name)
        } else {
            rel.to_lowercase().contains(&norm.to_lowercase())
                || file_name.to_lowercase().contains(&glob.to_lowercase())
        }
    } else if search::has_wildcards(glob) {
        search::matches_wildcard(glob, file_name)
    } else {
        file_name.to_lowercase().contains(&glob.to_lowercase())
    }
}

/// Resolve globs to concrete files under `root` (recursive, ignore-aware).
/// Handles: direct file path, existing dir (search inside it), and
/// filename / relative-path glob patterns. Binary exts are skipped here;
/// size / UTF-8 checks happen at read time.
/// Resolve globs with `qur`'s `-if/-ie/-id/-i` ignore rules applied while
/// walking; an explicitly named file is still searched.
pub(crate) fn resolve_qur_files_filtered(
    root: &Path,
    globs: &[String],
    max_depth: usize,
    ignore: &crate::explorer::IgnoreRules,
    care: bool,
) -> Vec<PathBuf> {
    let eff = if care {
        crate::config::EffectiveIgcare::default()
    } else {
        Config::effective_igcare()
    };
    let fmt_cfg = if care {
        FormatConfig::without_ignores()
    } else {
        FormatConfig::from_both()
    };
    let mut out: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    for glob in globs {
        // Direct file hit (e.g. `qur file.txt`).
        let direct = root.join(glob);
        if direct.is_file() {
            if !is_qur_skipped_ext(&direct) && seen.insert(direct.clone()) {
                out.push(direct);
            }
            continue;
        }
        // Existing dir → search inside it with a catch-all.
        let (walk_root, eff_glob) = if direct.is_dir() {
            (direct, "*".to_string())
        } else {
            (root.to_path_buf(), glob.clone())
        };
        for (_name, path) in
            search::walk_files_filtered(&walk_root, max_depth, &eff, &fmt_cfg, Some(ignore))
        {
            if is_qur_skipped_ext(&path) {
                continue;
            }
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string();
            let rel = path
                .strip_prefix(&walk_root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| file_name.clone());
            if file_matches_glob(&file_name, &rel, &eff_glob) && seen.insert(path.clone()) {
                out.push(path);
            }
        }
    }

    out.sort();
    out
}

/// Count matching occurrences in `line` under the same rules as the search
/// (`OR` alternatives, `-x` literal, `-z` case, and anchored modes).
pub(crate) fn count_line_matches(line: &str, pattern: &str, opts: MatchOptions) -> usize {
    search::highlight_segments_opts(line, pattern, opts)
        .iter()
        .filter(|(_, is_match)| *is_match)
        .count()
}

/// Replace the matches selected by `opts` with `rep`.
/// Returns `(new_line, replacements)`.
pub(crate) fn replace_line_opts(
    line: &str,
    pattern: &str,
    rep: &str,
    opts: MatchOptions,
) -> (String, usize) {
    let mut out = String::with_capacity(line.len() + rep.len());
    let mut count = 0;
    for (segment, is_match) in search::highlight_segments_opts(line, pattern, opts) {
        if is_match {
            out.push_str(rep);
            count += 1;
        } else {
            out.push_str(segment);
        }
    }
    (out, count)
}

fn print_qur_usage() {
    print_error(&t!("misc.qur.usage"));
    println!("  {}", t!("misc.qur.example1"));
    println!("  {}", t!("misc.qur.example2"));
    println!("  {}", t!("misc.qur.example3"));
    println!("  {}", t!("misc.qur.example4"));
}

fn file_size_label(path: &Path) -> String {
    if let Ok(md) = std::fs::metadata(path) {
        let size = md.len();
        if size < 1024 {
            format!("({} B)", size)
        } else if size < 1024 * 1024 {
            format!("({:.1} KB)", size as f64 / 1024.0)
        } else {
            format!("({:.1} MB)", size as f64 / (1024.0 * 1024.0))
        }
    } else {
        String::new()
    }
}

/// Extract `-s/--select`, `-rp/--replace`, `-l/--limit` and match flags from
/// `qur` args for the piped-input mode. Globs, `-dp` and `-d` are ignored; the
/// select pattern is required (returns `Err` otherwise).
pub(crate) fn parse_qur_stdin_args(
    args: &str,
) -> std::result::Result<(String, Option<String>, Option<usize>, MatchOptions), String> {
    let parts = tokenize_qur_args(args);
    let mut select: Option<String> = None;
    let mut replace: Option<String> = None;
    let mut limit: Option<usize> = None;
    let mut options = MatchOptions::default();

    let mut i = 0;
    while i < parts.len() {
        let p = parts[i].as_str();
        let (flag, inline_val) = match p.split_once('=') {
            Some((f, v)) => (f, Some(v.to_string())),
            None => (p, None),
        };
        match flag {
            f if f == "-s" || f == "--select" || is_select_combo(f) => {
                if is_select_combo(f) {
                    apply_match_flags(&f[2..], &mut options)?;
                }
                let has_inline = inline_val.is_some();
                let val = inline_val
                    .clone()
                    .or_else(|| parts.get(i + 1).cloned().filter(|nxt| !is_known_flag(nxt)));
                match val {
                    Some(v) => {
                        select = Some(v);
                        if !has_inline {
                            i += 1;
                        }
                    }
                    None => return Err("empty_select".into()),
                }
            }
            "-rp" | "--replace" => {
                let has_inline = inline_val.is_some();
                let val = inline_val
                    .clone()
                    .or_else(|| parts.get(i + 1).cloned().filter(|nxt| !is_known_flag(nxt)));
                match val {
                    Some(v) => {
                        replace = Some(expand_escapes(&v));
                        if !has_inline {
                            i += 1;
                        }
                    }
                    None => return Err("empty_replace".into()),
                }
            }
            "-l" | "--limit" => {
                let has_inline = inline_val.is_some();
                let raw = inline_val.clone().or_else(|| parts.get(i + 1).cloned());
                if let Some(v) = parse_usize_value(raw.as_ref()).filter(|v| *v > 0) {
                    limit = Some(v);
                    if !has_inline {
                        i += 1;
                    }
                }
            }
            "-x" => options.literal = true,
            "-z" => options.case_sensitive = true,
            "-h" => set_match_mode(&mut options, MatchMode::StartsWith)?,
            "-g" => set_match_mode(&mut options, MatchMode::EndsWith)?,
            "-w" => set_match_mode(&mut options, MatchMode::Whole)?,
            _ => {}
        }
        i += 1;
    }

    match select {
        // A whitespace-only pattern is a real pattern (`-s " "` finds spaces),
        // so only an empty value counts as missing.
        Some(s) if !s.is_empty() => Ok((expand_escapes(&s), replace, limit, options)),
        _ => Err("stdin_needs_select".into()),
    }
}

/// Expand the escapes accepted in `-s`/`-rp` values when reading piped input:
/// `\n` → newline, `\t` → tab, `\r` → carriage return, `\\` → backslash.
/// Any other escape is kept verbatim.
fn expand_escapes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Handle piped / redirected text in stdin mode. `-s <pattern>` filters the
/// text with the same default OR / case rules as file search; with
/// `-rp <replacement>` the piped text is rewritten instead (escapes like `\n`
/// and `\t` are expanded in both).
fn run_qur_stdin(args: &str, text: &str) -> Result<bool> {
    let (pattern, replace, limit, options) = match parse_qur_stdin_args(args) {
        Ok(v) => v,
        Err(e) => {
            let key = match e.as_str() {
                "empty_replace" => "misc.qur.empty_replace",
                "mode_conflict" => "misc.qur.mode_conflict",
                _ => "misc.qur.stdin_needs_select",
            };
            print_error(&t!(key));
            return Ok(false);
        }
    };

    // ── replace mode (-rp): rewrite the piped text in place ──
    if let Some(rep) = replace {
        let mut out = String::with_capacity(text.len() + 16);
        for (i, line) in text.lines().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            let (new_line, _) = replace_line_opts(line, &pattern, &rep, options);
            out.push_str(&new_line);
        }
        if text.ends_with('\n') {
            out.push('\n');
        }
        let out = match limit {
            Some(lim) => {
                let mut limited: String =
                    out.lines().take(lim).map(|l| format!("{}\n", l)).collect();
                if !out.ends_with('\n') {
                    limited.truncate(limited.trim_end_matches('\n').len());
                }
                limited
            }
            None => out,
        };
        print!("{}", out);
        return Ok(false);
    }

    let mut matches = search::search_text_lines_opts(text, &pattern, options);
    if let Some(lim) = limit {
        if matches.len() > lim {
            matches.truncate(lim);
        }
    }
    if matches.len() > 5_000 {
        matches.truncate(5_000);
    }
    print!(
        "{}",
        search::format_text_matches_opts(&matches, &pattern, options)
    );
    Ok(false)
}

pub fn cmd_qur(args: &str, nav: &mut Navigator) -> Result<bool> {
    // Piped / redirected input (including an external `... | ntc qur -s pat`):
    // `qur -s <pattern>` filters the provided text. `None` means stdin is a
    // terminal or an empty pipe, so the normal filename search runs.
    if let Some(text) = crate::shell::stdin::read_to_string() {
        return run_qur_stdin(args, &text);
    }

    let parsed = match parse_qur_args(args) {
        Ok(p) => p,
        Err(e) => {
            match e.as_str() {
                "replace_needs_select" => print_error(&t!("misc.qur.replace_needs_select")),
                "display_needs_select" => print_error(&t!("misc.qur.display_needs_select")),
                "empty_select" => print_error(&t!("misc.qur.empty_select")),
                "empty_replace" => print_error(&t!("misc.qur.empty_replace")),
                "mode_conflict" => print_error(&t!("misc.qur.mode_conflict")),
                "empty_ignore" => {
                    print_error(&t!("cmd.report.missing_value", "-if/-ie/-id/-i"));
                    print_qur_usage();
                }
                _ => print_qur_usage(),
            }
            return Ok(false);
        }
    };
    if parsed.help {
        print_qur_usage();
        return Ok(false);
    }

    let root = nav.current_path().to_path_buf();
    let files = run_with_spinner(&t!("misc.qur.searching"), || {
        resolve_qur_files_filtered(
            &root,
            &parsed.globs,
            parsed.max_depth,
            &parsed.ignore,
            parsed.care,
        )
    });

    if files.is_empty() {
        print_warning(&t!("misc.qur.no_files", parsed.globs.join(", ")));
        return Ok(false);
    }

    // ── bare mode: list files, or cat a single direct file ──
    if parsed.select.is_none() {
        if files.len() == 1
            && parsed.globs.len() == 1
            && !search::has_wildcards(&parsed.globs[0])
            && root.join(&parsed.globs[0]).is_file()
        {
            let show_lines = Config::global_get_show_line_numbers();
            crate::output::cat_file_with_syntax(&files[0], show_lines)?;
            return Ok(false);
        }
        println!();
        println!("{}", t!("misc.qur.files_header", files.len()).cyan().bold());
        for (i, f) in files.iter().enumerate() {
            let rel = search::display_content_path(f, &root);
            println!(
                "  {}. {} {}",
                (i + 1).to_string().yellow(),
                rel,
                file_size_label(f).dimmed()
            );
        }
        println!();
        return Ok(false);
    }

    // ── select mode ──
    let pattern = parsed.select.clone().unwrap();
    // Only a truly empty pattern is an error: `-s " "` searches for the space
    // character itself (blank-separated words), which used to be rejected.
    if pattern.is_empty() {
        print_error(&t!("misc.qur.empty_select"));
        return Ok(false);
    }
    let matches = run_with_spinner(&t!("misc.qur.searching"), || {
        search::search_content_in_files_opts(&files, &pattern, parsed.options)
    });
    if matches.is_empty() {
        print_warning(&t!("misc.qur.no_matches", pattern));
        return Ok(false);
    }
    let total_found = matches.len();

    // ── replace mode: preview → confirm → write ──
    if let Some(ref replacement) = parsed.replace {
        // Per-file occurrence counts (match lines may hold several hits).
        let mut per_file: Vec<(PathBuf, usize)> = Vec::new();
        let mut total_occ = 0usize;
        {
            use std::collections::BTreeMap;
            let mut map: BTreeMap<PathBuf, usize> = BTreeMap::new();
            for m in &matches {
                *map.entry(m.file_path.clone()).or_insert(0) +=
                    count_line_matches(&m.line, &pattern, parsed.options).max(1);
            }
            for (p, c) in map {
                total_occ += c;
                per_file.push((p, c));
            }
        }
        println!();
        println!(
            "{}",
            t!(
                "misc.qur.replace_preview",
                pattern,
                replacement,
                total_occ,
                per_file.len()
            )
            .cyan()
            .bold()
        );
        let preview_n = matches.len().min(20);
        for (i, m) in matches.iter().take(preview_n).enumerate() {
            let rel = search::display_content_path(&m.file_path, &root);
            let highlighted =
                search::highlight_pattern_opts(m.line.trim(), &pattern, parsed.options);
            println!("  {}. {}:{}: {}", i + 1, rel, m.line_number, highlighted);
        }
        if matches.len() > preview_n {
            println!("  ... ({} more)", matches.len() - preview_n);
        }
        println!();
        for (p, c) in &per_file {
            println!(
                "  {} — {} occurrence{}",
                search::display_content_path(p, &root),
                c,
                if *c == 1 { "" } else { "s" }
            );
        }
        println!();
        print!(
            "{} ",
            t!("misc.qur.confirm", total_occ, per_file.len()).yellow()
        );
        let _ = io::stdout().flush();
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        let answer = answer.trim().to_lowercase();
        if answer != "y" && answer != "yes" {
            print_info(&t!("misc.qur.cancelled"));
            return Ok(false);
        }
        let mut files_written = 0usize;
        let mut occ_written = 0usize;
        let mut skipped = 0usize;
        for (path, _) in &per_file {
            let content = match std::fs::read_to_string(path) {
                Ok(c) => c,
                Err(_) => {
                    skipped += 1;
                    continue;
                }
            };
            let mut new_lines: Vec<String> = Vec::new();
            let mut file_occ = 0usize;
            for line in content.lines() {
                let (nl, c) = replace_line_opts(line, &pattern, replacement, parsed.options);
                file_occ += c;
                new_lines.push(nl);
            }
            let mut new_content = new_lines.join("\n");
            if content.ends_with('\n') {
                new_content.push('\n');
            }
            match std::fs::write(path, new_content) {
                Ok(_) => {
                    files_written += 1;
                    occ_written += file_occ;
                }
                Err(e) => {
                    print_warning(&format!("{}: {}", path.display(), e));
                    skipped += 1;
                }
            }
        }
        print_success(&t!("misc.qur.replaced", occ_written, files_written));
        if skipped > 0 {
            print_warning(&t!("misc.qur.skipped", skipped));
        }
        return Ok(false);
    }

    // ── display mode (-dp): gs-style detailed lines ──
    if parsed.display {
        let mut shown = matches;
        if shown.len() > 5_000 {
            print_warning(&t!("misc.qur.many_results", shown.len()));
            shown.truncate(5_000);
        }
        if let Some(lim) = parsed.limit {
            if shown.len() > lim {
                shown.truncate(lim);
            }
        }
        let output = search::format_content_results_opts(
            &shown,
            &pattern,
            parsed.max_depth,
            &root,
            total_found,
            parsed.options,
        );
        print!("{}", output);
        return Ok(false);
    }

    // ── select summary mode (-s without -dp/-rp) ──
    {
        use std::collections::BTreeMap;
        let mut map: BTreeMap<PathBuf, usize> = BTreeMap::new();
        for m in &matches {
            *map.entry(m.file_path.clone()).or_insert(0) += 1;
        }
        let mut entries: Vec<(PathBuf, usize)> = map.into_iter().collect();
        entries.sort();
        if let Some(lim) = parsed.limit {
            if entries.len() > lim {
                entries.truncate(lim);
            }
        }
        println!();
        println!(
            "{}",
            t!(
                "misc.qur.summary_header",
                pattern,
                total_found,
                entries.len()
            )
            .cyan()
            .bold()
        );
        for (i, (p, c)) in entries.iter().enumerate() {
            println!(
                "  {}. {} ({} match{})",
                (i + 1).to_string().yellow(),
                search::display_content_path(p, &root),
                c,
                if *c == 1 { "" } else { "es" }
            );
        }
        if total_found > matches.len() {
            println!("  ... ({} total match lines)", total_found);
        }
        println!();
        println!("{}", t!("misc.qur.summary_hint").dimmed());
    }
    Ok(false)
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "qur",
    aliases: &[],
    help_topic: Some("qur"),
    // `-h` is starts-with, so only `--help` is the help form.
    flags: FlagPolicy::CommandOwnsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_qur),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_bare_glob() {
        let a = parse_qur_args("*.*").unwrap();
        assert_eq!(a.globs, vec!["*.*".to_string()]);
        assert!(a.select.is_none());
        assert!(!a.display);

        // The glob is optional and defaults to `*.*`.
        let b = parse_qur_args("").unwrap();
        assert_eq!(b.globs, vec!["*.*".to_string()]);
        let c = parse_qur_args("-s foo").unwrap();
        assert_eq!(c.globs, vec!["*.*".to_string()]);
        assert_eq!(c.select.as_deref(), Some("foo"));
    }

    #[test]
    fn parse_match_flags_and_combined_select() {
        let a = parse_qur_args("-sxzg a|b").unwrap();
        assert_eq!(a.select.as_deref(), Some("a|b"));
        assert!(a.options.literal);
        assert!(a.options.case_sensitive);
        assert_eq!(a.options.mode, MatchMode::EndsWith);

        let b = parse_qur_args("*.rs -x -z -g -s a|b").unwrap();
        assert_eq!(b.select.as_deref(), Some("a|b"));
        assert!(b.options.literal);
        assert!(b.options.case_sensitive);
        assert_eq!(b.options.mode, MatchMode::EndsWith);

        assert_eq!(
            parse_qur_args("-sh foo").unwrap().options.mode,
            MatchMode::StartsWith
        );
        assert_eq!(
            parse_qur_args("-sw foo").unwrap().options.mode,
            MatchMode::Whole
        );
        assert!(parse_qur_args("-h -g -s foo").is_err());
        assert!(parse_qur_args("-shg foo").is_err());
    }

    #[test]
    fn parse_select_display_replace() {
        let a = parse_qur_args("*.* -s \"foo bar\" -dp").unwrap();
        assert_eq!(a.select.as_deref(), Some("foo bar"));
        assert!(a.display);
        let b = parse_qur_args("*.rs -s old -rp new -d 3").unwrap();
        assert_eq!(b.select.as_deref(), Some("old"));
        assert_eq!(b.replace.as_deref(), Some("new"));
        assert_eq!(b.max_depth, 3);
    }

    #[test]
    fn parse_rejects_replace_without_select() {
        assert!(parse_qur_args("*.* -rp new").is_err());
        assert!(parse_qur_args("*.* -dp").is_err());
    }

    #[test]
    fn parse_stdin_args_extracts_select_and_limit() {
        let (p, r, l, o) = parse_qur_stdin_args("-s foo").unwrap();
        assert_eq!(p, "foo");
        assert_eq!(r, None);
        assert_eq!(l, None);
        assert!(!o.literal && !o.case_sensitive);

        let (p, r, l, _) = parse_qur_stdin_args("-s \"foo bar\" -l 5").unwrap();
        assert_eq!(p, "foo bar");
        assert_eq!(r, None);
        assert_eq!(l, Some(5));

        let (p, r, l, _) = parse_qur_stdin_args("--select=old --limit=3").unwrap();
        assert_eq!(p, "old");
        assert_eq!(r, None);
        assert_eq!(l, Some(3));

        // Globs and display flags are ignored in stdin mode.
        let (p, r, l, _) = parse_qur_stdin_args("*.rs -s needle -l 1 -dp").unwrap();
        assert_eq!(p, "needle");
        assert_eq!(r, None);
        assert_eq!(l, Some(1));

        let (p, _, _, o) = parse_qur_stdin_args("-sxzh a|b").unwrap();
        assert_eq!(p, "a|b");
        assert!(o.literal);
        assert!(o.case_sensitive);
        assert_eq!(o.mode, MatchMode::StartsWith);
        assert!(parse_qur_stdin_args("-h -g -s foo").is_err());
    }

    /// `-s " "` must reach the search as a one-space pattern: blank-separated
    /// words are a real thing to look for, not a missing value.
    #[test]
    fn space_pattern_is_accepted_in_file_and_stdin_modes() {
        let a = parse_qur_args("sample.txt -s \" \"").unwrap();
        assert_eq!(a.select.as_deref(), Some(" "));
        assert_eq!(a.globs, vec!["sample.txt".to_string()]);

        let b = parse_qur_args("' ' -s '  '").unwrap();
        assert_eq!(b.select.as_deref(), Some("  "));

        // Piped mode keeps it too.
        let (p, _, _, _) = parse_qur_stdin_args("-s \" \"").unwrap();
        assert_eq!(p, " ");

        // An empty value is still an error.
        assert!(parse_qur_stdin_args("-s \"\"").is_err());
    }

    #[test]
    fn parse_stdin_args_extracts_replace_with_escapes() {
        let (p, r, l, _) = parse_qur_stdin_args("-s ; -rp \"\\n\"").unwrap();
        assert_eq!(p, ";");
        assert_eq!(r.as_deref(), Some("\n"));
        assert_eq!(l, None);

        let (p, r, _, _) = parse_qur_stdin_args("--select=\\t --replace=a\\tb").unwrap();
        assert_eq!(p, "\t");
        assert_eq!(r.as_deref(), Some("a\tb"));
    }

    #[test]
    fn expand_escapes_handles_known_sequences() {
        assert_eq!(expand_escapes("a\\nb\\tc\\rd\\\\e"), "a\nb\tc\rd\\e");
        assert_eq!(expand_escapes("\\q"), "\\q");
        assert_eq!(expand_escapes("plain"), "plain");
    }

    #[test]
    fn stdin_replace_turns_semicolons_into_newlines() {
        let text = "one;two;three\nfour;five\n";
        let (pattern, replace, limit, options) = parse_qur_stdin_args("-s ; -rp \"\\n\"").unwrap();
        let rep = replace.expect("replacement");
        let mut out = String::new();
        for (i, line) in text.lines().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            out.push_str(&replace_line_opts(line, &pattern, &rep, options).0);
        }
        assert_eq!(out, "one\ntwo\nthree\nfour\nfive");
        assert_eq!(limit, None);
    }

    #[test]
    fn parse_stdin_args_requires_select() {
        assert!(parse_qur_stdin_args("*.rs").is_err());
        assert!(parse_qur_stdin_args("-l 5").is_err());
    }

    #[test]
    fn glob_matches_wildcard_and_substring() {
        assert!(file_matches_glob("main.rs", "main.rs", "*.rs"));
        assert!(file_matches_glob("main.rs", "main.rs", "*.*"));
        assert!(!file_matches_glob("main.rs", "main.rs", "*.md"));
        assert!(file_matches_glob("main.rs", "src/main.rs", "src/*.rs"));
        assert!(file_matches_glob("README.md", "README.md", "read"));
    }

    #[test]
    fn replace_follows_match_options() {
        let d = MatchOptions::default();
        let (s, c) = replace_line_opts("Foo foo FOO", "foo", "bar", d);
        assert_eq!(s, "bar bar bar");
        assert_eq!(c, 3);
        let (s2, c2) = replace_line_opts("no hit", "zzz", "bar", d);
        assert_eq!(s2, "no hit");
        assert_eq!(c2, 0);

        // Default search treats `a|b` as alternatives.
        let (s, c) = replace_line_opts("a or b", "a|b", "X", d);
        assert_eq!((s.as_str(), c), ("X or X", 2));

        // `-x` makes the same pattern one literal string.
        let literal = MatchOptions {
            literal: true,
            ..MatchOptions::default()
        };
        let (s, c) = replace_line_opts("a or b", "a|b", "X", literal);
        assert_eq!((s.as_str(), c), ("a or b", 0));

        // `-z` keeps case.
        let cased = MatchOptions {
            case_sensitive: true,
            ..MatchOptions::default()
        };
        let (s, c) = replace_line_opts("Foo foo FOO", "foo", "bar", cased);
        assert_eq!((s.as_str(), c), ("Foo bar FOO", 1));

        // Anchored modes replace only the selected span.
        let starts = MatchOptions {
            mode: MatchMode::StartsWith,
            ..MatchOptions::default()
        };
        assert_eq!(
            replace_line_opts("  foo bar", "foo", "X", starts),
            ("  X bar".to_string(), 1)
        );
        let whole = MatchOptions {
            mode: MatchMode::Whole,
            ..MatchOptions::default()
        };
        assert_eq!(
            replace_line_opts("  foo  ", "foo", "X", whole),
            ("  X  ".to_string(), 1)
        );
    }

    #[test]
    fn ignore_flags_skip_files_and_dirs() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("keep.txt"), "x").unwrap();
        std::fs::write(dir.path().join("skip.log"), "x").unwrap();
        std::fs::create_dir(dir.path().join("vendor")).unwrap();
        std::fs::write(dir.path().join("vendor/dep.txt"), "x").unwrap();

        let parsed = parse_qur_args("-c -if \"*.log\" -id vendor/").unwrap();
        assert!(parsed.care);
        assert!(parsed.ignore.matches("skip.log", false));
        assert!(parsed.ignore.matches("vendor", true));
        let files =
            resolve_qur_files_filtered(dir.path(), &["*".to_string()], 10, &parsed.ignore, false);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"keep.txt".to_string()));
        assert!(!names.contains(&"skip.log".to_string()));
        assert!(!names.contains(&"dep.txt".to_string()));
    }

    #[test]
    fn resolve_and_search_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.rs"), "hello foo\nsecond\n").unwrap();
        std::fs::write(dir.path().join("b.md"), "nothing here\n").unwrap();
        std::fs::write(dir.path().join("c.exe"), "foo binary\n").unwrap();
        let files = resolve_qur_files_filtered(
            dir.path(),
            &["*.*".to_string()],
            0,
            &crate::explorer::IgnoreRules::default(),
            false,
        );
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"a.rs".to_string()));
        assert!(names.contains(&"b.md".to_string()));
        assert!(!names.contains(&"c.exe".to_string()));
        let hits = search::search_content_in_files_opts(&files, "foo", MatchOptions::default());
        assert_eq!(hits.len(), 1);
        assert!(hits[0].file_path.ends_with("a.rs"));
    }
}
