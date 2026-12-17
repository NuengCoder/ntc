use crate::config::{Config, ConfigScope};
use crate::explorer::{
    calculate_total_size, format_tree, format_tree_with_sizes, generate_tree, human_readable_size,
    tree_line_kind, TreeLineKind,
};
use crate::filetype::strip_unc_prefix;
use crate::navigator::Navigator;
use crate::output::{print_error, print_separator, print_success, print_warning};
use crate::t;
use crate::teleport::TeleportManager;

use crate::utils::theme::style::ThemeColorize;
use anyhow::{bail, Result};
use std::collections::HashSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

// ============================================================================
// Target path resolution for size / view (paths and teleport savepoints)
// ============================================================================

/// Result of extracting a target path specifier from command args.
pub(crate) struct TargetArg {
    pub path: Option<PathBuf>,
    pub rest: Vec<String>,
}

/// Tokenize args respecting double-quoted sections (so quoted paths survive).
fn tokenize_args(args: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in args.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ' ' | '\t' if !in_quotes => {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}

/// Pull a target path specifier out of `size`/`view` args.
/// Recognizes `-p <val>` / `--path <val>`, `@name`, a bare non-flag token,
/// and tokens after `--`. `value_flags` are flags that take a value (e.g.
/// `-d`/`--depth`) and are preserved in `rest` along with their value so the
/// caller's flag parser can consume them unchanged.
/// Size flags that take an *optional* minimum-size value (`-s 10MB`
/// filters, bare `-s` only shows). The value is consumed only when the
/// next token parses via [`crate::explorer::parse_size_value`], so
/// `view -s src` still treats `src` as the target path.
fn is_optional_size_flag(tok: &str) -> bool {
    matches!(
        tok,
        "-s" | "--size" | "-fs" | "--filesize" | "-ds" | "--dirsize"
    )
}

fn extract_target_spec(args: &str, value_flags: &[&str]) -> (Option<String>, Vec<String>) {
    let tokens = tokenize_args(args);
    let mut target: Option<String> = None;
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let tok = &tokens[i];
        match tok.as_str() {
            "-p" | "--path" => {
                if i + 1 < tokens.len() {
                    if target.is_none() {
                        target = Some(tokens[i + 1].clone());
                    }
                    i += 1;
                }
            }
            "--" => {
                for j in (i + 1)..tokens.len() {
                    if target.is_none() && !tokens[j].is_empty() {
                        target = Some(tokens[j].clone());
                    }
                }
                break;
            }
            _ => {
                if tok.starts_with('@') && tok.len() > 1 {
                    if target.is_none() {
                        target = Some(tok.clone());
                    }
                } else if value_flags.contains(&tok.as_str()) {
                    rest.push(tok.clone());
                    if i + 1 < tokens.len() {
                        rest.push(tokens[i + 1].clone());
                        i += 1;
                    }
                } else if is_optional_size_flag(tok.as_str())
                    && i + 1 < tokens.len()
                    && crate::explorer::parse_size_value(&tokens[i + 1]).is_some()
                {
                    rest.push(tok.clone());
                    rest.push(tokens[i + 1].clone());
                    i += 1;
                } else if tok.starts_with('-') {
                    rest.push(tok.clone());
                } else if target.is_none() {
                    target = Some(tok.clone());
                } else {
                    rest.push(tok.clone());
                }
            }
        }
        i += 1;
    }
    (target, rest)
}

/// Resolve a path specifier to a concrete directory.
/// `@name` always means a teleport savepoint. Otherwise the disk path wins;
/// a matching teleport name is used as a fallback.
pub(crate) fn resolve_target_spec(spec: &str, nav: &Navigator) -> Result<PathBuf> {
    resolve_target_spec_inner(spec, nav, false)
}

/// Same as [`resolve_target_spec`] but also accepts files.
/// Used by `size` (and CLI `--size`) so `size Cargo.toml` works.
/// `view`/`report` keep using the dir-only variant.
pub(crate) fn resolve_target_spec_allow_file(spec: &str, nav: &Navigator) -> Result<PathBuf> {
    resolve_target_spec_inner(spec, nav, true)
}

fn resolve_target_spec_inner(spec: &str, nav: &Navigator, allow_file: bool) -> Result<PathBuf> {
    let expanded = crate::utils::paths::expand_path_str(spec);
    let spec = expanded.as_str();
    let name = spec.strip_prefix('@').unwrap_or(spec);

    if spec.starts_with('@') {
        if let Some(p) = TeleportManager::resolve_subpath(spec) {
            if allow_file || p.is_dir() || !p.exists() {
                return Ok(p);
            }
            print_error(&t!("cmd.target.not_dir", strip_unc_prefix(&p)));
            bail!(t!("cmd.target.not_dir", strip_unc_prefix(&p)));
        }
        // Report the savepoint part (before any `/sub`) for a clean error.
        let list_name = name.split('/').next().unwrap_or(name);
        print_error(&t!("cmd.target.tp_not_found", list_name));
        bail!(t!("cmd.target.tp_not_found", list_name));
    }

    let p = Path::new(spec);
    let full = if p.is_absolute() {
        p.to_path_buf()
    } else {
        nav.current_path().join(p)
    };

    if full.exists() {
        if full.is_dir() {
            return Ok(full);
        }
        if allow_file && full.is_file() {
            return Ok(full);
        }
        print_error(&t!("cmd.target.not_dir", strip_unc_prefix(&full)));
        bail!(t!("cmd.target.not_dir", strip_unc_prefix(&full)));
    }

    if let Some(tp) = TeleportManager::get_path(name) {
        if allow_file || tp.is_dir() || !tp.exists() {
            return Ok(tp);
        }
        print_error(&t!("cmd.target.not_dir", strip_unc_prefix(&tp)));
        bail!(t!("cmd.target.not_dir", strip_unc_prefix(&tp)));
    }

    print_error(&t!("cmd.target.not_found", spec));
    bail!(t!("cmd.target.not_found", spec))
}

/// Parse `size`/`view` args: extract an optional target path and return the
/// remaining flag tokens for the caller's existing parser. On failure a
/// localized error has already been printed, so callers just stop.
pub(crate) fn parse_target_arg(args: &str, nav: &Navigator) -> Result<TargetArg> {
    parse_target_arg_inner(args, nav, false)
}

/// Same as [`parse_target_arg`] but the target may be a file or directory.
/// Used by the `size` command so `size <file>` works.
pub(crate) fn parse_target_arg_allow_file(args: &str, nav: &Navigator) -> Result<TargetArg> {
    parse_target_arg_inner(args, nav, true)
}

fn parse_target_arg_inner(args: &str, nav: &Navigator, allow_file: bool) -> Result<TargetArg> {
    let (spec, rest) = extract_target_spec(
        args,
        &[
            "-d", "--depth", "--head", "--tail", "--sort", "--betw", "--trim",
        ],
    );
    let path = match spec {
        Some(s) => Some(if allow_file {
            resolve_target_spec_allow_file(&s, nav)?
        } else {
            resolve_target_spec(&s, nav)?
        }),
        None => None,
    };
    Ok(TargetArg { path, rest })
}

