use super::files::*;
use super::net::*;
use super::pid::{filter_and_sort_rows, parse_pid_target, PidSort};
use super::tokenize;
use crate::config::Config;
use crate::explorer::IgnoreRules;
use crate::filetype::{make_ignored_dir_filter, matches_any_extension};
use crate::shell::commands::builtin::nssh::nssh::scan as portscan;
use walkdir::WalkDir;

fn scan_dir(
    root: &std::path::Path,
    exts: &[String],
    max_depth: usize,
    care: bool,
) -> Vec<(String, u64)> {
    let mut entries: Vec<(String, u64)> = Vec::new();
    if care {
        for entry in WalkDir::new(root)
            .max_depth(max_depth)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !matches_any_extension(&name, exts) {
                continue;
            }
            let size = std::fs::metadata(entry.path())
                .map(|m| m.len())
                .unwrap_or(0);
            let rel = match entry.path().strip_prefix(root) {
                Ok(p) => p.to_string_lossy().replace('\\', "/"),
                Err(_) => entry.path().display().to_string(),
            };
            entries.push((rel, size));
        }
    } else {
        let walker = WalkDir::new(root)
            .max_depth(max_depth)
            .into_iter()
            .filter_entry(|e| {
                // Tests run with the real global config; mirror cmd_scan filtering.
                (make_ignored_dir_filter(&Config::effective_igcare()))(e)
            });
        for entry in walker.filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !matches_any_extension(&name, exts) {
                continue;
            }
            let size = std::fs::metadata(entry.path())
                .map(|m| m.len())
                .unwrap_or(0);
            let rel = match entry.path().strip_prefix(root) {
                Ok(p) => p.to_string_lossy().replace('\\', "/"),
                Err(_) => entry.path().display().to_string(),
            };
            entries.push((rel, size));
        }
    }
    entries.sort_by_key(|(rel, _)| rel.to_lowercase());
    entries
}

#[test]
fn parse_exts_and_flags_in_any_order() {
    let p = parse_scan_args(&tokenize("rs c -d 3 -s")).unwrap();
    assert_eq!(p.exts, vec!["rs", "c"]);
    assert_eq!(p.max_depth, Some(3));
    assert!(p.show_size);
    assert!(!p.care);

    let p = parse_scan_args(&tokenize("-s --depth 2 .RS, c")).unwrap();
    assert_eq!(p.exts, vec!["rs", "c"]);
    assert_eq!(p.max_depth, Some(2));
    assert!(p.show_size);
    assert!(!p.care);

    let p = parse_scan_args(&tokenize("rs --care -s")).unwrap();
    assert_eq!(p.exts, vec!["rs"]);
    assert!(p.show_size);
    assert!(p.care);

    let p = parse_scan_args(&tokenize("--care rs c -d 2")).unwrap();
    assert_eq!(p.exts, vec!["rs", "c"]);
    assert_eq!(p.max_depth, Some(2));
    assert!(p.care);
}

#[test]
fn parse_rejects_missing_exts_and_bad_depth() {
    assert!(parse_scan_args(&tokenize("-s")).is_err());
    assert!(parse_scan_args(&tokenize("rs -d abc")).is_err());
    assert!(parse_scan_args(&tokenize("rs --bogus")).is_err());
}

