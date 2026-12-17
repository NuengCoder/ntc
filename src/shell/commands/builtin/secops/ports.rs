//! Port enumeration and analysis.
//!
//! Windows: `netstat -ano` plus sysinfo for the process name.
//! Linux: `ss -tulpn`, then `netstat -tulpn` when `ss` is missing.
//! macOS: `lsof -nP -iTCP -sTCP:LISTEN` plus `-iUDP`.

use super::{util, Section};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Listener {
    proto: String,
    local: String,
    state: String,
    pid: Option<u32>,
    process: String,
}

impl Listener {
    pub(super) fn port(&self) -> Option<u16> {
        self.local
            .rsplit(':')
            .next()
            .and_then(|port| port.parse::<u16>().ok())
    }

    /// Bound to every interface, not just loopback.
    pub(super) fn exposed(&self) -> bool {
        self.local.starts_with("0.0.0.0:")
            || self.local.starts_with("*:")
            || self.local.starts_with("[::]:")
            || self.local.starts_with(":::")
            || self.local.starts_with("*.")
    }
}

/// Every listening TCP socket and every bound UDP socket.
pub(super) fn listeners() -> Result<Vec<Listener>, String> {
    if cfg!(windows) {
        let text = util::run("netstat", &["-ano"])?;
        let mut list = parse_netstat_windows(&text);
        fill_process_names(&mut list);
        Ok(list)
    } else if cfg!(target_os = "linux") {
        if which::which("ss").is_ok() {
            let text = util::run("ss", &["-tulpn"])?;
            Ok(parse_ss(&text))
        } else if which::which("netstat").is_ok() {
            let text = util::run("netstat", &["-tulpn"])?;
            Ok(parse_netstat_linux(&text))
        } else {
            Err("No socket tool found. Install iproute2 (ss) or net-tools (netstat).".to_string())
        }
    } else if cfg!(target_os = "macos") {
        let mut list = Vec::new();
        if let Ok(text) = util::run("lsof", &["-nP", "-iTCP", "-sTCP:LISTEN"]) {
            list.extend(parse_lsof(&text, "tcp"));
        }
        if let Ok(text) = util::run("lsof", &["-nP", "-iUDP"]) {
            list.extend(parse_lsof(&text, "udp"));
        }
        if list.is_empty() {
            return Err("lsof reported no listening sockets (run `netstat -an -p tcp` to check manually).".to_string());
        }
        Ok(list)
    } else {
        Err("Port enumeration is not supported on this platform.".to_string())
    }
}

pub(super) fn sections() -> Vec<Section> {
    let title = "Port Enumeration & Analysis";
    let mut listeners = match listeners() {
        Ok(list) => list,
        Err(error) => return vec![Section::new(title, vec![error])],
    };
    listeners.sort_by_key(|listener| (listener.port().unwrap_or(0), listener.proto.clone()));

    let mut lines = Vec::new();
    lines.push(format!(
        "{:<6} {:<26} {:<9} {:<7} {}",
        "PROTO", "LOCAL", "STATE", "PID", "PROCESS"
    ));
    for listener in listeners.iter().take(200) {
        lines.push(format!(
            "{:<6} {:<26} {:<9} {:<7} {}",
            listener.proto,
            listener.local,
            listener.state,
            listener
                .pid
                .map(|pid| pid.to_string())
                .unwrap_or_else(|| "-".to_string()),
            if listener.process.is_empty() {
                "-"
            } else {
                &listener.process
            }
        ));
    }
    if listeners.len() > 200 {
        lines.push(format!("... {} more listener(s)", listeners.len() - 200));
    }

    let exposed = listeners.iter().filter(|listener| listener.exposed()).count();
    let mut risky: Vec<String> = listeners
        .iter()
        .filter_map(|listener| {
            let port = listener.port()?;
            risky_service(port).map(|service| format!("{} {}", port, service))
        })
        .collect();
    // The same port can be listed once per bound address and address family.
    risky.sort();
    risky.dedup();

    lines.push(String::new());
    lines.push(format!(
        "Total: {} listener(s); {} bound to all interfaces.",
        listeners.len(),
        exposed
    ));
    if risky.is_empty() {
        lines.push("Risky ports: none of the well-known insecure ports are listening.".to_string());
    } else {
        lines.push(format!("Risky ports: {}.", risky.join(", ")));
    }

    vec![Section::new(title, lines)]
}

fn risky_service(port: u16) -> Option<&'static str> {
    Some(match port {
        21 => "ftp",
        23 => "telnet",
        135 => "rpc",
        139 => "netbios",
        445 => "smb",
        1433 => "mssql",
        3306 => "mysql",
        3389 => "rdp",
        5432 => "postgres",
        5900 => "vnc",
        6379 => "redis",
        27017 => "mongodb",
        _ => return None,
    })
}

/// Windows `netstat -ano`: TCP rows must be LISTENING; UDP rows are bound
/// sockets without a connection state.
pub(super) fn parse_netstat_windows(text: &str) -> Vec<Listener> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 4 {
                return None;
            }
            let proto = fields[0].to_ascii_lowercase();
            if proto != "tcp" && proto != "udp" {
                return None;
            }
            let state = if proto == "tcp" {
                if !fields[3].eq_ignore_ascii_case("LISTENING") {
                    return None;
                }
                "LISTEN".to_string()
            } else {
                "UNCONN".to_string()
            };
            Some(Listener {
                proto,
                local: fields[1].to_string(),
                state,
                pid: fields.last().and_then(|pid| pid.parse::<u32>().ok()),
                process: String::new(),
            })
        })
        .collect()
}

