//! Shared TCP sweep helpers for `scan port`.
//!
//! - [`sweep_hosts`] — parallel TCP connect sweep with per-IP results
//!   (unlike `nssh::scan::scan_ports`, which collapses by port).
//! - [`sweep_hosts_async`] — same over tokio with hundreds of
//!   in-flight connects: what makes `--all` (65K ports) feasible.
//!   Progress + streaming callbacks keep big sweeps visibly alive.

use rayon::prelude::*;
use std::net::{IpAddr, SocketAddr, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub mod listen;
pub mod webpath;

/// Max concurrent in-flight TCP connects for async sweeps.
/// Rayon's CPU-count parallelism is what makes `--all` take forever
/// (65K ports × 800ms ÷ ~12 threads); 512-wide async I/O fixes it.
pub const SCAN_CONCURRENCY: usize = 512;

/// Ports above this count get the fast default timeout unless the
/// user passed `--timeout` explicitly (full sweeps shouldn't pay the
/// interactive 800ms per filtered port).
pub const FAST_TIMEOUT_ABOVE: usize = 2000;
/// Fast default timeout for huge sweeps (explicit `--timeout` wins).
pub const FAST_TIMEOUT_MS: u64 = 300;

/// Thousands-separated counter for progress lines (`12340` →
/// `"12,340"`). Pure.
pub fn fmt_count(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Shared progress state for big sweeps: one `\r` line repainted at
/// most every 250ms, so 65K completions don't spam the terminal.
/// Thread-safe; `tick` is called once per finished probe.
///
/// The progress line is scaffolding, not output: the finished line is
/// *erased*, never newline-terminated, so only the caller's own results
/// remain on screen.
pub struct SweepProgress {
    label: String,
    total: usize,
    done: AtomicUsize,
    open: AtomicUsize,
    /// JSON mode: record counters but never paint, so stdout stays clean.
    silent: bool,
    state: Mutex<ProgressPaint>,
}

/// Paint bookkeeping behind the progress lock.
struct ProgressPaint {
    last_print: Instant,
    /// Visible width of the currently displayed progress line.
    last_len: usize,
}

/// Render the progress line text (no carriage return, no padding).
/// Pure for testability.
fn render_progress(label: &str, done: usize, total: usize, open: usize) -> String {
    let pct = done * 100 / total.max(1);
    crate::t!(
        "cmd.scan.progress",
        label,
        fmt_count(done),
        fmt_count(total),
        pct,
        open
    )
}

/// Erase sequence for a progress line of `len` visible chars.
fn erase_seq(len: usize) -> String {
    format!("\r{}\r", " ".repeat(len))
}

impl SweepProgress {
    pub fn new(label: String, total: usize) -> Self {
        Self::with_paint(label, total, true)
    }

    /// Progress sink for `--json`: counts stay correct, nothing is printed.
    pub fn silent(label: String, total: usize) -> Self {
        Self::with_paint(label, total, false)
    }

    fn with_paint(label: String, total: usize, paint: bool) -> Self {
        Self {
            label,
            total,
            done: AtomicUsize::new(0),
            open: AtomicUsize::new(0),
            silent: !paint,
            state: Mutex::new(ProgressPaint {
                last_print: Instant::now(),
                last_len: 0,
            }),
        }
    }

    /// Record one finished probe (`hit` = port open). Repaints the
    /// progress line throttled; always updates the counters. When the
    /// last probe lands the line is erased — no 100% artifact stays.
    pub fn tick(&self, hit: bool) {
        let done = self.done.fetch_add(1, Ordering::Relaxed) + 1;
        if hit {
            self.open.fetch_add(1, Ordering::Relaxed);
        }
        if self.silent {
            return;
        }
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let finished = done >= self.total;
        if finished {
            if st.last_len > 0 {
                print!("{}", erase_seq(st.last_len));
                use std::io::Write;
                let _ = std::io::stdout().flush();
                st.last_len = 0;
            }
            return;
        }
        if st.last_print.elapsed() < Duration::from_millis(250) {
            return;
        }
        st.last_print = Instant::now();
        let line = render_progress(
            &self.label,
            done,
            self.total,
            self.open.load(Ordering::Relaxed),
        );
        st.last_len = line.chars().count();
        print!("\r{}", line);
        use std::io::Write;
        let _ = std::io::stdout().flush();
    }
}

/// Parallel TCP connect sweep: every (ip, port) pair probed with
/// `connect_timeout`; results grouped per IP, ports sorted.
/// Hosts with no open ports are omitted (ARP union adds them back).
#[allow(dead_code)] // exercised by tests
pub fn sweep_hosts(
    ips: &[IpAddr],
    ports: &[u16],
    timeout: Duration,
) -> Vec<(
    IpAddr,
    Vec<crate::shell::commands::builtin::nssh::nssh::scan::ScanHit>,
)> {
    use std::collections::BTreeMap;
    let probes: Vec<(IpAddr, u16)> = ips
        .iter()
        .flat_map(|ip| ports.iter().map(|p| (*ip, *p)))
        .collect();
    let hits: Vec<(
        IpAddr,
        crate::shell::commands::builtin::nssh::nssh::scan::ScanHit,
    )> = probes
        .par_iter()
        .filter_map(|(ip, port)| {
            let addr = SocketAddr::new(*ip, *port);
            TcpStream::connect_timeout(&addr, timeout).ok().map(|_| {
                (
                    *ip,
                    crate::shell::commands::builtin::nssh::nssh::scan::ScanHit {
                        port: *port,
                        service: crate::shell::commands::builtin::nssh::nssh::scan::service_name(
                            *port,
                        )
                        .unwrap_or("unknown"),
                    },
                )
            })
        })
        .collect();
    let mut by_ip: BTreeMap<
        IpAddr,
        Vec<crate::shell::commands::builtin::nssh::nssh::scan::ScanHit>,
    > = BTreeMap::new();
    for (ip, hit) in hits {
        by_ip.entry(ip).or_default().push(hit);
    }
    let mut out: Vec<(
        IpAddr,
        Vec<crate::shell::commands::builtin::nssh::nssh::scan::ScanHit>,
    )> = by_ip.into_iter().collect();
    for (_, v) in out.iter_mut() {
        v.sort_by_key(|h| h.port);
        v.dedup_by_key(|h| h.port);
    }
    out
}

/// Async variant of [`sweep_hosts`]: tokio connects capped by a
/// semaphore (`concurrency`, e.g. [`SCAN_CONCURRENCY`]), so tens of
/// thousands of probes finish in minutes instead of hours.
/// `on_hit` fires per open port from the single collector task (safe
/// to print from — no interleaving); `progress.tick(hit)` drives the
/// shared progress line. Results identical in shape to the sync sweep.
pub fn sweep_hosts_async(
    ips: &[IpAddr],
    ports: &[u16],
    timeout: Duration,
    concurrency: usize,
    progress: &SweepProgress,
    on_hit: impl Fn(IpAddr, u16),
) -> Vec<(
    IpAddr,
    Vec<crate::shell::commands::builtin::nssh::nssh::scan::ScanHit>,
)> {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use tokio::sync::Semaphore;

    if ips.is_empty() || ports.is_empty() {
        return Vec::new();
    }
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("scan runtime");
    rt.block_on(async {
        let sem = Arc::new(Semaphore::new(concurrency.max(1)));
        let mut set = tokio::task::JoinSet::new();
        for ip in ips {
            for port in ports {
                let permit = sem.clone().acquire_owned().await.expect("semaphore");
                let addr = SocketAddr::new(*ip, *port);
                let (ip, port) = (*ip, *port);
                set.spawn(async move {
                    let _permit = permit;
                    let r =
                        tokio::time::timeout(timeout, tokio::net::TcpStream::connect(addr)).await;
                    matches!(r, Ok(Ok(_))).then_some((ip, port))
                });
            }
        }
        let mut by_ip: BTreeMap<
            IpAddr,
            Vec<crate::shell::commands::builtin::nssh::nssh::scan::ScanHit>,
        > = BTreeMap::new();
        while let Some(res) = set.join_next().await {
            match res {
                Ok(Some((ip, port))) => {
                    progress.tick(true);
                    on_hit(ip, port);
                    by_ip.entry(ip).or_default().push(
                        crate::shell::commands::builtin::nssh::nssh::scan::ScanHit {
                            port,
                            service:
                                crate::shell::commands::builtin::nssh::nssh::scan::service_name(
                                    port,
                                )
                                .unwrap_or("unknown"),
                        },
                    );
                }
                _ => {
                    progress.tick(false);
                }
            }
        }
        let mut out: Vec<(
            IpAddr,
            Vec<crate::shell::commands::builtin::nssh::nssh::scan::ScanHit>,
        )> = by_ip.into_iter().collect();
        for (_, v) in out.iter_mut() {
            v.sort_by_key(|h| h.port);
            v.dedup_by_key(|h| h.port);
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_finds_local_listener_per_ip() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let ips = vec!["127.0.0.1".parse().unwrap()];
        let out = sweep_hosts(&ips, &[port], Duration::from_secs(2));
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0.to_string(), "127.0.0.1");
        assert_eq!(out[0].1.len(), 1);
        assert_eq!(out[0].1[0].port, port);
        let _ = listener;
    }

    #[test]
    fn sweep_omits_silent_hosts() {
        let ips = vec!["127.0.0.1".parse().unwrap()];
        let out = sweep_hosts(&ips, &[1], Duration::from_millis(300));
        assert!(out.is_empty());
    }

    #[test]
    fn fmt_count_separates_thousands() {
        assert_eq!(fmt_count(0), "0");
        assert_eq!(fmt_count(999), "999");
        assert_eq!(fmt_count(1000), "1,000");
        assert_eq!(fmt_count(12340), "12,340");
        assert_eq!(fmt_count(65535), "65,535");
        assert_eq!(fmt_count(1234567), "1,234,567");
    }

    #[test]
    fn progress_counts_every_probe() {
        let progress = SweepProgress::new("test".to_string(), 5);
        for hit in [true, false, true, false, false] {
            progress.tick(hit);
        }
        assert_eq!(progress.done.load(Ordering::Relaxed), 5);
        assert_eq!(progress.open.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn progress_line_renders_without_newline() {
        // render_progress is pure text (the \r wrapping lives in tick);
        // erase_seq must exactly cover it so no ghost chars survive.
        let line = render_progress("h", 12340, 65535, 7);
        assert!(!line.contains('\n') && !line.contains('\r'));
        let erased = erase_seq(line.chars().count());
        assert!(erased.starts_with('\r') && erased.ends_with('\r'));
        assert_eq!(erased.chars().count(), line.chars().count() + 2);
        assert!(erased[1..erased.len() - 1].chars().all(|c| c == ' '));
    }

    #[test]
    fn async_sweep_finds_local_listener() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let ips = vec!["127.0.0.1".parse().unwrap()];
        let progress = SweepProgress::new("test".to_string(), 1);
        let out = sweep_hosts_async(
            &ips,
            &[port],
            Duration::from_secs(2),
            64,
            &progress,
            |_, _| {},
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].1.len(), 1);
        assert_eq!(out[0].1[0].port, port);
        assert_eq!(progress.done.load(Ordering::Relaxed), 1);
        assert_eq!(progress.open.load(Ordering::Relaxed), 1);
        let _ = listener;
    }

    #[test]
    fn async_sweep_silent_on_closed() {
        let ips = vec!["127.0.0.1".parse().unwrap()];
        let progress = SweepProgress::new("test".to_string(), 1);
        let out = sweep_hosts_async(
            &ips,
            &[1],
            Duration::from_millis(300),
            64,
            &progress,
            |_, _| {},
        );
        assert!(out.is_empty());
        assert_eq!(progress.done.load(Ordering::Relaxed), 1);
        assert_eq!(progress.open.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn async_sweep_empty_inputs_short_circuit() {
        let progress = SweepProgress::new("test".to_string(), 0);
        let ips: Vec<IpAddr> = Vec::new();
        let out = sweep_hosts_async(
            &ips,
            &[80],
            Duration::from_secs(1),
            64,
            &progress,
            |_, _| {},
        );
        assert!(out.is_empty());
        assert_eq!(
            sweep_hosts_async(
                &["127.0.0.1".parse().unwrap()],
                &[],
                Duration::from_secs(1),
                64,
                &progress,
                |_, _| {}
            )
            .len(),
            0
        );
    }
}