#[test]
fn pid_filter_and_sort_rows() {
    let rows = || {
        vec![
            (10, "chrome.exe".to_string(), 300),
            (2, "Code.exe".to_string(), 500),
            (33, "Web Content".to_string(), 100),
            (4, "chrome renderer".to_string(), 300),
        ]
    };
    let pids = |rows: Vec<(u32, String, u64)>| rows.into_iter().map(|r| r.0).collect::<Vec<_>>();

    // Default: largest memory first, PID breaks ties.
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            None,
            None,
            PidSort::Memory,
            false
        )),
        vec![2, 4, 10, 33]
    );
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            None,
            None,
            PidSort::Memory,
            true
        )),
        vec![33, 4, 10, 2]
    );
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            None,
            None,
            PidSort::Pid,
            false
        )),
        vec![2, 4, 10, 33]
    );
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            None,
            None,
            PidSort::Pid,
            true
        )),
        vec![33, 10, 4, 2]
    );

    // Name ordering is case-insensitive; descending flips it.
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            None,
            None,
            PidSort::Name,
            false
        )),
        vec![4, 10, 2, 33]
    );
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            None,
            None,
            PidSort::Name,
            true
        )),
        vec![33, 2, 10, 4]
    );

    // Filter is a case-insensitive substring match.
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            Some("CHROME"),
            None,
            None,
            PidSort::Memory,
            false
        )),
        vec![4, 10]
    );
    assert!(
        filter_and_sort_rows(rows(), Some("firefox"), None, None, PidSort::Memory, false)
            .is_empty()
    );

    // Minimum memory keeps rows at or above the threshold.
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            Some(300),
            None,
            PidSort::Memory,
            false
        )),
        vec![2, 4, 10]
    );
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            Some(500),
            None,
            PidSort::Memory,
            false
        )),
        vec![2]
    );

    // Maximum memory keeps rows at or below the threshold.
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            None,
            Some(300),
            PidSort::Memory,
            false
        )),
        vec![4, 10, 33]
    );

    // Bounds are inclusive and combine.
    assert_eq!(
        pids(filter_and_sort_rows(
            rows(),
            None,
            Some(300),
            Some(500),
            PidSort::Memory,
            false
        )),
        vec![2, 4, 10]
    );
    assert!(
        filter_and_sort_rows(rows(), None, Some(301), Some(499), PidSort::Memory, false).is_empty()
    );
}

#[test]
fn walk_filters_by_extension_case_insensitively() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("main.rs"), "fn main() {}").unwrap();
    std::fs::write(dir.path().join("notes.TXT"), "hi").unwrap();
    std::fs::write(dir.path().join("photo.png"), "fake").unwrap();
    let sub = dir.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    std::fs::write(sub.join("lib.RS"), "x").unwrap();

    let exts = vec!["rs".to_string()];
    let found = scan_dir(dir.path(), &exts, 10, false);
    let names: Vec<&str> = found.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(names, vec!["main.rs", "sub/lib.RS"]);

    // Depth limit excludes the nested file (depth 2).
    let shallow = scan_dir(dir.path(), &exts, 1, false);
    assert_eq!(shallow.len(), 1);

    // Multi-ext + no match.
    let multi = scan_dir(
        dir.path(),
        &["rs".to_string(), "txt".to_string()],
        10,
        false,
    );
    assert_eq!(multi.len(), 3);
    let none = scan_dir(dir.path(), &["zzz".to_string()], 10, false);
    assert!(none.is_empty());

    // Care mode returns the same set when nothing is ignored.
    let cared = scan_dir(dir.path(), &exts, 10, true);
    assert_eq!(cared.len(), 2);
}

#[test]
fn wildcard_matches_segments_case_insensitively() {
    assert!(matches_wildcard("main.rs", "*.rs"));
    assert!(matches_wildcard("LIB.RS", "*.rs"));
    assert!(matches_wildcard("keep.ext", "k*.ext"));
    assert!(matches_wildcard("theend.ext", "*end.ext"));
    assert!(matches_wildcard("anything", "*"));
    assert!(matches_wildcard("main.rs", "main.rs"));
    assert!(matches_wildcard("MAIN.RS", "main.rs"));
    assert!(!matches_wildcard("main.rs", "main.py"));
    assert!(!matches_wildcard("main.rs", "k*"));
    assert!(!matches_wildcard("lib.rs", "*end.rs"));
    // Middle segments must appear in order.
    assert!(matches_wildcard("aXbYc", "a*b*c"));
    assert!(!matches_wildcard("aXc", "a*b*c"));
    // `*` matches empty runs.
    assert!(matches_wildcard("k", "k*"));
    assert!(matches_wildcard("end", "*end"));
    // Non-`*` chars stay literal.
    assert!(!matches_wildcard("kbc", "k?c"));
    assert!(!matches_wildcard("keep", "keep2"));
}