/// Resolve one file operand for `cp`/`mv` (both src and dst).
/// `@name[/sub...]` means a teleport savepoint (longest-prefix match) with
/// an optional subpath joined onto its root; unknown → localized error.
/// Anything else is an absolute path or relative to the shell's directory.
/// Unlike `resolve_target_spec` there is no directory gate and no
/// bare-name fallback — callers validate existence/type themselves.
pub(crate) fn resolve_file_operand(spec: &str, nav: &Navigator) -> Result<PathBuf> {
    let expanded = crate::utils::paths::expand_path_str(spec);
    let spec = expanded.as_str();
    if let Some(name) = spec.strip_prefix('@') {
        if name.is_empty() {
            print_error(&t!("cmd.target.tp_not_found", spec));
            bail!(t!("cmd.target.tp_not_found", spec));
        }
        if let Some(p) = TeleportManager::resolve_subpath(spec) {
            return Ok(p);
        }
        // Report the savepoint part (before any `/sub`) for a clean error.
        let list_name = name.split('/').next().unwrap_or(name);
        print_error(&t!("cmd.target.tp_not_found", list_name));
        bail!(t!("cmd.target.tp_not_found", list_name));
    }
    let p = Path::new(spec);
    Ok(if p.is_absolute() {
        p.to_path_buf()
    } else {
        nav.current_path().join(p)
    })
}

// ============================================================================
// Helper functions (gosc, show_tree, file menus, spinner, system command)
// ============================================================================

/// Set when a command (`clear`) already redrew the navigation view, so the
/// shell skips the file-watcher re-render that runs after every command.
static WATCH_REFRESH_SUPPRESSED: AtomicBool = AtomicBool::new(false);

/// Mark the current command as having drawn its own view; the shell will not
/// print a watcher change box / refresh the tree after it.
pub(crate) fn suppress_watch_refresh() {
    WATCH_REFRESH_SUPPRESSED.store(true, Ordering::SeqCst);
}

/// Read and clear the suppression flag. Called once per command line.
pub(crate) fn take_watch_refresh_suppressed() -> bool {
    WATCH_REFRESH_SUPPRESSED.swap(false, Ordering::SeqCst)
}

/// Directory tree and display path used by the automatic navigation view.
/// Shared by the shell and `serve theme` so the browser preview is the same
/// tree the terminal would print.
#[derive(Debug, Clone)]
pub(crate) struct NavViewSnapshot {
    pub path: String,
    pub tree: String,
}

/// Build the automatic navigation view without printing it.
///
/// Depth is always 1. Files are included only when `config file_view` is ON;
/// sizes are annotated per `config size file|dir|all`. Any automatic sizing
/// uses `--care` semantics so ignored entries are measured in full, and when
/// sizes are shown entries inside each group are ordered largest first.
pub(crate) fn nav_view_snapshot(target: &Path) -> Option<NavViewSnapshot> {
    nav_view_snapshot_inner(target, false)
}

/// Like [`nav_view_snapshot`], but always includes files alongside
/// directories. Used by `serve theme` so its shell preview never hides
/// files just because `config file` is off.
pub(crate) fn nav_view_snapshot_all(target: &Path) -> Option<NavViewSnapshot> {
    nav_view_snapshot_inner(target, true)
}

/// Add git status letters and git-ignore flags to a rendered tree.
///
/// The ignored query is a separate cached git process, so it is only run when
/// git integration is on and the directory is actually inside a work tree.
fn annotate_git_entries(tree: &mut crate::explorer::TreeNode, target: &Path) {
    let timing = crate::explorer::tree_timing_enabled();
    let t_call = Instant::now();
    let integration = Config::global_get_git_integration_enabled();
    let t_repo = Instant::now();
    let in_repo = integration && crate::utils::git::is_repo(target);
    let repo_elapsed = t_repo.elapsed();
    if !in_repo {
        if timing {
            eprintln!(
                "[tree-timing] git annotate skipped integration={} repo_check={:?} total={:?}",
                integration,
                repo_elapsed,
                t_call.elapsed()
            );
        }
        return;
    }
    // `git status` (dirty letters) and `git ls-files` (ignore markers) are
    // separate subprocesses and dominate the first tree render in a large
    // work tree; run them together instead of one after the other.
    let (status, status_elapsed, ignored, ignored_elapsed) = std::thread::scope(|scope| {
        let ignored = scope.spawn(|| {
            let t = Instant::now();
            let paths = crate::utils::git::ignored_paths(target);
            (paths, t.elapsed())
        });
        let t = Instant::now();
        let status = crate::utils::git::status_map(target);
        let status_elapsed = t.elapsed();
        let (ignored, ignored_elapsed) = ignored.join().unwrap_or_default();
        (status, status_elapsed, ignored, ignored_elapsed)
    });
    let t_apply = Instant::now();
    if !status.is_empty() {
        crate::explorer::annotate_git_status(tree, &status);
    }
    if !ignored.is_empty() {
        crate::explorer::annotate_git_ignored(tree, &ignored);
    }
    if timing {
        eprintln!(
            "[tree-timing] git annotate repo_check={:?} status={:?} ignored={:?} apply={:?} total={:?} status_entries={} ignored_entries={}",
            repo_elapsed,
            status_elapsed,
            ignored_elapsed,
            t_apply.elapsed(),
            t_call.elapsed(),
            status.len(),
            ignored.len()
        );
    }
}

/// Warm the tree and git caches in the background while the user is at the
/// prompt, so the first `v`/`view` finds a cached tree instead of walking the
/// directory and running both git queries.
///
/// Matches `v` (`view -d 1` with files): depth 1, files included. At most one
/// warm thread runs at a time, and the same directory is skipped if it was
/// warmed within the git cache TTL. Best effort: all failures are ignored.
pub(crate) fn warm_prompt_caches(target: &Path) {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;
    use std::time::{Duration, Instant as StdInstant};

    const MIN_INTERVAL: Duration = Duration::from_secs(2);
    static IN_FLIGHT: AtomicBool = AtomicBool::new(false);
    static LAST: Mutex<Option<(PathBuf, StdInstant)>> = Mutex::new(None);

    if IN_FLIGHT.swap(true, Ordering::AcqRel) {
        return;
    }
    if let Ok(last) = LAST.lock() {
        if let Some((path, at)) = last.as_ref() {
            if path == target && at.elapsed() < MIN_INTERVAL {
                IN_FLIGHT.store(false, Ordering::Release);
                return;
            }
        }
    }

    let target = target.to_path_buf();
    let spawned = std::thread::Builder::new()
        .name("ntc-warm-cache".to_string())
        .spawn(move || {
            let timing = crate::explorer::tree_timing_enabled();
            let start = StdInstant::now();
            // Both git queries are TTL-cached; this only seeds them.
            if Config::global_get_git_integration_enabled() && crate::utils::git::is_repo(&target) {
                crate::utils::git::status_map(&target);
                crate::utils::git::ignored_paths(&target);
            }
            let root = target.to_string_lossy().to_string();
            let tree_fresh = crate::explorer::tree_cache_is_fresh(&root, 1, true);
            if !tree_fresh {
                let _ = generate_tree(&root, Some(1), true, None);
            }
            if timing {
                eprintln!(
                    "[tree-timing] warm target={} tree={} total={:?}",
                    target.display(),
                    if tree_fresh { "hit" } else { "miss" },
                    start.elapsed()
                );
            }
            if let Ok(mut last) = LAST.lock() {
                *last = Some((target, StdInstant::now()));
            }
            IN_FLIGHT.store(false, Ordering::Release);
        })
        .is_ok();
    if !spawned {
        IN_FLIGHT.store(false, Ordering::Release);
    }
}

