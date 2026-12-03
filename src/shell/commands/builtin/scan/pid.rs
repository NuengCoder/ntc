//! `scan pid`: list this machine's processes with their PIDs.
//!
//! Local only: the process table is read in-process through `sysinfo`, so the
//! command never opens a socket and cannot reach another host. Remote targets
//! (`user@host:port`) and saved `nssh` profiles are rejected — run `ps` on the
//! remote machine instead.
//!
//! ```text
//! scan pid
//! scan pid localhost
//! scan pid --sort name --filter chrome --min-memory 100MB --limit 10
//! scan pid --sort pid --desc --offset 20 --limit 10
//! ```

use crate::output::{print_error, print_success, print_warning};
use crate::t;
use crate::utils::explorer::{human_readable_size, parse_size_value};
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
use sysinfo::System;

/// One process row: PID, name, memory in bytes.
type Row = (u32, String, u64);

/// Ordering for `scan pid --sort`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PidSort {
    Memory,
    Pid,
    Name,
}

/// Parsed `scan pid` output options. The target is always this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PidTarget {
    pub sort: PidSort,
    pub desc: bool,
    pub filter: Option<String>,
    /// Minimum resident memory in bytes, applied with `filter`.
    pub min_memory: Option<u64>,
    /// Maximum resident memory in bytes (inclusive), applied with `filter`.
    pub max_memory: Option<u64>,
    /// Rows to skip after filtering/sorting (for paging).
    pub offset: usize,
    /// Cap on rows shown, applied after filtering and sorting.
    pub limit: Option<usize>,
}

impl Default for PidTarget {
    fn default() -> Self {
        Self {
            sort: PidSort::Memory,
            desc: false,
            filter: None,
            min_memory: None,
            max_memory: None,
            offset: 0,
            limit: None,
        }
    }
}

fn parse_sort(value: &str) -> Result<PidSort, String> {
    match value.to_ascii_lowercase().as_str() {
        "memory" | "mem" | "size" | "rss" => Ok(PidSort::Memory),
        "pid" => Ok(PidSort::Pid),
        "name" | "cmd" | "command" => Ok(PidSort::Name),
        _ => Err(t!("cmd.scan.pid_bad_sort", value)),
    }
}

/// Names that mean "this machine": `localhost`, loopback addresses, the
/// machine's own hostname, and the legacy `host:<name>` spelling. Anything
/// else is a remote target and is rejected.
fn is_local_alias(raw: &str) -> bool {
    let name = raw.trim();
    let name = match name.strip_prefix("host:") {
        Some(rest) => rest.trim(),
        None => name,
    };
    let name = name.trim_matches(['[', ']']);
    if name.is_empty() {
        return false;
    }
    if matches!(
        name.to_ascii_lowercase().as_str(),
        "localhost" | "127.0.0.1" | "::1"
    ) {
        return true;
    }
    System::host_name().is_some_and(|host| host.eq_ignore_ascii_case(name))
}

/// Parse the tokens after `scan pid`: an optional local name plus the output
/// options. A remote target is an error, not a silent fallback to localhost.
pub(super) fn parse_pid_target(tokens: &[String]) -> Result<PidTarget, String> {
    let mut target = PidTarget::default();
    let mut local_name: Option<&str> = None;
    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i].as_str();
        let next = |name: &str| -> Result<String, String> {
            tokens
                .get(i + 1)
                .cloned()
                .ok_or_else(|| t!("cmd.scan.pid_missing", name))
        };
        match token {
            "--sort" => {
                target.sort = parse_sort(&next(token)?)?;
                i += 2;
            }
            "--desc" => {
                target.desc = true;
                i += 1;
            }
            "--filter" => {
                let value = next(token)?;
                if value.trim().is_empty() {
                    return Err(t!("cmd.scan.pid_bad_filter"));
                }
                target.filter = Some(value);
                i += 2;
            }
            "--min-memory" | "--min-mem" => {
                let value = next(token)?;
                let bytes = parse_size_value(&value)
                    .ok_or_else(|| t!("cmd.scan.pid_bad_min_memory", value))?;
                target.min_memory = Some(bytes);
                i += 2;
            }
            "--max-memory" | "--max-mem" => {
                let value = next(token)?;
                let bytes = parse_size_value(&value)
                    .ok_or_else(|| t!("cmd.scan.pid_bad_max_memory", value))?;
                target.max_memory = Some(bytes);
                i += 2;
            }
            "--offset" => {
                let value = next(token)?;
                target.offset = value
                    .parse::<usize>()
                    .map_err(|_| t!("cmd.scan.pid_bad_offset", value))?;
                i += 2;
            }
            "--limit" | "--head" | "-l" => {
                let value = next(token)?;
                let limit = value
                    .parse::<usize>()
                    .ok()
                    .filter(|limit| *limit > 0)
                    .ok_or_else(|| t!("cmd.scan.pid_bad_limit", value))?;
                target.limit = Some(limit);
                i += 2;
            }
            _ if token.starts_with('-') => {
                return Err(t!("cmd.scan.unknown_option", token));
            }
            _ => {
                if local_name.is_some() {
                    return Err(t!("cmd.scan.unexpected_arg", token));
                }
                if !is_local_alias(token) {
                    return Err(t!("cmd.scan.pid_local_only", token));
                }
                local_name = Some(token);
                i += 1;
            }
        }
    }

    if let (Some(min), Some(max)) = (target.min_memory, target.max_memory) {
        if min > max {
            return Err(t!("cmd.scan.pid_bad_range"));
        }
    }
    Ok(target)
}

