//! System security overview: host identity, privilege, listeners and firewall.

use super::{firewall, ports, util, Section};

pub(super) fn sections() -> Vec<Section> {
    let mut lines = Vec::new();
    lines.push(format!(
        "Host ......... : {}",
        sysinfo::System::host_name().unwrap_or_else(|| "unknown".to_string())
    ));
    lines.push(format!(
        "OS ........... : {}",
        sysinfo::System::long_os_version().unwrap_or_else(|| std::env::consts::OS.to_string())
    ));
    lines.push(format!(
        "Kernel ....... : {}",
        sysinfo::System::kernel_version().unwrap_or_else(|| "-".to_string())
    ));
    lines.push(format!("Uptime ....... : {}", uptime(sysinfo::System::uptime())));
    lines.push(format!("User ......... : {}", util::current_user()));
    lines.push(format!(
        "Privilege .... : {}",
        if util::is_elevated() {
            "elevated (admin/root)"
        } else {
            "standard user"
        }
    ));

    let listeners = ports::listeners().unwrap_or_default();
    let exposed = listeners.iter().filter(|listener| listener.exposed()).count();
    lines.push(format!(
        "Listeners .... : {} TCP/UDP socket(s), {} on all interfaces",
        listeners.len(),
        exposed
    ));

    let firewall = firewall::status_lines();
    lines.push(format!(
        "Firewall ..... : {}",
        firewall
            .first()
            .cloned()
            .unwrap_or_else(|| "unknown".to_string())
    ));

    vec![Section::new("System Security Overview", lines)]
}

fn uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

#[cfg(test)]
mod tests {
    use super::uptime;

    #[test]
    fn uptime_formats_days_hours_minutes() {
        assert_eq!(uptime(59), "0m");
        assert_eq!(uptime(3_700), "1h 1m");
        assert_eq!(uptime(90_061), "1d 1h 1m");
    }
}