fn nav_view_snapshot_inner(target: &Path, force_files: bool) -> Option<NavViewSnapshot> {
    let (dir_view, file_view, show_filesize, show_dirsize) = {
        let cfg = Config::read_global();
        (
            cfg.dir_view_enabled,
            cfg.file_view_enabled,
            cfg.auto_size_files,
            cfg.auto_size_dirs,
        )
    };
    // Both views off: the shell hides the banner, hint and tree entirely.
    let file_view = force_files || file_view;
    let entry_filter = if force_files {
        crate::explorer::TreeEntryFilter::All
    } else {
        match (dir_view, file_view) {
            (true, true) => crate::explorer::TreeEntryFilter::All,
            (true, false) => crate::explorer::TreeEntryFilter::DirsOnly,
            (false, true) => crate::explorer::TreeEntryFilter::FilesOnly,
            (false, false) => return None,
        }
    };
    let opts = TreeViewOpts {
        sort_dirs_by_size: show_dirsize,
        sort_files_by_size: show_filesize,
        entry_filter,
        ..TreeViewOpts::default()
    };

    let mut tree = generate_tree(&target.to_string_lossy(), Some(1), file_view, None);
    annotate_git_entries(&mut tree, target);
    let need_sizes = show_filesize || show_dirsize;
    if need_sizes {
        crate::explorer::compute_tree_sizes(&mut tree, None, true);
    }
    if opts.entry_filter != crate::explorer::TreeEntryFilter::All {
        crate::explorer::prune_tree_by_entry_filter(&mut tree, opts.entry_filter);
    }
    if opts.sort_dirs_by_size || opts.sort_files_by_size {
        crate::explorer::sort_tree_by_size_groups(
            &mut tree,
            opts.sort_dirs_by_size,
            opts.sort_files_by_size,
        );
    }
    let tree = if show_filesize || show_dirsize {
        format_tree_with_sizes(&tree, "", true, show_filesize, show_dirsize, true, None)
    } else {
        format_tree(&tree, "", true)
    };

    Some(NavViewSnapshot {
        path: strip_unc_prefix(target).to_string(),
        tree,
    })
}

/// Whether the startup welcome box and version banner should be printed.
/// HP suppresses it; disabling both views already hid it before HP existed.
pub(crate) fn show_startup_header() -> bool {
    startup_header_enabled(crate::utils::performance::high_performance())
}

fn startup_header_enabled(high_performance: bool) -> bool {
    let views_enabled =
        Config::global_get_dir_view_enabled() || Config::global_get_file_view_enabled();
    views_enabled && !high_performance
}

/// Print the destination path for a one-shot navigation command
/// (`ntc tp`, `ntc gos`, `ntc gosc`). Returns `true` when the path was
/// printed, so the caller can skip the interactive success message and tree.
/// `cd "$(ntc tp work)"` then works from any shell.
pub(crate) fn print_one_shot_path(nav: &Navigator) -> bool {
    if crate::shell::entry::in_interactive_shell() {
        return false;
    }
    println!("{}", nav.display_path());
    true
}

/// Render the automatic navigation tree for the current directory.
pub(crate) fn show_nav_view(nav: &Navigator) {
    let Some(view) = nav_view_snapshot(nav.current_path()) else {
        return;
    };
    println!();
    print_separator("Current Directory");
    {
        let theme = crate::utils::theme::ThemeManager::current();
        let c = theme.shell.prompt_path.clone();
        drop(theme);
        println!("Path: {}", c.paint_ansi(&view.path));
    }
    println!();

    let theme = crate::utils::theme::ThemeManager::current();
    let c_ignored = theme.shell.tree_ignored.clone();
    let c_dir = theme.shell.tree_dir.clone();
    let c_branch = theme.shell.tree_branch.clone();
    drop(theme);
    for line in view.tree.lines() {
        match tree_line_kind(line) {
            TreeLineKind::Ignored => println!("{}", c_ignored.paint_ansi(line)),
            TreeLineKind::Directory => println!("{}", c_dir.paint_ansi_bold(line)),
            TreeLineKind::Branch => println!("{}", c_branch.paint_ansi(line)),
            TreeLineKind::Normal => println!("{}", line),
        }
    }
}

pub(crate) fn show_tree(
    nav: &Navigator,
    max_depth_override: Option<usize>,
    show_progress: bool,
    include_files: bool,
    show_filesize: bool,
    show_dirsize: bool,
    copy_to_clipboard: bool,
    care_sizes: bool,
) {
    show_tree_at(
        nav.current_path(),
        max_depth_override,
        show_progress,
        include_files,
        show_filesize,
        show_dirsize,
        copy_to_clipboard,
        care_sizes,
        None,
    );
}

/// Same as `show_tree` but renders the tree for `target` instead of the
/// navigator's current directory. When `ext_filter` is `Some`, only files
/// matching those extensions are shown (empty dirs pruned) and directory
/// sizes become the sum of the kept descendants. Returns the number of
/// matched files (0 when no filter is active).
pub(crate) fn show_tree_at(
    target: &Path,
    max_depth_override: Option<usize>,
    show_progress: bool,
    include_files: bool,
    show_filesize: bool,
    show_dirsize: bool,
    copy_to_clipboard: bool,
    care_sizes: bool,
    ext_filter: Option<&[String]>,
) -> usize {
    show_tree_at_ex(
        target,
        max_depth_override,
        show_progress,
        include_files,
        show_filesize,
        show_dirsize,
        copy_to_clipboard,
        care_sizes,
        ext_filter,
        &TreeViewOpts::default(),
    )
}

/// Extra `view` display options: minimum-size filters, sorting,
/// head/tail line limits.
#[derive(Debug, Clone, Default)]
pub(crate) struct TreeViewOpts {
    /// Hide files below this size (shows filesizes too).
    pub file_min: Option<u64>,
    /// Hide directories below this total size (shows dirsizes too).
    pub dir_min: Option<u64>,
    /// Re-sort children (default build is already name-ordered).
    pub sort: Option<crate::explorer::TreeSortKey>,
    /// Keep first N tree lines (`--head` wins over `--tail`).
    pub head: Option<usize>,
    /// Keep last N tree lines.
    pub tail: Option<usize>,
    /// Keep only files or only directories (exact-node pruning).
    pub entry_filter: crate::explorer::TreeEntryFilter,
    /// Re-sort directories within their display group by size, largest
    /// first. Used by the automatic navigation tree when `config size dir`
    /// is ON.
    pub sort_dirs_by_size: bool,
    /// Re-sort files within their display group by size, largest first.
    /// Used by the automatic navigation tree when `config size file` is ON.
    pub sort_files_by_size: bool,
    /// Hide entries matching the view ignore flags before sizing and
    /// filtering, so ignored files never count toward a directory's size.
    pub ignore: crate::explorer::IgnoreRules,
}

