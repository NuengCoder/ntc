//! OS-level TCP LISTEN detection for `scan port`.
//!
//! A TCP connect only proves that something answered on the address; a
//! firewall or port proxy can complete the handshake with no service behind
//! it. When the target is this machine the kernel already knows which sockets
//! are listening, so `scan port` checks every hit against that table:
//!
//! - Linux/Android: `/proc/net/tcp` and `/proc/net/tcp6` (state `0A`)
//! - Windows: `Get-NetTCPConnection -State Listen` through PowerShell, with
//!   `netstat -ano -p tcp` as the fallback (Windows 7)
//! - macOS/BSD: `netstat -an -p tcp`
//!
//! Nothing here needs elevation: the kernel tables and `netstat` are readable
//! by the current user.

use crate::shell::commands::builtin::nssh::nssh::scan as portscan;
use std::collections::BTreeSet;
use std::net::{IpAddr, ToSocketAddrs};
use sysinfo::{Networks, System};

#[cfg(any(
    windows,
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd"
))]
use std::process::Command;

/// PowerShell one-liner: one local port per line. The cmdlet returns objects,
/// so the state never depends on a translated `netstat` column.
#[cfg(windows)]
const LISTEN_SCRIPT: &str = "Get-NetTCPConnection -State Listen | ForEach-Object { $_.LocalPort }";

/// Every TCP port this machine is listening on, from the best table the
/// platform offers. `Err` means no table could be read, and callers fall back
/// to plain connect results.
pub fn local_listening_ports() -> Result<BTreeSet<u16>, String> {
    platform_listening_ports()
}

/// True when `host` names this machine: localhost, its hostname, a loopback
/// address, or one of the local interface addresses.
pub fn is_local_host(host: &str) -> bool {
    let name = host.trim().trim_matches(['[', ']']);
    if name.is_empty() {
        return true;
    }
    if matches!(
        name.to_ascii_lowercase().as_str(),
        "localhost" | "127.0.0.1" | "::1"
    ) {
        return true;
    }
    if System::host_name().is_some_and(|h| h.eq_ignore_ascii_case(name)) {
        return true;
    }
    let Ok(addrs) = (name, 0u16).to_socket_addrs() else {
        return false;
    };
    let locals = local_ips();
    addrs.into_iter().any(|addr| {
        let ip = addr.ip();
        ip.is_loopback() || locals.iter().any(|local| *local == ip)
    })
}

fn local_ips() -> Vec<IpAddr> {
    let networks = Networks::new_with_refreshed_list();
    let mut ips = Vec::new();
    for (_name, data) in &networks {
        for net in data.ip_networks() {
            ips.push(net.addr);
        }
    }
    ips
}

/// Drop every hit whose port the OS does not report as listening, and drop
/// address groups that end up empty so the table and the total stay honest.
pub fn retain_listening(
    swept: Vec<(IpAddr, Vec<portscan::ScanHit>)>,
    listening: &BTreeSet<u16>,
) -> Vec<(IpAddr, Vec<portscan::ScanHit>)> {
    swept
        .into_iter()
        .filter_map(|(ip, hits)| {
            let hits: Vec<_> = hits
                .into_iter()
                .filter(|hit| listening.contains(&hit.port))
                .collect();
            (!hits.is_empty()).then_some((ip, hits))
        })
        .collect()
}

/// Feed one table through every known parser. Each format's lines are
/// ignored by the parsers they do not match, so a platform can hand its table
/// over without naming the format.
fn collect_from_text(text: &str, ports: &mut BTreeSet<u16>) {
    ports.extend(parse_port_lines(text));
    ports.extend(parse_proc_net_tcp(text));
    ports.extend(parse_netstat_windows(text));
    ports.extend(parse_netstat_bsd(text));
}

/// One port per line (PowerShell output). Missing, blank or `0` lines are
/// skipped.
pub fn parse_port_lines(text: &str) -> BTreeSet<u16> {
    text.lines()
        .filter_map(|line| line.trim().parse::<u16>().ok())
        .filter(|port| *port != 0)
        .collect()
}

/// `/proc/net/tcp{,6}`: the state is column 3 (`0A` = LISTEN) and the local
/// port is the hex part after the colon of column 1.
pub fn parse_proc_net_tcp(text: &str) -> BTreeSet<u16> {
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 4 || fields[3] != "0A" {
                return None;
            }
            let (_, port) = fields[1].rsplit_once(':')?;
            u16::from_str_radix(port, 16).ok()
        })
        .collect()
}

/// Windows `netstat -ano -p tcp`: `TCP <local> <foreign> LISTENING <pid>`.
pub fn parse_netstat_windows(text: &str) -> BTreeSet<u16> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 4 || !fields[3].eq_ignore_ascii_case("LISTENING") {
                return None;
            }
            let (_, port) = fields[1].rsplit_once(':')?;
            port.parse().ok().filter(|port| *port != 0)
        })
        .collect()
}

/// BSD/macOS `netstat -an -p tcp`: the local address is column 4 and the port
/// follows its last dot (`127.0.0.1.5000`, `*.5000`, `::1.8080`).
pub fn parse_netstat_bsd(text: &str) -> BTreeSet<u16> {
    text.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 5 || !fields[fields.len() - 1].eq_ignore_ascii_case("LISTEN") {
                return None;
            }
            let (_, port) = fields[3].rsplit_once('.')?;
            port.parse().ok().filter(|port| *port != 0)
        })
        .collect()
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn platform_listening_ports() -> Result<BTreeSet<u16>, String> {
    let mut ports = BTreeSet::new();
    let mut read = false;
    for path in ["/proc/net/tcp", "/proc/net/tcp6"] {
        if let Ok(text) = std::fs::read_to_string(path) {
            read = true;
            collect_from_text(&text, &mut ports);
        }
    }
    if read {
        Ok(ports)
    } else {
        Err("cannot read /proc/net/tcp".to_string())
    }
}

