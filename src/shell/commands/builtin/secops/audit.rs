//! Audit log query: the Windows Security log, the Linux auth log/journal, or
//! the macOS unified log.

use super::{util, Section};
use crate::t;

pub(super) fn sections(count: usize) -> Vec<Section> {
    let count = count.clamp(1, 200);
    let mut lines = Vec::new();

    if cfg!(windows) {
        let limit = format!("/c:{}", count);
        match util::run(
            "wevtutil",
            &["qe", "Security", &limit, "/rd:true", "/f:text"],
        ) {
            Ok(text) => lines.extend(util::lines(&text, 200)),
            Err(error) => {
                lines.push(format!("Security log: {}", error));
                lines.push(t!("secops.audit_admin_hint"));
            }
        }
    } else if cfg!(target_os = "linux") {
        let mut read = false;
        for path in ["/var/log/auth.log", "/var/log/secure"] {
            if let Ok(text) = std::fs::read_to_string(path) {
                lines.push(format!("Source: {}", path));
                lines.extend(util::tail(&text, count));
                read = true;
                break;
            }
        }
        if !read {
            match util::run("journalctl", &["-n", &count.to_string(), "--no-pager"]) {
                Ok(text) => {
                    lines.push("Source: journalctl".to_string());
                    lines.extend(util::tail(&text, count));
                }
                Err(error) => {
                    lines.push(error);
                    lines.push(t!("secops.audit_unavailable"));
                }
            }
        }
    } else if cfg!(target_os = "macos") {
        match util::run("log", &["show", "--last", "10m", "--style", "compact"]) {
            Ok(text) => {
                lines.push("Source: log show --last 10m".to_string());
                lines.extend(util::tail(&text, count));
            }
            Err(error) => {
                lines.push(error);
                lines.push(t!("secops.audit_unavailable"));
            }
        }
    } else {
        lines.push(t!("secops.not_supported"));
    }

    vec![Section::new(format!("Audit Log (last {})", count), lines)]
}