#[test]
fn parse_name_args_pattern_and_flags() {
    let p = parse_scan_name_args(&tokenize("*.rs -d 3 -s"), "cmd.scan.files_usage", false).unwrap();
    assert_eq!(p.pattern.as_deref(), Some("*.rs"));
    assert_eq!(p.max_depth, Some(3));
    assert!(p.show_size);
    assert!(!p.care);

    let p = parse_scan_name_args(
        &tokenize("--care k* --depth 2"),
        "cmd.scan.files_usage",
        false,
    )
    .unwrap();
    assert_eq!(p.pattern.as_deref(), Some("k*"));
    assert_eq!(p.max_depth, Some(2));
    assert!(p.care);

    // Bare / `*` / `*.*` for files all mean match-all.
    for args in ["", "*", "*.*"] {
        let p = parse_scan_name_args(&tokenize(args), "cmd.scan.files_usage", false).unwrap();
        assert!(p.pattern.is_none(), "args: {:?}", args);
    }
    // `*` for dir means match-all, but `*.*` is rejected.
    let p = parse_scan_name_args(&tokenize("*"), "cmd.scan.dir_usage", true).unwrap();
    assert!(p.pattern.is_none());
    assert!(parse_scan_name_args(&tokenize("*.*"), "cmd.scan.dir_usage", true).is_err());

    // Second bare token, bad depth, unknown flag all fail.
    assert!(parse_scan_name_args(&tokenize("a* b*"), "cmd.scan.files_usage", false).is_err());
    assert!(parse_scan_name_args(&tokenize("*.rs -d abc"), "cmd.scan.files_usage", false).is_err());
    assert!(parse_scan_name_args(&tokenize("--bogus"), "cmd.scan.files_usage", false).is_err());
}

#[test]
fn walk_matching_files_dirs_care_and_sizes() {
    let _cwd = crate::utils::test_support::TempCwd::with_fixture(
        &[
            ("keep.rs", "12345678"),
            ("skip.txt", "hi"),
            ("sub/deep.rs", "xyz"),
            ("target/secret.rs", "q"),
        ],
        &["sub", "target", "kbox", "backend"],
    );
    let mut cfg = Config::default();
    cfg.ignored_directory_names.insert("target".to_string());
    Config::with_test_config(cfg, || {
        let root = std::env::current_dir().unwrap();
        // Files: `*.rs` without care skips the ignored `target/`.
        let found = walk_matching(
            &root,
            10,
            false,
            false,
            &IgnoreRules::default(),
            &(|n: &str| matches_wildcard(n, "*.rs")),
        );
        let mut rels: Vec<&str> = found.iter().map(|(r, _)| r.as_str()).collect();
        rels.sort();
        assert_eq!(rels, vec!["keep.rs", "sub/deep.rs"]);
        // Care mode includes everything.
        let found = walk_matching(
            &root,
            10,
            true,
            false,
            &IgnoreRules::default(),
            &(|_: &str| true),
        );
        assert_eq!(found.len(), 4);
        // Dirs: `k*` matches only `kbox`; the root itself is never listed.
        let found = walk_matching(
            &root,
            10,
            false,
            true,
            &IgnoreRules::default(),
            &(|n: &str| matches_wildcard(n, "k*")),
        );
        let rels: Vec<&str> = found.iter().map(|(r, _)| r.as_str()).collect();
        assert_eq!(rels, vec!["kbox"]);
        // Dirs: match-all skips ignored `target/` without care ...
        let found = walk_matching(
            &root,
            10,
            false,
            true,
            &IgnoreRules::default(),
            &(|_: &str| true),
        );
        let mut rels: Vec<&str> = found.iter().map(|(r, _)| r.as_str()).collect();
        rels.sort();
        assert_eq!(rels, vec!["backend", "kbox", "sub"]);
        // ... and includes it with care.
        let found = walk_matching(
            &root,
            10,
            true,
            true,
            &IgnoreRules::default(),
            &(|_: &str| true),
        );
        assert_eq!(found.len(), 4);
        // Sizes aggregate descendant file bytes (`sub` holds 3 bytes).
        let found = walk_matching(
            &root,
            10,
            false,
            true,
            &IgnoreRules::default(),
            &(|_: &str| true),
        );
        let size_of = |d: &str| {
            found
                .iter()
                .find(|(r, _)| r == d)
                .map(|(_, s)| *s)
                .unwrap_or(u64::MAX)
        };
        assert_eq!(size_of("sub"), 3);
        assert_eq!(size_of("backend"), 0);
        // Depth limit excludes nested entries (depth 2).
        let shallow = walk_matching(
            &root,
            1,
            false,
            false,
            &IgnoreRules::default(),
            &(|_: &str| true),
        );
        assert_eq!(shallow.len(), 2);
        let shallow_dirs = walk_matching(
            &root,
            1,
            false,
            true,
            &IgnoreRules::default(),
            &(|_: &str| true),
        );
        assert_eq!(shallow_dirs.len(), 3);
    });
}