/// `ss -tulpn`: Netid State Recv-Q Send-Q Local Peer Process.
pub(super) fn parse_ss(text: &str) -> Vec<Listener> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 5 || fields[0].eq_ignore_ascii_case("Netid") {
                return None;
            }
            let proto = fields[0].to_ascii_lowercase();
            if proto != "tcp" && proto != "udp" {
                return None;
            }
            let state = if proto == "tcp" {
                if !fields[1].eq_ignore_ascii_case("LISTEN") {
                    return None;
                }
                "LISTEN".to_string()
            } else {
                "UNCONN".to_string()
            };
            let rest = fields[5..].join(" ");
            let (process, pid) = parse_process_tag(&rest);
            Some(Listener {
                proto,
                local: fields[4].to_string(),
                state,
                pid,
                process,
            })
        })
        .collect()
}

fn parse_process_tag(text: &str) -> (String, Option<u32>) {
    let pid = text
        .split("pid=")
        .nth(1)
        .and_then(|rest| {
            rest.chars()
                .take_while(|ch| ch.is_ascii_digit())
                .collect::<String>()
                .parse::<u32>()
                .ok()
        });
    let process = text
        .split("users:((\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or("")
        .to_string();
    (process, pid)
}

/// `netstat -tulpn` (net-tools): tcp 0 0 LOCAL PEER LISTEN PID/NAME.
pub(super) fn parse_netstat_linux(text: &str) -> Vec<Listener> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 4 {
                return None;
            }
            let proto = fields[0].to_ascii_lowercase();
            if proto != "tcp" && proto != "udp" {
                return None;
            }
            let state = if proto == "tcp" {
                if fields.get(5).map_or(true, |state| !state.eq_ignore_ascii_case("LISTEN")) {
                    return None;
                }
                "LISTEN".to_string()
            } else {
                "UNCONN".to_string()
            };
            let (pid, process) = fields
                .last()
                .filter(|token| token.contains('/'))
                .map(|token| {
                    let (pid, name) = token.split_once('/').unwrap_or(("", token));
                    (
                        pid.parse::<u32>().ok(),
                        name.to_string(),
                    )
                })
                .unwrap_or((None, String::new()));
            Some(Listener {
                proto,
                local: fields[3].to_string(),
                state,
                pid,
                process,
            })
        })
        .collect()
}

/// `lsof -nP`: COMMAND PID USER FD TYPE DEVICE SIZE/OFF NODE NAME.
pub(super) fn parse_lsof(text: &str, proto: &str) -> Vec<Listener> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 9 || fields[0].eq_ignore_ascii_case("COMMAND") {
                return None;
            }
            let local = fields
                .iter()
                .skip(8)
                .find(|token| token.contains(':'))?
                .replace("(LISTEN)", "");
            Some(Listener {
                proto: proto.to_string(),
                local,
                state: if proto == "tcp" { "LISTEN" } else { "UNCONN" }.to_string(),
                pid: fields[1].parse::<u32>().ok(),
                process: fields[0].to_string(),
            })
        })
        .collect()
}

#[cfg(windows)]
fn fill_process_names(list: &mut [Listener]) {
    let mut sys = sysinfo::System::new();
    sys.refresh_all();
    for listener in list.iter_mut() {
        if let Some(pid) = listener.pid {
            if let Some(process) = sys.process(sysinfo::Pid::from_u32(pid)) {
                listener.process = process.name().to_string_lossy().to_string();
            }
        }
    }
}

#[cfg(not(windows))]
fn fill_process_names(_list: &mut [Listener]) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_netstat_keeps_listen_and_udp_rows() {
        let text = "\
  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1234
  TCP    127.0.0.1:8080         127.0.0.1:50000        ESTABLISHED     5678
  UDP    0.0.0.0:500            *:*                                    4321
";
        let list = parse_netstat_windows(text);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].local, "0.0.0.0:135");
        assert!(list[0].exposed());
        assert_eq!(list[1].pid, Some(4321));
    }

    #[test]
    fn ss_rows_parse_state_process_and_pid() {
        let text = "\
Netid State  Recv-Q Send-Q Local Address:Port Peer Address:Port Process
tcp   LISTEN 0      128    0.0.0.0:22         0.0.0.0:*         users:((\"sshd\",pid=800,fd=3))
udp   UNCONN 0      0      127.0.0.1:68       0.0.0.0:*         users:((\"dhclient\",pid=700,fd=6))
";
        let list = parse_ss(text);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].process, "sshd");
        assert_eq!(list[0].pid, Some(800));
        assert!(list[0].exposed());
        assert!(!list[1].exposed());
    }

    #[test]
    fn lsof_rows_keep_local_address() {
        let text = "\
COMMAND   PID USER   FD   TYPE DEVICE SIZE/OFF NODE NAME
node     1234 user   23u  IPv4 0x123      0t0  TCP *:3000 (LISTEN)
";
        let list = parse_lsof(text, "tcp");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].local, "*:3000");
        assert_eq!(list[0].port(), Some(3000));
    }

    #[test]
    fn linux_netstat_keeps_listeners() {
        let text = "\
tcp        0      0 0.0.0.0:22              0.0.0.0:*               LISTEN      800/sshd
udp        0      0 127.0.0.1:68            0.0.0.0:*                           700/dhclient
";
        let list = parse_netstat_linux(text);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].process, "sshd");
        assert_eq!(list[1].port(), Some(68));
    }

    #[test]
    fn risky_services_are_flagged_on_any_interface() {
        assert_eq!(risky_service(445), Some("smb"));
        assert_eq!(risky_service(8080), None);
    }
}