/// Extended tree render honoring [`TreeViewOpts`]: size thresholds prune
/// small files/dirs (emptied dirs vanish, root kept), sorting applies
/// after pruning, head/tail slices the rendered tree lines before the
/// clipboard copy so `-c` matches the display.
pub(crate) fn show_tree_at_ex(
    target: &Path,
    max_depth_override: Option<usize>,
    show_progress: bool,
    include_files: bool,
    show_filesize: bool,
    show_dirsize: bool,
    copy_to_clipboard: bool,
    care_sizes: bool,
    ext_filter: Option<&[String]>,
    opts: &TreeViewOpts,
) -> usize {
    let timing = crate::explorer::tree_timing_enabled();
    let t_call = Instant::now();
    println!();
    print_separator("Current Directory");
    {
        let path_str = strip_unc_prefix(target).to_string();
        let theme = crate::utils::theme::ThemeManager::current();
        let c = theme.shell.prompt_path.clone();
        drop(theme);
        println!("Path: {}", c.paint_ansi(&path_str));
    }
    println!();

    let mut tree = if show_progress {
        run_with_spinner(&t!("helpers.building_tree"), || {
            generate_tree(
                &target.to_string_lossy(),
                max_depth_override,
                include_files,
                None,
            )
        })
    } else {
        generate_tree(
            &target.to_string_lossy(),
            max_depth_override,
            include_files,
            None,
        )
    };

    // Ignored entries are gone before extension filtering and sizing, so
    // neither can count (or size) a file the user asked to hide.
    crate::explorer::prune_tree_by_ignores(&mut tree, &opts.ignore);

    let matched = match ext_filter {
        Some(exts) if !exts.is_empty() => crate::explorer::prune_tree_by_exts(&mut tree, exts),
        _ => 0,
    };
    let filtered = matches!(ext_filter, Some(exts) if !exts.is_empty());

    let thresholds = opts.file_min.is_some() || opts.dir_min.is_some();
    let need_sizes = show_filesize
        || show_dirsize
        || thresholds
        || opts.sort == Some(crate::explorer::TreeSortKey::Size);
    let show_any_size = show_filesize || show_dirsize;
    // Annotate entries with git status symbols and git-ignored markers.
    annotate_git_entries(&mut tree, target);
    if need_sizes {
        if filtered {
            // Filtered view: directory sizes are the sum of kept files,
            // not the on-disk totals (which include filtered-out files).
            if show_progress {
                run_with_spinner(&t!("helpers.calculating_sizes"), || {
                    crate::explorer::compute_filtered_sizes(&mut tree);
                });
            } else {
                crate::explorer::compute_filtered_sizes(&mut tree);
            }
        } else if show_progress {
            run_with_spinner(&t!("helpers.calculating_sizes"), || {
                crate::explorer::compute_tree_sizes(&mut tree, None, care_sizes);
            });
        } else {
            crate::explorer::compute_tree_sizes(&mut tree, None, care_sizes);
        }
    }
    if thresholds {
        crate::explorer::prune_tree_by_min_size(&mut tree, opts.file_min, opts.dir_min);
    }
    if opts.entry_filter != crate::explorer::TreeEntryFilter::All {
        crate::explorer::prune_tree_by_entry_filter(&mut tree, opts.entry_filter);
    }
    if opts.sort_dirs_by_size || opts.sort_files_by_size {
        crate::explorer::sort_tree_by_size_groups(
            &mut tree,
            opts.sort_dirs_by_size,
            opts.sort_files_by_size,
        );
    }
    if let Some(key) = opts.sort {
        crate::explorer::sort_tree_by_key(&mut tree, key);
    }
    let mut tree_str = if show_any_size {
        format_tree_with_sizes(
            &tree,
            "",
            true,
            show_filesize,
            show_dirsize,
            care_sizes,
            None,
        )
    } else {
        format_tree(&tree, "", true)
    };
    // Head wins when both are given.
    if let Some(n) = opts.head.or(opts.tail) {
        let from_tail = opts.head.is_none();
        let lines: Vec<&str> = tree_str.lines().collect();
        let kept: Vec<&str> = if from_tail {
            let skip = lines.len().saturating_sub(n);
            lines.into_iter().skip(skip).collect()
        } else {
            lines.into_iter().take(n).collect()
        };
        tree_str = if kept.is_empty() {
            String::new()
        } else {
            let mut s = kept.join("\n");
            s.push('\n');
            s
        };
    }

    if copy_to_clipboard {
        let _ = crate::output::copy_to_clipboard(&tree_str, "Tree");
    }

    // Single code path for every OS (Linux/Win/macOS/Termux): raw-ANSI
    // paints byte-identical colors when `setc ON`, plain when OFF.
    // Previously the Android branch printed plain lines (always white).
    {
        let theme = crate::utils::theme::ThemeManager::current();
        let c_ignored = theme.shell.tree_ignored.clone();
        let c_dir = theme.shell.tree_dir.clone();
        let c_branch = theme.shell.tree_branch.clone();
        drop(theme);
        for line in tree_str.lines() {
            match tree_line_kind(line) {
                TreeLineKind::Ignored => println!("{}", c_ignored.paint_ansi(line)),
                TreeLineKind::Directory => println!("{}", c_dir.paint_ansi(line)),
                TreeLineKind::Branch => println!("{}", c_branch.paint_ansi(line)),
                TreeLineKind::Normal => println!("{}", line),
            }
        }
    }

    if timing {
        eprintln!(
            "[tree-timing] show_tree_at_ex lines={} total={:?}",
            tree_str.lines().count(),
            t_call.elapsed()
        );
    }

    matched
}

pub(super) fn gosc_loop(nav: &mut Navigator) -> Result<()> {
    use crate::utils::theme::{ShellRole, ThemeManager};
    let a = |s: &str| crate::utils::terminal::asciify(s);
    let theme = ThemeManager::current();
    let c_border = theme.shell.role(ShellRole::TableBorder);
    let c_key = theme.shell.role(ShellRole::PromptBracket);
    let c_heading = theme.shell.role(ShellRole::HelpHeader);
    let c_dir = theme.shell.role(ShellRole::TreeDir);
    let c_number = theme.shell.role(ShellRole::TreeSize);
    let c_muted = theme.shell.role(ShellRole::Muted);
    let c_sep = theme.shell.role(ShellRole::Separator);
    let c_error = theme.shell.role(ShellRole::Error);
    let c_success = theme.shell.role(ShellRole::Success);
    drop(theme);
    let border = c_border.paint_ansi("══════════════════════════════════════════════════");
    let thin = c_border.paint_ansi("──────────────────────────────────────────────────");
    let key = |s: &str| c_key.paint_ansi(s);
    let title = c_heading.paint_ansi_bold(&format!("{:^50}", t!("gosc.panel.title")));
    let dir_style = |s: &str| c_dir.paint_ansi(s);
    let number_style = |s: &str| c_number.paint_ansi(s);
    let dim = |s: &str| c_muted.paint_ansi(s);
    let outline = c_sep.paint_ansi(&t!("gosc.output_zone"));
    let outline_end = c_sep.paint_ansi(&t!("gosc.output_zone_end"));
    let error_style = |s: &str| c_error.paint_ansi(s);
    let success_style = |s: &str| c_success.paint_ansi(s);

    let interactive = crate::shell::entry::in_interactive_shell();
    loop {
        let dirs = nav.list_subdirs()?;
        if interactive {
            crate::navigator::clear_screen();
            show_nav_view(nav);
        }

        println!();
        println!("{}", a(&format!("╔{}╗", border)));
        println!("{}", a(&format!("║{}║", title)));
        println!("{}", a(&format!("╠{}╣", border)));
        println!("║ {} {}", key("-1"), t!("gosc.panel.back_1"));
        println!("║ {} {}", key("-2"), t!("gosc.panel.back_2"));
        println!("║ {} {}", key("-n"), t!("gosc.panel.back_n"));
        println!("║ {} {}", key("v"), t!("gosc.panel.view_care"));
        println!("║ {} {}", key("s"), t!("gosc.panel.size_care"));
        println!("║ {} {}", key("vs"), t!("gosc.panel.view_size_care"));
        println!("║ {} {}", error_style("0"), t!("gosc.panel.exit"));
        println!("{}", a(&format!("╠{}╣", thin)));

        if dirs.is_empty() {
            println!("║ {}", dim(&t!("gosc.panel.empty")));
        } else {
            for (i, name) in &dirs {
                println!("║ {}. {}", number_style(&i.to_string()), dir_style(name));
            }
        }

        println!("{}", a(&format!("╚{}╝", thin)));
        println!();
        let prompt = format!("{} ", t!("gosc.prompt"));
        let labels: Vec<String> = dirs.iter().map(|(_, name)| name.clone()).collect();
        let Some(line) = crate::utils::interactive::read_number_with_hint(
            &prompt,
            |text: &str| success_style(text),
            &labels,
        )?
        else {
            return Ok(());
        };
        let input = line.trim();

        if input.is_empty() {
            continue;
        }

        if input == "0" {
            println!("{}", t!("gosc.exiting").dimmed());
            break Ok(());
        }

        match input {
            "s" => {
                println!();
                println!("{}", outline);
                let total = run_with_spinner(&t!("gosc.calculating_size"), || {
                    calculate_total_size(nav.current_path())
                });
                let bytes_str = format!("{}", total);
                let human_str = human_readable_size(total);
                let w = bytes_str.len().max(human_str.len()) + 18;
                let v = c_border.paint_ansi(&a("│"));
                let h = c_border.paint_ansi(&a("─"));
                println!("{}{}{}", a("┌"), h.repeat(w), a("┐"));
                let size_title = format!("{:^w$}", t!("gosc.size_title"), w = w);
                println!("{}{}{}", v, c_heading.paint_ansi_bold(&size_title), v);
                println!("{}{}{}", a("├"), h.repeat(w), a("┤"));
                println!(
                    "{} {} {:<pad$} {}",
                    v,
                    t!("gosc.size_bytes"),
                    number_style(&bytes_str),
                    v,
                    pad = w - 9
                );
                println!(
                    "{} {} {:<pad$} {}",
                    v,
                    t!("gosc.size_human"),
                    c_success.paint_ansi_bold(&human_str),
                    v,
                    pad = w - 9
                );
                println!("{}{}{}", a("└"), h.repeat(w), a("┘"));
                println!("{}", outline_end);
                println!();
                print!("{} ", dim(&t!("gosc.press_enter")));
                let mut dummy = String::new();
                std::io::stdin().read_line(&mut dummy)?;
                continue;
            }
            "v" => {
                println!();
                println!("{}", outline);
                show_tree(nav, Some(1), false, true, false, false, false, true);
                println!("{}", outline_end);
                println!();
                print!("{} ", dim(&t!("gosc.press_enter")));
                let mut dummy = String::new();
                std::io::stdin().read_line(&mut dummy)?;
                continue;
            }
            "vs" => {
                println!();
                println!("{}", outline);
                show_tree(nav, Some(1), false, true, true, true, false, true);
                println!("{}", outline_end);
                println!();
                print!("{} ", dim(&t!("gosc.press_enter")));
                let mut dummy = String::new();
                std::io::stdin().read_line(&mut dummy)?;
                continue;
            }
            _ => {}
        }

        if let Some(back_str) = input.strip_prefix('-') {
            match back_str.parse::<usize>() {
                Ok(n) if n > 0 => {
                    for _ in 0..n {
                        let _ = nav.go_back();
                    }
                }
                Err(_) => {
                    print_error(&t!("helpers.invalid_back_count", back_str));
                }
                Ok(_) => {}
            }
            continue;
        }

        match input.parse::<usize>() {
            Ok(num) => {
                if let Some((_, name)) = dirs.iter().find(|(i, _)| *i == num) {
                    let new_path = nav.current_path().join(name);
                    let _ = nav.go_to(&new_path);
                } else {
                    print_error(&t!("helpers.invalid_num", num));
                }
            }
            Err(_) => {
                print_error(&t!("helpers.invalid_input", input));
            }
        }
    }
}