#[test]
fn scan_files_honours_ignore_flags() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("keep.txt"), "x").unwrap();
    std::fs::write(dir.path().join("skip.log"), "x").unwrap();
    std::fs::create_dir(dir.path().join("vendor")).unwrap();
    std::fs::write(dir.path().join("vendor/dep.txt"), "x").unwrap();

    let parsed = parse_scan_name_args(
        &tokenize("-if *.log -id vendor/"),
        "cmd.scan.files_usage",
        false,
    )
    .unwrap();
    let found = walk_matching(
        dir.path(),
        10,
        true,
        false,
        &parsed.ignore,
        &(|_: &str| true),
    );
    let rels: Vec<&str> = found.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(rels, vec!["keep.txt"]);

    // `-c` is not requested here; the missing value still reports usage.
    assert!(parse_scan_name_args(&tokenize("-if"), "cmd.scan.files_usage", false).is_err());
}

#[test]
fn pid_defaults_to_memory_sort_and_no_filters() {
    let _home = crate::utils::test_support::IsolatedConfigHome::new();
    let target = parse_pid_target(&tokenize("")).unwrap();
    assert_eq!(target.sort, PidSort::Memory);
    assert!(!target.desc);
    assert_eq!(target.filter, None);
    assert_eq!(target.min_memory, None);
    assert_eq!(target.max_memory, None);
    assert_eq!(target.offset, 0);
    assert_eq!(target.limit, None);

    // Every local spelling is accepted and changes nothing.
    for local in ["localhost", "127.0.0.1", "::1", "[::1]", "host:localhost"] {
        assert_eq!(
            parse_pid_target(&tokenize(local)).unwrap(),
            target,
            "arg: {local}"
        );
    }
}

#[test]
fn pid_parses_output_flags() {
    let _home = crate::utils::test_support::IsolatedConfigHome::new();
    let target = parse_pid_target(&tokenize("--sort pid --desc --filter CHROME")).unwrap();
    assert_eq!(target.sort, PidSort::Pid);
    assert!(target.desc);
    assert_eq!(target.filter.as_deref(), Some("CHROME"));

    let target = parse_pid_target(&tokenize(
        "localhost --min-memory 100MB --max-memory 2GB --offset 10 --limit 3",
    ))
    .unwrap();
    assert_eq!(target.min_memory, Some(100 * 1024 * 1024));
    assert_eq!(target.max_memory, Some(2 * 1024 * 1024 * 1024));
    assert_eq!(target.offset, 10);
    assert_eq!(target.limit, Some(3));

    assert_eq!(
        parse_pid_target(&tokenize("--limit 3")).unwrap().limit,
        Some(3)
    );
    assert_eq!(
        parse_pid_target(&tokenize("--head 5")).unwrap().limit,
        Some(5)
    );
    assert_eq!(parse_pid_target(&tokenize("-l 2")).unwrap().limit, Some(2));

    assert_eq!(
        parse_pid_target(&tokenize("--sort size")).unwrap().sort,
        PidSort::Memory
    );
    assert_eq!(
        parse_pid_target(&tokenize("--sort NAME")).unwrap().sort,
        PidSort::Name
    );
}