/// Label for this machine's table title.
fn local_label() -> String {
    System::host_name().unwrap_or_else(|| "localhost".to_string())
}

fn truncate_name(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        return name.to_string();
    }
    let mut out: String = name.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn local_rows() -> Vec<Row> {
    let sys = System::new_all();
    sys.processes()
        .iter()
        .map(|(pid, proc_info)| {
            (
                pid.as_u32(),
                proc_info.name().to_string_lossy().into_owned(),
                proc_info.memory(),
            )
        })
        .collect()
}

/// Apply the name filter (case-insensitive substring) and ordering. The
/// default direction is largest-memory-first, then ascending PID/name;
/// `desc` flips the primary key while PID stays the stable tie-breaker.
pub(super) fn filter_and_sort_rows(
    mut rows: Vec<Row>,
    filter: Option<&str>,
    min_memory: Option<u64>,
    max_memory: Option<u64>,
    sort: PidSort,
    desc: bool,
) -> Vec<Row> {
    if let Some(needle) = filter {
        let needle = needle.to_lowercase();
        rows.retain(|(_, name, _)| name.to_lowercase().contains(&needle));
    }
    if let Some(min) = min_memory {
        rows.retain(|(_, _, memory)| *memory >= min);
    }
    if let Some(max) = max_memory {
        rows.retain(|(_, _, memory)| *memory <= max);
    }
    rows.sort_by(|a, b| {
        let primary = match (sort, desc) {
            (PidSort::Memory, false) => b.2.cmp(&a.2),
            (PidSort::Memory, true) => a.2.cmp(&b.2),
            (PidSort::Pid, false) => a.0.cmp(&b.0),
            (PidSort::Pid, true) => b.0.cmp(&a.0),
            (PidSort::Name, false) => a.1.to_lowercase().cmp(&b.1.to_lowercase()),
            (PidSort::Name, true) => b.1.to_lowercase().cmp(&a.1.to_lowercase()),
        };
        primary.then_with(|| a.0.cmp(&b.0))
    });
    rows
}

/// Human-readable description of the `--min-memory`/`--max-memory` bounds.
fn memory_range_label(min: Option<u64>, max: Option<u64>) -> Option<String> {
    match (min, max) {
        (Some(min), Some(max)) => Some(t!(
            "cmd.scan.pid_range_between",
            human_readable_size(min),
            human_readable_size(max)
        )),
        (Some(min), None) => Some(t!("cmd.scan.pid_range_min", human_readable_size(min))),
        (None, Some(max)) => Some(t!("cmd.scan.pid_range_max", human_readable_size(max))),
        (None, None) => None,
    }
}

fn print_rows(label: &str, target: &PidTarget, rows: Vec<Row>) -> bool {
    let mut rows = filter_and_sort_rows(
        rows,
        target.filter.as_deref(),
        target.min_memory,
        target.max_memory,
        target.sort,
        target.desc,
    );
    let total = rows.len();
    if target.offset > 0 {
        rows = rows.into_iter().skip(target.offset).collect();
    }
    if let Some(limit) = target.limit {
        rows.truncate(limit);
    }
    if rows.is_empty() {
        if total > 0 && target.offset > 0 {
            print_warning(&t!("cmd.scan.pid_offset_empty", target.offset, total));
        } else {
            let range = memory_range_label(target.min_memory, target.max_memory);
            match (target.filter.as_deref(), range) {
                (Some(text), Some(range)) => print_warning(&t!(
                    "cmd.scan.pid_no_match_range_filter",
                    text,
                    range,
                    label
                )),
                (Some(text), None) => print_warning(&t!("cmd.scan.pid_no_match", text, label)),
                (None, Some(range)) => {
                    print_warning(&t!("cmd.scan.pid_no_match_range", range, label))
                }
                (None, None) => print_warning(&t!("cmd.scan.pid_none", label)),
            }
        }
        return false;
    }

    println!("{}", t!("cmd.scan.pid_title", label).cyan().bold());
    println!("{}", t!("cmd.scan.pid_header").dimmed());
    for (pid, name, memory) in &rows {
        println!(
            "  {:>6}  {:<28}  {:>10}",
            pid,
            truncate_name(name, 28),
            human_readable_size(*memory)
        );
    }
    if rows.len() < total {
        print_success(&t!("cmd.scan.pid_done_limited", rows.len(), total));
    } else {
        print_success(&t!("cmd.scan.pid_done", rows.len()));
    }
    false
}

/// `scan pid [localhost]` — list this machine's PID, process name and memory,
/// largest first. Always local; remote targets are rejected.
pub(super) fn cmd_scan_pid(tokens: &[String]) -> Result<bool> {
    if tokens
        .first()
        .is_some_and(|first| matches!(first.to_lowercase().as_str(), "help" | "-h" | "--help"))
    {
        println!("{}", t!("cmd.scan.pid_usage"));
        return Ok(false);
    }
    let target = match parse_pid_target(tokens) {
        Ok(target) => target,
        Err(e) => {
            print_error(&e);
            return Ok(false);
        }
    };
    let rows = local_rows();
    Ok(print_rows(&local_label(), &target, rows))
}