/// Run a closure with an animated spinner in a background thread.
/// The spinner is cleared when `f` returns.
pub(super) fn run_with_spinner<F, T>(msg: &str, f: F) -> T
where
    F: FnOnce() -> T,
{
    let done = Arc::new(AtomicBool::new(false));
    let done_clone = done.clone();
    let msg = msg.to_string();

    let msg_clone = msg.clone();
    let handle = thread::spawn(move || {
        let frames = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        let mut i = 0;
        while !done_clone.load(Ordering::Relaxed) {
            let frame = crate::utils::terminal::asciify(frames[i]);
            print!("\r{} {} ", frame, msg_clone);
            let _ = io::stdout().flush();
            thread::sleep(Duration::from_millis(80));
            i = (i + 1) % frames.len();
        }
    });

    let result = f();

    done.store(true, Ordering::Relaxed);
    let _ = handle.join();
    // Clear spinner line with spaces then go back to start
    let clear_len = msg.len() + 4; // spinner char + space + msg + space
    print!("\r{:1$}\r", "", clear_len);
    let _ = io::stdout().flush();

    result
}

// ============================================================================
// Export/Import helpers for ral and igcare
// ============================================================================

fn export_path(name: &str, ext: &str) -> std::path::PathBuf {
    let out = Config::global_get_output_path();
    out.join(format!("{}.{}", name, ext))
}

/// Parse one answer of the interactive `--select` pickers into 1-based
/// indices. Several indices may be given at once, separated by spaces and/or
/// commas (`1 3 5 8 9`, `1,3,5`). Returns the first token that is neither a
/// number nor inside `1..=total` so the caller can report it.
fn parse_selection_indices(input: &str, total: usize) -> std::result::Result<Vec<usize>, String> {
    let mut picked = Vec::new();
    for token in input.split(|c: char| c.is_whitespace() || c == ',') {
        if token.is_empty() {
            continue;
        }
        match token.parse::<usize>() {
            Ok(n) if n >= 1 && n <= total => picked.push(n),
            _ => return Err(token.to_string()),
        }
    }
    Ok(picked)
}

/// Report a rejected `--select` answer: a number outside the list gets the
/// range message, anything else the generic invalid-input one.
fn report_bad_selection(token: &str, total: usize) {
    match token.parse::<usize>() {
        Ok(num) => print_error(&t!("helpers.invalid_num_range", num, total)),
        Err(_) => print_error(&t!("helpers.invalid_input", token)),
    }
}

pub(crate) fn ral_export_all(name: &str) -> Result<()> {
    let aliases = Config::get_run_aliases_merged();
    if aliases.is_empty() {
        print_warning(&t!("helpers.no_ral_to_export"));
        return Ok(());
    }
    let path = export_path(name, "ntc.ral");
    let lists = Config::get_run_hint_lists_merged();
    write_ral_file(&path, &aliases, &lists, None)?;
    Ok(())
}

pub(crate) fn ral_export_select(nav: &mut Navigator, name: &str) -> Result<()> {
    let aliases = Config::get_run_aliases_merged();
    if aliases.is_empty() {
        print_warning(&t!("helpers.no_ral_to_export"));
        return Ok(());
    }

    let mut sorted: Vec<(&String, &String)> = aliases.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));

    let mut selected: std::collections::HashSet<usize> = std::collections::HashSet::new();

    loop {
        crate::navigator::clear_screen();
        show_tree(nav, Some(1), false, false, false, false, false, false);

        println!();
        println!(
            "{}",
            crate::utils::terminal::asciify("╔══════════════════════════════════════════════════╗")
        );
        println!(
            "{}",
            crate::utils::terminal::asciify(&format!(
                "║{:^50}║",
                t!("ral_export.title").cyan().bold()
            ))
        );
        println!(
            "{}",
            crate::utils::terminal::asciify("╠══════════════════════════════════════════════════╣")
        );
        println!("║ {} {}     ", "<n>".yellow(), t!("ral_export.select"));
        println!(
            "║ {} {}                    ",
            "a".yellow(),
            t!("ral_export.all")
        );
        println!(
            "║ {} {} ({})           ",
            "0".red(),
            t!("ral_export.finish"),
            if selected.is_empty() {
                t!("ral_export.cancel").red()
            } else {
                format!("{} {}", selected.len(), t!("ral_export.selected")).green()
            }
        );
        println!(
            "{}",
            crate::utils::terminal::asciify("╠──────────────────────────────────────────────────╣")
        );

        for (i, (aname, cmd)) in sorted.iter().enumerate() {
            let idx = i + 1;
            let mark = if selected.contains(&idx) {
                format!(" {}", t!("ral_export.selected_mark"))
                    .green()
                    .to_string()
            } else {
                String::new()
            };
            println!(
                "║ {}. {} -> {}{}",
                idx.to_string().yellow(),
                aname.blue(),
                cmd.dimmed(),
                mark
            );
        }

        println!(
            "{}",
            crate::utils::terminal::asciify("╚══════════════════════════════════════════════════╝")
        );
        println!();
        print!("{} ", t!("ral_export.prompt").green().bold());

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        let input = input.trim().to_lowercase();

        if input.is_empty() {
            continue;
        }

        if input == "0" {
            if selected.is_empty() {
                println!("{}", t!("ral_export.export_cancelled").dimmed());
                return Ok(());
            }
            // Export selected aliases + the hint lists they reference
            let mut map: std::collections::HashMap<String, String> =
                std::collections::HashMap::new();
            let mut sel_indices: Vec<usize> = selected.iter().cloned().collect();
            sel_indices.sort();
            for idx in sel_indices {
                let (aname, cmd) = sorted[idx - 1];
                map.insert(aname.clone(), cmd.clone());
            }
            let path = export_path(name, "ntc.ral");
            write_ral_file(&path, &map, &referenced_hint_lists(&map), Some(map.len()))?;
            return Ok(());
        }

        if input == "a" {
            let path = export_path(name, "ntc.ral");
            let lists = Config::get_run_hint_lists_merged();
            write_ral_file(&path, &aliases, &lists, None)?;
            return Ok(());
        }

        match parse_selection_indices(&input, sorted.len()) {
            Ok(picked) => {
                for num in picked {
                    if selected.contains(&num) {
                        selected.remove(&num);
                    } else {
                        selected.insert(num);
                    }
                }
            }
            Err(token) => report_bad_selection(&token, sorted.len()),
        }
    }
}

