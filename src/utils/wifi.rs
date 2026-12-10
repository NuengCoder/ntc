//! Best-effort Wi-Fi details for `serve mycom --all` and `sys --all`.
//!
//! There is no portable API for the associated network name, so this shells
//! out to the platform tool (`netsh`, `networksetup`, `nmcli`, `iwgetid`,
//! `termux-wifi-connectioninfo`) and keeps only a tiny summary. Everything is
//! optional: a machine without Wi-Fi simply reports `None`.

use std::process::Command;
use std::time::{Duration, Instant};

use sysinfo::Networks;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WifiInfo {
    /// Connected network name, empty when not associated.
    pub ssid: String,
    /// `connected`, `disconnected` or whatever the platform tool reports.
    pub state: String,
    /// Signal quality as reported (`90%`), when available.
    pub signal: Option<String>,
    /// OS interface name (`Wi-Fi`, `wlp2s0`, `en0`), used for traffic counters.
    pub interface: Option<String>,
    /// Received kilobits per second over the sampling window.
    pub rx_kbps: Option<u64>,
    /// Transmitted kilobits per second over the sampling window.
    pub tx_kbps: Option<u64>,
}

impl WifiInfo {
    /// `HomeNet · connected · 90% · rx 120 kbps · tx 30 kbps` for one-line
    /// panels. The traffic part is omitted when no counter was available.
    pub fn summary(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.ssid.is_empty() {
            parts.push(self.ssid.clone());
        }
        if !self.state.is_empty() {
            parts.push(self.state.clone());
        }
        if let Some(signal) = &self.signal {
            parts.push(signal.clone());
        }
        if let Some(traffic) = self.traffic() {
            parts.push(traffic);
        }
        if parts.is_empty() {
            "no Wi-Fi adapter".to_string()
        } else {
            parts.join(" · ")
        }
    }

    /// `rx 120 kbps · tx 30 kbps`, when both counters were sampled.
    pub fn traffic(&self) -> Option<String> {
        let (rx, tx) = (self.rx_kbps?, self.tx_kbps?);
        Some(format!("rx {rx} kbps · tx {tx} kbps"))
    }
}

/// Ask the platform for the current Wi-Fi association, then sample its traffic
/// for a quarter of a second. Never panics and never blocks for long: every
/// command is bounded by the OS handing us its output.
pub(crate) fn wifi_info() -> Option<WifiInfo> {
    let output = platform_command()?;
    let mut info = parse_platform_output(&output)?;
    let mut meter = TrafficMeter::default();
    // The first sample is the baseline; the second one a short moment later
    // turns the byte counters into a rate.
    meter.sample(info.interface.as_deref());
    if meter.armed() {
        std::thread::sleep(Duration::from_millis(250));
        if let Some((rx, tx)) = meter.sample(info.interface.as_deref()) {
            info.rx_kbps = Some(rx);
            info.tx_kbps = Some(tx);
        }
    }
    Some(info)
}

/// Turns interface byte counters into `rx`/`tx` kbps. Feed it two samples of
/// [`TrafficMeter::sample`]; a monitor can keep one meter across refreshes so
/// the rates describe the time since the previous frame.
#[derive(Default)]
pub(crate) struct TrafficMeter {
    last: Option<(Instant, u64, u64)>,
}

impl TrafficMeter {
    /// Record the current counters and return kbps since the previous sample
    /// (or `None` until a baseline exists or the interface is unknown).
    pub(crate) fn sample(&mut self, interface: Option<&str>) -> Option<(u64, u64)> {
        let (rx, tx) = interface_counters(interface)?;
        let now = Instant::now();
        let rates = self.last.and_then(|(at, prev_rx, prev_tx)| {
            let secs = now.duration_since(at).as_secs_f64();
            (secs >= 0.05).then(|| {
                (
                    kbps(rx.saturating_sub(prev_rx), secs),
                    kbps(tx.saturating_sub(prev_tx), secs),
                )
            })
        });
        self.last = Some((now, rx, tx));
        rates
    }

    /// True once a baseline sample found the counters.
    pub(crate) fn armed(&self) -> bool {
        self.last.is_some()
    }
}

