//! Host / port scan: nmap when it is installed, the built-in `scan port`
//! otherwise. The fallback output is captured so the report can embed it.

use super::{util, Section};
use crate::navigator::Navigator;

pub(super) fn sections(target: &str, top: usize, nav: &mut Navigator) -> Vec<Section> {
    let title = format!("Host / Port Scan - {}", target);

    if target.trim().is_empty() || target.starts_with('-') {
        return vec![Section::new(
            title,
            vec!["Give a host name or IP address. Example: scan 192.168.1.1".to_string()],
        )];
    }
    let top = top.clamp(1, 1000);
    let mut lines = Vec::new();

    if let Ok(path) = which::which("nmap") {
        let exe = path.to_string_lossy().to_string();
        lines.push(format!("Tool: nmap ({})", exe));
        let top_arg = top.to_string();
        match util::run(&exe, &["-Pn", "--top-ports", &top_arg, target]) {
            Ok(text) => lines.extend(
                text.lines()
                    .map(|line| line.trim_end().to_string())
                    .filter(|line| !line.trim().is_empty()),
            ),
            Err(error) => lines.push(error),
        }
    } else {
        lines.push("Tool: built-in scanner (nmap is not installed).".to_string());
        lines.push(
            "Install nmap for full scans: ntpkg install nmap".to_string(),
        );
        let command = format!("port {} --top {}", target, top);
        let captured = crate::output::with_captured_output(|| {
            let _ = crate::shell::commands::builtin::scan::cmd_scan(&command, nav);
        });
        lines.extend(
            util::strip_ansi(&captured)
                .lines()
                .map(|line| line.trim_end().to_string())
                .filter(|line| !line.trim().is_empty()),
        );
    }

    vec![Section::new(title, lines)]
}
