//! ffprobe-backed metadata for `nms`.
//!
//! `rodio`/symphonia only carries a few demuxers: it refuses an ordinary
//! `.mp4` and has no demuxer at all for `.mkv`, `.webm`, `.avi`, `.mov` or
//! `.wmv`. For duration filtering, `nms` asks ffprobe about those containers
//! instead. No audio device is touched; ffprobe is a plain subprocess.
//!
//! The binaries are looked up on `PATH` first, then in the `ntpkg` package
//! directory, so `ntpkg install ffmpeg` is enough on a machine with no
//! system-wide ffmpeg.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

/// Name of the executable to look for on this platform.
fn exe_name(stem: &str) -> String {
    #[cfg(windows)]
    {
        format!("{}.exe", stem)
    }
    #[cfg(not(windows))]
    {
        stem.to_string()
    }
}

/// Locate an ffmpeg-family binary: `PATH` first, then an ntpkg install.
///
/// ntpkg unpacks ffmpeg into `<packages>/ffmpeg/<version>/` (with a `bin`
/// subdir off Windows), so both layouts are checked, newest version first.
pub fn binary(stem: &str) -> Option<PathBuf> {
    if let Ok(path) = which::which(stem) {
        return Some(path);
    }
    let root = crate::shell::commands::builtin::ntpkg::ntpkg::types::package_dir().join("ffmpeg");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&root)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    // `latest` (what ntpkg installs for ffmpeg) sorts after the numbered
    // dirs, and reversing puts numbered versions newest-first too.
    versions.sort();
    versions.reverse();
    for dir in versions {
        for base in [dir.clone(), dir.join("bin")] {
            let candidate = base.join(exe_name(stem));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// True when an ffprobe binary is reachable.
#[allow(dead_code)] // exercised by tests
pub fn is_available() -> bool {
    binary("ffprobe").is_some()
}

/// What ffprobe learned about a media file.
#[derive(Debug, Clone, Copy)]
pub struct Probe {
    /// The ffprobe run itself succeeded (a missing ffprobe is `None` overall).
    #[allow(dead_code)] // read in tests
    pub probed: bool,
    /// Total duration, when the container exposes one.
    pub duration: Option<Duration>,
}

/// Read the duration of `path` with ffprobe.
///
/// Best-effort: `None` when ffprobe is unavailable or failed.
pub fn probe(path: &Path) -> Option<Probe> {
    let ffprobe = binary("ffprobe")?;
    let out = Command::new(&ffprobe)
        .arg("-v")
        .arg("error")
        .arg("-show_entries")
        .arg("format=duration")
        .arg("-of")
        .arg("default=noprint_wrappers=1")
        .arg("--")
        .arg(path)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Some(parse_probe(&text))
}

/// Interpret `ffprobe -show_entries format=duration` output.
fn parse_probe(text: &str) -> Probe {
    let mut duration = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("duration=") {
            // `N/A` (headerless streams) simply leaves the duration unset.
            if let Ok(secs) = rest.parse::<f64>() {
                duration = Duration::try_from_secs_f64(secs).ok();
            }
        }
    }
    Probe {
        probed: true,
        duration,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_lookup_never_panics() {
        // Whatever the host has installed, the lookup is a plain Option.
        let _ = binary("ffmpeg");
        let _ = is_available();
    }

    #[test]
    fn probe_of_missing_file_is_none() {
        assert!(probe(Path::new("ntc-definitely-missing.mp4")).is_none());
    }

    #[test]
    fn format_names_are_correct_for_platform() {
        let name = exe_name("ffmpeg");
        #[cfg(windows)]
        assert_eq!(name, "ffmpeg.exe");
        #[cfg(not(windows))]
        assert_eq!(name, "ffmpeg");
    }

    #[test]
    fn probe_output_reads_duration() {
        let p = parse_probe("duration=3.800000\n");
        assert!(p.probed);
        assert_eq!(p.duration, Some(Duration::from_millis(3800)));
    }

    #[test]
    fn probe_output_handles_unmeasured_files() {
        let p = parse_probe("duration=N/A\n");
        assert_eq!(p.duration, None);
        let p = parse_probe("");
        assert_eq!(p.duration, None);
    }
}