/// Byte totals for the Wi-Fi interface. Uses the name the platform tool
/// reported, falling back to a wireless-looking interface name when it has
/// none. Returns `None` when no matching interface exists.
fn interface_counters(interface: Option<&str>) -> Option<(u64, u64)> {
    let networks = Networks::new_with_refreshed_list();
    let found = match interface {
        Some(want) => networks
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(want)),
        None => networks.iter().find(|(name, _)| looks_wireless(name)),
    }?;
    Some((found.1.total_received(), found.1.total_transmitted()))
}

fn looks_wireless(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("wl")
        || name.starts_with("wlan")
        || name.starts_with("wifi")
        || name.starts_with("wi-fi")
        || name == "en0"
        || name.contains("wireless")
}

fn kbps(bytes: u64, secs: f64) -> u64 {
    ((bytes as f64 * 8.0) / secs / 1000.0).round() as u64
}

fn platform_command() -> Option<String> {
    #[cfg(windows)]
    {
        run_capture("netsh", &["wlan", "show", "interfaces"])
    }
    #[cfg(target_os = "macos")]
    {
        run_capture("networksetup", &["-getairportnetwork", "en0"])
    }
    #[cfg(target_os = "android")]
    {
        run_capture("termux-wifi-connectioninfo", &[])
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        run_capture(
            "nmcli",
            &["-t", "-f", "ACTIVE,SSID,SIGNAL,DEVICE", "dev", "wifi"],
        )
        .or_else(|| run_capture("iwgetid", &["-r"]))
    }
    #[cfg(not(any(windows, target_os = "macos", unix)))]
    {
        None
    }
}

/// Run a program and return its stdout, or `None` when it is missing or fails.
fn run_capture(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Parse the platform output. Kept pure so the formats are unit-tested:
/// - `netsh wlan show interfaces` (`SSID : name`, `State : connected`, …)
/// - `nmcli -t` (`yes:HomeNet:90`)
/// - `networksetup` (`Current Wi-Fi Network: HomeNet`)
/// - `iwgetid -r` / `termux-wifi-connectioninfo` JSON (`"ssid": "HomeNet"`)
fn parse_platform_output(text: &str) -> Option<WifiInfo> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }

    // netsh: key/value lines with a colon separator.
    if let Some(info) = parse_netsh(trimmed) {
        return Some(info);
    }

    // nmcli terse mode: ACTIVE:SSID:SIGNAL, one line per AP.
    if let Some(info) = parse_nmcli(trimmed) {
        return Some(info);
    }

    // networksetup: `Current Wi-Fi Network: HomeNet`.
    if let Some(rest) = trimmed
        .lines()
        .find_map(|line| line.trim().strip_prefix("Current Wi-Fi Network:"))
    {
        let ssid = rest.trim().to_string();
        if !ssid.is_empty() {
            return Some(WifiInfo {
                ssid,
                state: "connected".to_string(),
                signal: None,
                interface: Some("en0".to_string()),
                rx_kbps: None,
                tx_kbps: None,
            });
        }
    }

    // JSON-ish output (`termux-wifi-connectioninfo`): pull "ssid" by hand.
    if let Some(ssid) = json_string_field(trimmed, "ssid") {
        return Some(WifiInfo {
            ssid,
            state: "connected".to_string(),
            signal: None,
            interface: None,
            rx_kbps: None,
            tx_kbps: None,
        });
    }

    // `iwgetid -r`: a bare SSID on one line.
    if !trimmed.contains(':') && !trimmed.contains(' ') && trimmed.len() <= 64 {
        return Some(WifiInfo {
            ssid: trimmed.to_string(),
            state: "connected".to_string(),
            signal: None,
            interface: None,
            rx_kbps: None,
            tx_kbps: None,
        });
    }
    None
}

fn parse_netsh(text: &str) -> Option<WifiInfo> {
    let mut ssid = String::new();
    let mut state = String::new();
    let mut signal = None;
    let mut interface = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim().to_string();
        match key.as_str() {
            "name" if interface.is_none() => interface = Some(value),
            "ssid" if ssid.is_empty() => ssid = value,
            "state" => state = value,
            "signal" => signal = Some(value),
            _ => {}
        }
    }
    if ssid.is_empty() && state.is_empty() {
        None
    } else {
        Some(WifiInfo {
            ssid,
            state,
            signal,
            interface,
            rx_kbps: None,
            tx_kbps: None,
        })
    }
}