#[cfg(windows)]
fn platform_listening_ports() -> Result<BTreeSet<u16>, String> {
    let mut ports = BTreeSet::new();
    for exe in ["powershell", "pwsh"] {
        if let Ok(out) = run(
            exe,
            &["-NoProfile", "-NonInteractive", "-Command", LISTEN_SCRIPT],
        ) {
            collect_from_text(&out, &mut ports);
            return Ok(ports);
        }
    }
    // Windows 7 has no Get-NetTCPConnection.
    let out = run("netstat", &["-ano", "-p", "tcp"])?;
    collect_from_text(&out, &mut ports);
    if ports.is_empty() {
        return Err("netstat reported no listening TCP sockets".to_string());
    }
    Ok(ports)
}

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd"
))]
fn platform_listening_ports() -> Result<BTreeSet<u16>, String> {
    let out = run("netstat", &["-an", "-p", "tcp"])?;
    let mut ports = BTreeSet::new();
    collect_from_text(&out, &mut ports);
    if ports.is_empty() {
        return Err("netstat reported no listening TCP sockets".to_string());
    }
    Ok(ports)
}

#[cfg(not(any(
    windows,
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd"
)))]
fn platform_listening_ports() -> Result<BTreeSet<u16>, String> {
    Err("listening-socket detection is not supported on this platform".to_string())
}

/// Run a helper binary without flashing a console window on Windows.
#[cfg(any(
    windows,
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd"
))]
fn run(exe: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("cannot run {}: {}", exe, e))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let detail = stderr.trim();
        return Err(if detail.is_empty() {
            format!("{} exited with {}", exe, out.status)
        } else {
            format!("{} exited with {}: {}", exe, out.status, detail)
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ports(list: &[u16]) -> BTreeSet<u16> {
        list.iter().copied().collect()
    }

    #[test]
    fn proc_table_keeps_only_listen_rows() {
        let text = "\
  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 1 1
   1: 00000000:0016 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 2 1
   2: 0100007F:1F90 0100007F:9C40 01 00000000:00000000 00:00000000 00000000  1000        0 3 1
   3: [::]:0050 00000000:0000 06 00000000:00000000 00:00000000 00000000     0        0 4 1
";
        assert_eq!(parse_proc_net_tcp(text), ports(&[22, 8080]));
    }

    #[test]
    fn windows_netstat_keeps_listen_rows() {
        let text = "\
Active Connections

  Proto  Local Address          Foreign Address        State           PID
  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1234
  TCP    127.0.0.1:8080         0.0.0.0:0              LISTENING       5678
  TCP    [::]:445               [::]:0                 LISTENING       4
  TCP    127.0.0.1:50000        127.0.0.1:8080         ESTABLISHED     5678
";
        assert_eq!(parse_netstat_windows(text), ports(&[135, 445, 8080]));
    }

    #[test]
    fn bsd_netstat_keeps_listen_rows() {
        let text = "\
Active Internet connections (including servers)
Proto Recv-Q Send-Q  Local Address          Foreign Address        (state)
tcp4       0      0  127.0.0.1.5000         *.*                    LISTEN
tcp6       0      0  ::1.8080               *.*                    LISTEN
tcp4       0      0  *.22                   *.*                    LISTEN
tcp4       0      0  127.0.0.1.50000        127.0.0.1.5000         ESTABLISHED
";
        assert_eq!(parse_netstat_bsd(text), ports(&[22, 5000, 8080]));
    }

    #[test]
    fn powershell_port_lines_skip_zero_and_noise() {
        assert_eq!(
            parse_port_lines("135\n8080\n\n0\nnot a port\n"),
            ports(&[135, 8080])
        );
    }

    #[test]
    fn collecting_text_ignores_foreign_formats() {
        let mut out = BTreeSet::new();
        // A Windows table fed through the BSD parser (and back) adds nothing
        // twice: each parser only accepts its own shape.
        collect_from_text(
            "  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1234\n",
            &mut out,
        );
        assert_eq!(out, ports(&[135]));
    }

    #[test]
    fn retain_listening_drops_unverified_hits() {
        let hit = |port: u16| portscan::ScanHit {
            port,
            service: portscan::service_name(port).unwrap_or("unknown"),
        };
        let swept = vec![
            ("127.0.0.1".parse().unwrap(), vec![hit(135), hit(9999)]),
            ("::1".parse().unwrap(), vec![hit(1234)]),
        ];
        let kept = retain_listening(swept, &ports(&[135]));
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].0.to_string(), "127.0.0.1");
        assert_eq!(kept[0].1.len(), 1);
        assert_eq!(kept[0].1[0].port, 135);
    }

    #[test]
    fn detects_local_hosts() {
        assert!(is_local_host("localhost"));
        assert!(is_local_host("127.0.0.1"));
        assert!(is_local_host("::1"));
        // TEST-NET-1 can never be a local interface address.
        assert!(!is_local_host("192.0.2.1"));
    }
}