/// Named hint lists referenced by `aliases`' hint specs (for selective
/// export). Specs are read merged (global overlaid by local).
fn referenced_hint_lists(
    aliases: &std::collections::HashMap<String, String>,
) -> std::collections::HashMap<String, Vec<String>> {
    use crate::shell::alias::spec_referenced_lists;
    let specs = Config::get_run_alias_hints_merged();
    let mut names: Vec<String> = Vec::new();
    for alias in aliases.keys() {
        if let Some(spec) = specs.get(alias) {
            for n in spec_referenced_lists(spec) {
                if !names.contains(&n) {
                    names.push(n);
                }
            }
        }
    }
    Config::get_run_hint_lists_merged()
        .into_iter()
        .filter(|(n, _)| names.contains(n))
        .collect()
}

fn write_ral_file(
    path: &std::path::Path,
    aliases: &std::collections::HashMap<String, String>,
    hint_lists: &std::collections::HashMap<String, Vec<String>>,
    count: Option<usize>,
) -> Result<()> {
    let mut content = String::from("# ntc run aliases export\n");
    content.push_str("# Import with: ral import <file>\n\n");
    content.push_str("[run_aliases]\n");

    let mut sorted: Vec<(&String, &String)> = aliases.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    for (name, cmd) in &sorted {
        content.push_str(&format!("{} = {:?}\n", name, cmd));
    }

    // Completion hint/select specs (`#param --hint-*` / `#param --select-*`), one section for the file.
    let hints = Config::get_run_alias_hints_merged();
    let mut hsorted: Vec<(&String, &String)> = hints
        .iter()
        .filter(|(name, _)| aliases.contains_key(*name))
        .collect();
    hsorted.sort_by(|a, b| a.0.cmp(b.0));
    if !hsorted.is_empty() {
        content.push_str("\n[run_alias_hints]\n");
        for (name, spec) in &hsorted {
            content.push_str(&format!("{} = {:?}\n", name, spec));
        }
    }

    // Named hint value lists (`ral hintn`), one section for the file.
    let mut lsorted: Vec<(&String, &Vec<String>)> = hint_lists.iter().collect();
    lsorted.sort_by(|a, b| a.0.cmp(b.0));
    if !lsorted.is_empty() {
        content.push_str("\n[run_hint_lists]\n");
        for (name, values) in &lsorted {
            content.push_str(&format!("{} = {:?}\n", name, values));
        }
    }

    std::fs::write(path, &content)?;

    if let Some(cnt) = count {
        print_success(&t!("helpers.exported_count", cnt, path.display()));
    } else {
        print_success(&t!("helpers.exported_all", sorted.len(), path.display()));
    }
    Ok(())
}

pub(crate) fn ral_import(path_str: &str, scope: ConfigScope) -> Result<()> {
    let path = std::path::Path::new(path_str);
    if !path.exists() {
        print_error(&t!("helpers.file_not_found", path.display()));
        return Ok(());
    }
    Config::import_run_aliases_from_file(path, scope)
        .map_err(|e| anyhow::anyhow!("Failed to import: {}", e))?;
    Config::reload_global();
    print_success(&t!("helpers.imported_ral", path.display()));
    Ok(())
}

pub(crate) fn igcare_export_all(name: &str) -> Result<()> {
    let path = export_path(name, "ntc.igcare");
    // Export combined (global + local) settings
    let combined = combined_igcare();
    write_igcare_file(&path, &combined)?;
    print_success(&t!("helpers.exported_igcare_all", path.display()));
    Ok(())
}

/// Effective (global + local) ignore/care sets, including the local "cared"
/// lists so an export round-trips the un-ignore overrides.
fn combined_igcare() -> CombinedIgcare {
    let eff = Config::effective_igcare();
    CombinedIgcare {
        ignored_directory_names: eff.ignored_directory_names,
        ignored_extensions: eff.ignored_extensions,
        extra_supported_extensions: eff.extra_supported_extensions,
        ignored_files: eff.ignored_files,
        extra_supported_files: eff.extra_supported_files,
        cared_directory_names: eff.cared_directory_names,
        cared_extensions: eff.cared_extensions,
        cared_files: eff.cared_files,
    }
}

struct CombinedIgcare {
    ignored_directory_names: HashSet<String>,
    ignored_extensions: HashSet<String>,
    extra_supported_extensions: HashSet<String>,
    ignored_files: HashSet<String>,
    extra_supported_files: HashSet<String>,
    cared_directory_names: HashSet<String>,
    cared_extensions: HashSet<String>,
    cared_files: HashSet<String>,
}