fn parse_nmcli(text: &str) -> Option<WifiInfo> {
    let mut saw_row = false;
    for line in text.lines() {
        let mut parts = line.split(':');
        let active = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        // Only terse nmcli rows start with ACTIVE yes/no/*; anything else is a
        // different tool's output and must not be read as "disconnected".
        if !matches!(active.as_str(), "yes" | "no" | "*") {
            continue;
        }
        saw_row = true;
        let ssid = parts.next().unwrap_or("").trim();
        let signal = parts.next().map(str::trim).filter(|s| !s.is_empty());
        let device = parts.next().map(str::trim).filter(|s| !s.is_empty());
        if active == "yes" || active == "*" {
            if ssid.is_empty() {
                continue;
            }
            return Some(WifiInfo {
                ssid: ssid.to_string(),
                state: "connected".to_string(),
                signal: signal.map(|s| format!("{}%", s)),
                interface: device.map(str::to_string),
                rx_kbps: None,
                tx_kbps: None,
            });
        }
    }
    // Terse output with nothing active still tells us Wi-Fi exists.
    if saw_row {
        return Some(WifiInfo {
            ssid: String::new(),
            state: "disconnected".to_string(),
            signal: None,
            interface: None,
            rx_kbps: None,
            tx_kbps: None,
        });
    }
    None
}

fn json_string_field(text: &str, field: &str) -> Option<String> {
    let needle = format!("\"{}\"", field);
    let rest = text.split(&needle).nth(1)?;
    let rest = rest.split_once(':')?.1.trim_start();
    let rest = rest.strip_prefix('"')?;
    let value: String = rest.chars().take_while(|c| *c != '"').collect();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn netsh_output_is_parsed() {
        let text = "    Name                   : Wi-Fi\n    Description            : Intel Wireless\n    State                  : connected\n    SSID                   : HomeNet\n    Signal                 : 92%\n";
        let info = parse_platform_output(text).unwrap();
        assert_eq!(info.ssid, "HomeNet");
        assert_eq!(info.state, "connected");
        assert_eq!(info.signal.as_deref(), Some("92%"));
        assert_eq!(info.interface.as_deref(), Some("Wi-Fi"));
        assert_eq!(info.summary(), "HomeNet · connected · 92%");
    }

    #[test]
    fn nmcli_terse_output_is_parsed() {
        let info = parse_platform_output("no:Neighbour:40:wlan1\nyes:HomeNet:80:wlan0\n").unwrap();
        assert_eq!(info.ssid, "HomeNet");
        assert_eq!(info.signal.as_deref(), Some("80%"));
        assert_eq!(info.interface.as_deref(), Some("wlan0"));
        let idle = parse_platform_output("no:Neighbour:40:wlan1\n").unwrap();
        assert_eq!(idle.state, "disconnected");
    }

    #[test]
    fn traffic_is_appended_to_the_summary() {
        let mut info = parse_platform_output("yes:HomeNet:80:wlan0\n").unwrap();
        info.rx_kbps = Some(120);
        info.tx_kbps = Some(30);
        assert_eq!(info.traffic().as_deref(), Some("rx 120 kbps · tx 30 kbps"));
        assert_eq!(
            info.summary(),
            "HomeNet · connected · 80% · rx 120 kbps · tx 30 kbps"
        );
    }

    #[test]
    fn kbps_converts_bytes_over_a_window() {
        assert_eq!(kbps(125_000, 1.0), 1000);
        assert_eq!(kbps(31_250, 0.25), 1000);
        assert_eq!(kbps(0, 1.0), 0);
    }

    #[test]
    fn wireless_interfaces_are_recognised() {
        assert!(looks_wireless("Wi-Fi"));
        assert!(looks_wireless("wlp2s0"));
        assert!(looks_wireless("en0"));
        assert!(!looks_wireless("Ethernet"));
    }

    #[test]
    fn macos_json_and_bare_outputs_are_parsed() {
        let mac = parse_platform_output("Current Wi-Fi Network: HomeNet\n").unwrap();
        assert_eq!(mac.ssid, "HomeNet");
        let termux = parse_platform_output(r#"{"ssid":"HomeNet","ip":"10.0.0.5"}"#).unwrap();
        assert_eq!(termux.ssid, "HomeNet");
        let bare = parse_platform_output("HomeNet\n").unwrap();
        assert_eq!(bare.ssid, "HomeNet");
        assert!(parse_platform_output("").is_none());
    }
}