#[test]
fn pid_rejects_bad_input_and_remote_targets() {
    let _home = crate::utils::test_support::IsolatedConfigHome::new();
    for args in [
        "a b",
        "--bogus",
        "--sort",
        "--sort bogus",
        "--filter",
        "--filter \" \"",
        "--limit",
        "--limit 0",
        "--limit abc",
        "--head",
        "-l -1",
        "--min-memory",
        "--min-memory abc",
        "--max-memory",
        "--max-memory abc",
        "--min-memory 2GB --max-memory 1GB",
        "--offset",
        "--offset abc",
        "--offset -1",
        // Remote targets and SSH flags were removed from scan pid.
        "alice@example.com:2222",
        "deploy@example.com",
        "192.0.2.10",
        "example.com",
        "example.com:22",
        "[::1]:2200",
        "prod",
        "--user root",
        "-u root",
        "--port 2200",
        "-p 2200",
        "--key ~/.ssh/id_ed25519",
        "--pass-env PROD_PASS",
        "--trust",
        "--timeout 5",
        "localhost --port 2200",
    ] {
        assert!(parse_pid_target(&tokenize(args)).is_err(), "args: {args}");
    }
}

#[test]
fn pid_accepts_only_local_targets() {
    let _home = crate::utils::test_support::IsolatedConfigHome::new();
    assert!(parse_pid_target(&tokenize("localhost")).is_ok());
    assert!(parse_pid_target(&tokenize("127.0.0.1")).is_ok());
    assert!(parse_pid_target(&tokenize("::1")).is_ok());
    // TEST-NET-1 can never be a local interface address.
    assert!(parse_pid_target(&tokenize("192.0.2.1")).is_err());
}

#[test]
fn parse_net_flags_defaults_to_every_port() {
    use std::time::Duration;
    let (ports, to, given) = parse_net_flags(&tokenize(""), 800).unwrap();
    assert_eq!(ports.len(), 65535);
    assert_eq!((ports[0], ports[65534]), (1, 65535));
    assert_eq!(to, Duration::from_millis(800));
    assert!(!given);

    let (ports, _, _) = parse_net_flags(&tokenize("--top 3"), 800).unwrap();
    assert_eq!(ports, portscan::TOP_PORTS[..3].to_vec());
    // `--top` never reaches past the curated list.
    let (ports, _, _) = parse_net_flags(&tokenize("--top 999"), 800).unwrap();
    assert_eq!(ports, portscan::TOP_PORTS.to_vec());

    let (ports, _, _) = parse_net_flags(&tokenize("--ports 22,80-81"), 800).unwrap();
    assert_eq!(ports, vec![22, 80, 81]);

    let (ports, _, _) = parse_net_flags(&tokenize("--all"), 800).unwrap();
    assert_eq!(ports.len(), 65535);
    assert_eq!((ports[0], ports[65534]), (1, 65535));

    let (_, to, given) = parse_net_flags(&tokenize("--timeout 10"), 800).unwrap();
    assert_eq!(to, Duration::from_millis(50)); // floored
    assert!(given);

    assert!(parse_net_flags(&tokenize("--top abc"), 800).is_err());
    assert!(parse_net_flags(&tokenize("--timeout"), 800).is_err());
    assert!(parse_net_flags(&tokenize("--bogus"), 800).is_err());
    assert!(parse_net_flags(&tokenize("oops"), 800).is_err());
}