pub(crate) fn igcare_export_select(name: &str) -> Result<()> {
    // Use combined (global + local) settings for export
    let combined = combined_igcare();

    let category_labels = [
        t!("igcare_export.ignored_dirs"),
        t!("igcare_export.ignored_extensions"),
        t!("igcare_export.extra_supported_extensions"),
        t!("igcare_export.ignored_files"),
        t!("igcare_export.extra_supported_files"),
        t!("igcare_export.cared_dirs"),
        t!("igcare_export.cared_extensions"),
        t!("igcare_export.cared_files"),
    ];

    let category_fields: [&std::collections::HashSet<String>; 8] = [
        &combined.ignored_directory_names,
        &combined.ignored_extensions,
        &combined.extra_supported_extensions,
        &combined.ignored_files,
        &combined.extra_supported_files,
        &combined.cared_directory_names,
        &combined.cared_extensions,
        &combined.cared_files,
    ];

    let total = category_fields.len();
    let mut selected: std::collections::HashSet<usize> = std::collections::HashSet::new();

    loop {
        crate::navigator::clear_screen();

        println!();
        println!(
            "{}",
            crate::utils::terminal::asciify("╔══════════════════════════════════════════════════╗")
        );
        println!(
            "{}",
            crate::utils::terminal::asciify(&format!(
                "║{:^50}║",
                t!("igcare_export.title").cyan().bold()
            ))
        );
        println!(
            "{}",
            crate::utils::terminal::asciify("╠══════════════════════════════════════════════════╣")
        );
        println!("║ {} {}     ", "<n>".yellow(), t!("igcare_export.select"));
        println!(
            "║ {} {}                    ",
            "a".yellow(),
            t!("igcare_export.all")
        );
        println!(
            "║ {} {} ({})           ",
            "0".red(),
            t!("igcare_export.finish"),
            if selected.is_empty() {
                t!("igcare_export.cancel").red()
            } else {
                format!("{} {}", selected.len(), t!("igcare_export.selected")).green()
            }
        );
        println!(
            "{}",
            crate::utils::terminal::asciify("╠──────────────────────────────────────────────────╣")
        );

        for (i, label) in category_labels.iter().enumerate() {
            let idx = i + 1;
            let count = category_fields[i].len();
            let count_str = format!(" ({})", t!("igcare_export.items", count)).yellow();
            let mark = if selected.contains(&idx) {
                format!(" {}", t!("igcare_export.selected_mark"))
                    .green()
                    .to_string()
            } else {
                String::new()
            };
            println!(
                "║ {}. {}{}{}",
                idx.to_string().yellow(),
                label.cyan(),
                count_str,
                mark
            );
        }

        println!(
            "{}",
            crate::utils::terminal::asciify("╚══════════════════════════════════════════════════╝")
        );
        println!();
        print!("{} ", t!("igcare_export.prompt").green().bold());

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        let input = input.trim().to_lowercase();

        if input.is_empty() {
            continue;
        }

        if input == "0" {
            if selected.is_empty() {
                println!("{}", t!("helpers.export_cancelled").dimmed());
                return Ok(());
            }
            let mut sel: Vec<usize> = selected.iter().cloned().collect();
            sel.sort();
            let path = export_path(name, "ntc.igcare");
            write_igcare_file_selective(&path, &combined, &sel)?;
            print_success(&t!(
                "helpers.exported_categories",
                sel.len(),
                path.display()
            ));
            return Ok(());
        }

        if input == "a" {
            let path = export_path(name, "ntc.igcare");
            write_igcare_file(&path, &combined)?;
            print_success(&t!("helpers.exported_igcare_all", path.display()));
            return Ok(());
        }

        match parse_selection_indices(&input, total) {
            Ok(picked) => {
                for num in picked {
                    if selected.contains(&num) {
                        selected.remove(&num);
                    } else {
                        selected.insert(num);
                    }
                }
            }
            Err(token) => report_bad_selection(&token, total),
        }
    }
}

fn format_set(items: &std::collections::HashSet<String>) -> String {
    if items.is_empty() {
        return "[]".to_string();
    }
    let mut sorted: Vec<&String> = items.iter().collect();
    sorted.sort();
    let mut result = String::from("[\n");
    for item in sorted {
        result.push_str(&format!("    {:?},\n", item));
    }
    result.push(']');
    result
}

fn write_igcare_file(path: &std::path::Path, cfg: &CombinedIgcare) -> Result<()> {
    let mut content = String::from("# ntc ignore/care settings export\n");
    content.push_str("# Import with: igcare import <file>\n\n");
    content.push_str(&format!(
        "ignored_directory_names = {}\n\n",
        format_set(&cfg.ignored_directory_names)
    ));
    content.push_str(&format!(
        "ignored_extensions = {}\n\n",
        format_set(&cfg.ignored_extensions)
    ));
    content.push_str(&format!(
        "extra_supported_extensions = {}\n\n",
        format_set(&cfg.extra_supported_extensions)
    ));
    content.push_str(&format!(
        "ignored_files = {}\n\n",
        format_set(&cfg.ignored_files)
    ));
    content.push_str(&format!(
        "extra_supported_files = {}\n\n",
        format_set(&cfg.extra_supported_files)
    ));
    content.push_str(&format!(
        "cared_directory_names = {}\n\n",
        format_set(&cfg.cared_directory_names)
    ));
    content.push_str(&format!(
        "cared_extensions = {}\n\n",
        format_set(&cfg.cared_extensions)
    ));
    content.push_str(&format!("cared_files = {}\n", format_set(&cfg.cared_files)));

    std::fs::write(path, &content)?;
    Ok(())
}

fn write_igcare_file_selective(
    path: &std::path::Path,
    cfg: &CombinedIgcare,
    selections: &[usize],
) -> Result<()> {
    let category_fields: Vec<(&str, &std::collections::HashSet<String>)> = vec![
        ("ignored_directory_names", &cfg.ignored_directory_names),
        ("ignored_extensions", &cfg.ignored_extensions),
        (
            "extra_supported_extensions",
            &cfg.extra_supported_extensions,
        ),
        ("ignored_files", &cfg.ignored_files),
        ("extra_supported_files", &cfg.extra_supported_files),
        ("cared_directory_names", &cfg.cared_directory_names),
        ("cared_extensions", &cfg.cared_extensions),
        ("cared_files", &cfg.cared_files),
    ];

    let mut content = String::from("# ntc ignore/care settings export (selected categories)\n");
    content.push_str("# Import with: igcare import <file>\n\n");

    for sel in selections {
        if *sel >= 1 && *sel <= category_fields.len() {
            let (field_name, items) = category_fields[*sel - 1];
            content.push_str(&format!("{} = {}\n\n", field_name, format_set(items)));
        }
    }

    std::fs::write(path, &content)?;
    Ok(())
}

