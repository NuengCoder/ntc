//! One-shot plain-text report for `sys --no-tui`.

use anyhow::Result;
use serde_json::json;
use std::io::Write;
use std::time::Duration;
use sysinfo::{Disks, System};

use crate::utils::ansi_text::sanitize_control;

/// True when `--no-tui` was requested.
pub(super) fn requested(args: &str) -> bool {
    args.split_whitespace().any(|arg| arg == "--no-tui")
}

/// True when `--json` was requested. JSON always uses the one-shot mode, so
/// `sys --json` is equivalent to `sys --no-tui --json`.
pub(super) fn json_requested(args: &str) -> bool {
    args.split_whitespace().any(|arg| arg == "--json")
}

pub(super) struct DiskUsage {
    pub(super) mount: String,
    pub(super) label: String,
    pub(super) used: u64,
    pub(super) total: u64,
}

/// Print CPU, memory, swap and every disk, then return before the alternate
/// screen or raw mode is touched. `json` selects the machine-readable form.
pub(super) fn print_report(json: bool) -> Result<()> {
    let mut sys = System::new();
    // The first sample only establishes a baseline; sysinfo needs a short gap
    // before `global_cpu_usage` reports actual activity.
    sys.refresh_cpu_usage();
    std::thread::sleep(Duration::from_millis(200));
    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let disks = Disks::new_with_refreshed_list();
    let usage: Vec<DiskUsage> = disks
        .iter()
        .map(|disk| {
            let total = disk.total_space();
            DiskUsage {
                mount: sanitize_control(&disk.mount_point().to_string_lossy()),
                label: sanitize_control(&disk.name().to_string_lossy())
                    .trim()
                    .to_string(),
                used: total.saturating_sub(disk.available_space()),
                total,
            }
        })
        .collect();

    let report = if json {
        format_json(
            sys.global_cpu_usage(),
            sys.used_memory(),
            sys.total_memory(),
            sys.used_swap(),
            sys.total_swap(),
            &usage,
        )?
    } else {
        format_report(
            sys.global_cpu_usage(),
            sys.used_memory(),
            sys.total_memory(),
            sys.used_swap(),
            sys.total_swap(),
            &usage,
        )
    };
    let mut stdout = std::io::stdout();
    stdout.write_all(report.as_bytes())?;
    stdout.flush()?;
    Ok(())
}

pub(super) fn format_report(
    cpu: f32,
    mem_used: u64,
    mem_total: u64,
    swap_used: u64,
    swap_total: u64,
    disks: &[DiskUsage],
) -> String {
    let mut out = String::new();
    out.push_str(&format!("CPU: {:.1}%\n", cpu.max(0.0)));
    out.push_str(&format!("MEM: {:.1}%\n", percent(mem_used, mem_total)));
    out.push_str(&format!("SWAP: {:.1}%\n", percent(swap_used, swap_total)));

    if disks.is_empty() {
        out.push_str("DISK: (none)\n");
    } else {
        for disk in disks {
            let label = disk.label.trim();
            let label = if label.is_empty() {
                String::new()
            } else {
                format!(" [{label}]")
            };
            out.push_str(&format!(
                "DISK {}{}: {:.1}%\n",
                disk.mount,
                label,
                percent(disk.used, disk.total)
            ));
        }
    }
    out
}

pub(super) fn format_json(
    cpu: f32,
    mem_used: u64,
    mem_total: u64,
    swap_used: u64,
    swap_total: u64,
    disks: &[DiskUsage],
) -> Result<String> {
    let disks: Vec<_> = disks
        .iter()
        .map(|disk| {
            json!({
                "mount": disk.mount,
                "label": disk.label,
                "percent": round1(percent(disk.used, disk.total)),
                "used_bytes": disk.used,
                "total_bytes": disk.total,
            })
        })
        .collect();
    let report = json!({
        "cpu": { "percent": round1(cpu.max(0.0) as f64) },
        "memory": {
            "percent": round1(percent(mem_used, mem_total)),
            "used_bytes": mem_used,
            "total_bytes": mem_total,
        },
        "swap": {
            "percent": round1(percent(swap_used, swap_total)),
            "used_bytes": swap_used,
            "total_bytes": swap_total,
        },
        "disks": disks,
    });
    let mut out = serde_json::to_string_pretty(&report)?;
    out.push('\n');
    Ok(out)
}

fn percent(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        used as f64 * 100.0 / total as f64
    }
}

fn round1(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requested_matches_only_the_long_flag() {
        assert!(requested("--no-tui"));
        assert!(requested("-l --no-tui"));
        assert!(!requested(""));
        assert!(!requested("--no-tui=1"));
        assert!(json_requested("--json"));
        assert!(!json_requested("--json=1"));
    }

    #[test]
    fn report_lists_cpu_mem_swap_and_each_disk() {
        let disks = [
            DiskUsage {
                mount: "C:\\".into(),
                label: "Windows".into(),
                used: 120,
                total: 500,
            },
            DiskUsage {
                mount: "/data".into(),
                label: String::new(),
                used: 75,
                total: 100,
            },
        ];
        assert_eq!(
            format_report(12.34, 50, 100, 25, 100, &disks),
            "CPU: 12.3%\nMEM: 50.0%\nSWAP: 25.0%\n\
             DISK C:\\ [Windows]: 24.0%\nDISK /data: 75.0%\n"
        );
    }

    #[test]
    fn json_report_has_stable_numeric_fields() {
        let disks = [DiskUsage {
            mount: "C:\\".into(),
            label: "Windows".into(),
            used: 120,
            total: 500,
        }];
        let report = format_json(12.34, 50, 100, 25, 100, &disks).unwrap();
        let value: serde_json::Value = serde_json::from_str(&report).unwrap();

        assert_eq!(value["cpu"]["percent"].as_f64(), Some(12.3));
        assert_eq!(value["memory"]["percent"].as_f64(), Some(50.0));
        assert_eq!(value["memory"]["used_bytes"].as_u64(), Some(50));
        assert_eq!(value["memory"]["total_bytes"].as_u64(), Some(100));
        assert_eq!(value["swap"]["percent"].as_f64(), Some(25.0));
        assert_eq!(value["swap"]["used_bytes"].as_u64(), Some(25));
        assert_eq!(value["disks"][0]["mount"], "C:\\");
        assert_eq!(value["disks"][0]["label"], "Windows");
        assert_eq!(value["disks"][0]["percent"].as_f64(), Some(24.0));
        assert_eq!(value["disks"][0]["used_bytes"].as_u64(), Some(120));
        assert_eq!(value["disks"][0]["total_bytes"].as_u64(), Some(500));
    }

    #[test]
    fn json_report_keeps_an_empty_disk_array() {
        let report = format_json(0.0, 0, 0, 0, 0, &[]).unwrap();
        let value: serde_json::Value = serde_json::from_str(&report).unwrap();
        assert_eq!(value["disks"], serde_json::json!([]));
    }

    #[test]
    fn report_handles_missing_and_zero_sized_disks() {
        assert_eq!(
            format_report(0.0, 0, 0, 0, 0, &[]),
            "CPU: 0.0%\nMEM: 0.0%\nSWAP: 0.0%\nDISK: (none)\n"
        );
        let disk = [DiskUsage {
            mount: "/".into(),
            label: String::new(),
            used: 0,
            total: 0,
        }];
        assert_eq!(
            format_report(0.0, 0, 0, 0, 0, &disk),
            "CPU: 0.0%\nMEM: 0.0%\nSWAP: 0.0%\nDISK /: 0.0%\n"
        );
    }
}