pub(crate) fn igcare_import(path_str: &str, scope: ConfigScope) -> Result<()> {
    let path = std::path::Path::new(path_str);
    if !path.exists() {
        print_error(&t!("helpers.file_not_found", path.display()));
        return Ok(());
    }
    Config::import_igcare_from_file(path, scope)
        .map_err(|e| anyhow::anyhow!("Failed to import: {}", e))?;
    Config::reload_global();
    print_success(&t!("helpers.imported_igcare", path.display()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::test_support as tsupport;

    #[test]
    fn watch_refresh_suppression_flag_is_one_shot() {
        // Shared global flag: serialize with other tests that touch it.
        let _g = tsupport::lock_globals();
        let _ = take_watch_refresh_suppressed();
        suppress_watch_refresh();
        assert!(take_watch_refresh_suppressed());
        assert!(!take_watch_refresh_suppressed());
    }

    #[test]
    fn resolve_file_operand_plain_paths() {
        // Lock process globals: Navigator::new reads process CWD, which a
        // parallel CWD-moving test could otherwise yank away on CI.
        let _g = tsupport::lock_globals();
        let nav = Navigator::new().unwrap();
        let rel = resolve_file_operand("sub/file.txt", &nav).unwrap();
        assert_eq!(rel, nav.current_path().join("sub/file.txt"));
    }

    #[test]
    #[cfg(windows)]
    fn resolve_file_operand_absolute_stays() {
        let nav = Navigator::new().unwrap();
        let abs = resolve_file_operand("C:/Windows", &nav).unwrap();
        assert_eq!(abs, PathBuf::from("C:/Windows"));
    }

    #[test]
    fn hp_suppresses_startup_header_without_disabling_views() {
        let _g = tsupport::lock_globals();
        let mut cfg = Config::default();
        cfg.dir_view_enabled = true;
        cfg.file_view_enabled = true;
        Config::with_test_config(cfg, || {
            assert!(startup_header_enabled(false));
            assert!(!startup_header_enabled(true));
        });
    }

    #[test]
    fn nav_view_snapshot_all_includes_files_regardless_of_config() {
        let _g = tsupport::lock_globals();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("hello.txt"), "hi").unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        let mut cfg = Config::default();
        cfg.dir_view_enabled = false;
        cfg.file_view_enabled = false;
        Config::with_test_config(cfg, || {
            assert!(nav_view_snapshot(dir.path()).is_none());
            let all = nav_view_snapshot_all(dir.path()).unwrap();
            assert!(all.tree.contains("hello.txt"), "tree:\n{}", all.tree);
            assert!(all.tree.contains("sub"), "tree:\n{}", all.tree);
        });
    }

    #[test]
    fn nav_view_marks_git_ignored_files_and_dirs() {
        let _g = tsupport::lock_globals();
        if !crate::utils::git::git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let initialized = std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(dir.path())
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        if !initialized {
            return;
        }
        std::fs::write(
            dir.path().join(".gitignore"),
            "ignored/\nnode_modules/\n*.log\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("ignored")).unwrap();
        std::fs::create_dir_all(dir.path().join("node_modules")).unwrap();
        std::fs::write(dir.path().join("ignored/a.txt"), "").unwrap();
        std::fs::write(dir.path().join("secret.log"), "").unwrap();
        std::fs::write(dir.path().join("keep.txt"), "").unwrap();

        let mut cfg = Config::default();
        cfg.dir_view_enabled = true;
        cfg.file_view_enabled = true;
        cfg.git_integration_enabled = true;
        Config::with_test_config(cfg, || {
            let view = nav_view_snapshot(dir.path()).expect("directory view");
            // Git-only markers sit after the directory tag.
            assert!(
                view.tree.contains("ignored [Dir] i"),
                "tree:\n{}",
                view.tree
            );
            assert!(view.tree.contains("secret.log i"), "tree:\n{}", view.tree);
            // Ignored by both git and ntc: one `[ii]` marker.
            assert!(
                view.tree.contains("node_modules [Dir] [ii]"),
                "tree:\n{}",
                view.tree
            );
            assert!(view.tree.contains("keep.txt"), "tree:\n{}", view.tree);
            assert!(!view.tree.contains("keep.txt i"), "tree:\n{}", view.tree);
        });
    }

    #[test]
    fn warm_prompt_caches_fills_tree_cache() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("file.txt"), "x").unwrap();
        std::fs::create_dir_all(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub/nested.txt"), "x").unwrap();
        let root = dir.path().to_string_lossy().to_string();

        warm_prompt_caches(dir.path());

        // The warm thread runs in the background; wait for it to store the
        // depth-1, files-included tree that `v` (`view -d 1`) will ask for.
        let mut warmed = false;
        for _ in 0..100 {
            if crate::explorer::tree_cache_is_fresh(&root, 1, true) {
                warmed = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(warmed, "warm thread did not populate the tree cache");
    }

    #[test]
    fn ral_export_writes_hint_section() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = Config::default();
        cfg.run_aliases
            .insert("tld".to_string(), "tl dir ${x:-.}".to_string());
        cfg.run_aliases
            .insert("btr".to_string(), "cargo build".to_string());
        cfg.run_alias_hints
            .insert("tld".to_string(), "#x --hint-dir".to_string());
        // Stale hint for a missing alias is dropped from the file.
        cfg.run_alias_hints
            .insert("ghost".to_string(), "#x --hint-file".to_string());
        Config::with_test_config(cfg, || {
            let path = dir.path().join("out.ntc.ral");
            let aliases = Config::global_get_run_aliases();
            write_ral_file(&path, &aliases, &Config::get_run_hint_lists_merged(), None).unwrap();
            let content = std::fs::read_to_string(&path).unwrap();
            assert!(content.contains("[run_aliases]"), "got:\n{}", content);
            assert!(content.contains("[run_alias_hints]"), "got:\n{}", content);
            assert!(content.contains("#x --hint-dir"), "got:\n{}", content);
            assert!(!content.contains("ghost"), "got:\n{}", content);
            assert!(!content.contains("[run_hint_lists]"), "got:\n{}", content);
        });
    }

    #[test]
    fn ral_export_writes_hint_lists_section() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = Config::default();
        cfg.run_aliases
            .insert("srv".to_string(), "ssh $p".to_string());
        cfg.run_alias_hints
            .insert("srv".to_string(), "#p --hint-n port".to_string());
        cfg.run_hint_lists.insert(
            "port".to_string(),
            vec!["8080".to_string(), "5050".to_string()],
        );
        // Unreferenced lists still export with --all semantics (caller passes
        // the full map); selective export filters via referenced_hint_lists.
        cfg.run_hint_lists
            .insert("unused".to_string(), vec!["x".to_string()]);
        Config::with_test_config(cfg, || {
            let path = dir.path().join("out.ntc.ral");
            let aliases = Config::global_get_run_aliases();
            write_ral_file(&path, &aliases, &Config::get_run_hint_lists_merged(), None).unwrap();
            let content = std::fs::read_to_string(&path).unwrap();
            assert!(content.contains("[run_hint_lists]"), "got:\n{}", content);
            assert!(
                content.contains("port = [\"8080\", \"5050\"]"),
                "got:\n{}",
                content
            );
            // Selective export keeps only referenced lists.
            let path2 = dir.path().join("sel.ntc.ral");
            write_ral_file(&path2, &aliases, &referenced_hint_lists(&aliases), Some(1)).unwrap();
            let content2 = std::fs::read_to_string(&path2).unwrap();
            assert!(content2.contains("port = ["), "got:\n{}", content2);
            assert!(!content2.contains("unused"), "got:\n{}", content2);
        });
    }

    #[test]
    fn resolve_file_operand_unknown_savepoint_errors() {
        // Unknown `@name` must error even with an empty teleport store,
        // and `@` alone is always invalid. `with_test_config` swaps the
        // global singleton (serially) so a real user config on the dev
        // machine / CI runner cannot leak in.
        let _g = tsupport::lock_globals();
        Config::with_test_config(Config::default(), || {
            let nav = Navigator::new().unwrap();
            assert!(resolve_file_operand("@definitely-not-a-savepoint-xyz", &nav).is_err());
            assert!(resolve_file_operand("@", &nav).is_err());
        });
    }

    #[test]
    fn resolve_file_operand_tp_subpaths() {
        let _cwd = tsupport::TempCwd::with_fixture(&[("tp1/file.txt", "hello")], &["tp1", "tp2"]);
        let root = std::env::current_dir().unwrap();
        let mut cfg = Config::default();
        cfg.teleports.insert("tp1".to_string(), root.join("tp1"));
        cfg.teleports.insert("tp2".to_string(), root.join("tp2"));
        Config::with_test_config(cfg, || {
            let nav = Navigator::new().unwrap();
            assert_eq!(
                resolve_file_operand("@tp1", &nav).unwrap(),
                root.join("tp1")
            );
            assert_eq!(
                resolve_file_operand("@TP1/", &nav).unwrap(),
                root.join("tp1")
            );
            assert_eq!(
                resolve_file_operand("@tp1/file.txt", &nav).unwrap(),
                root.join("tp1").join("file.txt")
            );
            assert!(resolve_file_operand("@ghost/file.txt", &nav).is_err());
        });
    }

    #[test]
    fn selection_accepts_several_indices_at_once() {
        // The `--select` pickers take one answer with several numbers.
        assert_eq!(
            parse_selection_indices("1 3 5 8 9", 10).unwrap(),
            vec![1, 3, 5, 8, 9]
        );
        assert_eq!(parse_selection_indices("1,3,5", 10).unwrap(), vec![1, 3, 5]);
        assert_eq!(parse_selection_indices(" 4 ", 4).unwrap(), vec![4]);
        // Out-of-range numbers and words are reported, not silently dropped.
        assert_eq!(parse_selection_indices("1 11", 10), Err("11".to_string()));
        assert_eq!(parse_selection_indices("1 zero", 10), Err("zero".into()));
        assert!(parse_selection_indices("", 10).unwrap().is_empty());
    }
}
