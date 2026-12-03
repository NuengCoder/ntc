//! `nms` — NTC Music: a media scanner for audio and video files.
//!
//! ```text
//! ntc [project]> nms scan -d 2 -s            # list audio + video files
//! ntc [project]> nms scan -l 1mn             # only media longer than 1 minute
//! ```
//!
//! `nms` no longer plays sound. Playback pulled in a platform audio backend
//! (`cpal` → WASAPI/mmdevapi on Windows, ALSA on Linux); the WASAPI path needs
//! `ActivateAudioInterfaceAsync`, which Windows 7 does not export. Scanning is
//! pure metadata work, so it stays available on Windows 7 without any audio
//! device libraries.
//!
//! - [`duration`] probes file length without decoding samples.
//! - [`ffmpeg`] is the metadata fallback for containers the native probe
//!   cannot read.
//! - [`scan`] walks the current directory for media.

pub mod duration;
pub mod ffmpeg;
pub mod scan;

use std::time::Duration;

/// Extensions scanned as audio.
pub const AUDIO_EXTS: &[&str] = &[
    "mp3", "wav", "wave", "flac", "m4a", "aac", "ogg", "oga", "opus", "wma", "aiff", "aif", "aifc",
    "mka", "weba", "mp4a",
];

/// Video extensions scanned for media.
///
/// Note: `.ts` (MPEG transport stream) is intentionally *not* listed — it is
/// far more commonly TypeScript source, so treating it as media would confuse
/// `nms scan`. `.m2ts` and `.mts` are unambiguous and stay.
pub const VIDEO_EXTS: &[&str] = &[
    "mp4", "m4v", "mkv", "webm", "mov", "avi", "mpg", "mpeg", "mpe", "wmv", "flv", "f4v", "3gp",
    "3g2", "m2ts", "mts", "ogv", "vob", "divx",
];

/// All scanned extensions (audio first, then video), without dots.
pub fn all_extensions() -> Vec<String> {
    AUDIO_EXTS
        .iter()
        .chain(VIDEO_EXTS.iter())
        .map(|s| s.to_string())
        .collect()
}

/// Parse a human duration like `25s`, `1mn` (one minute) or `1h` (one hour).
///
/// Accepted units: `s`/`sec`/`secs` (seconds), `mn`/`m`/`min`/`mins` (minutes),
/// `h`/`hr`/`hrs` (hours). A bare number is read as seconds. Units are
/// case-insensitive and decimals are allowed (`1.5mn`). Returns `None` for
/// empty, malformed, negative or overflowing input.
pub fn parse_duration(input: &str) -> Option<Duration> {
    let s = input.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    // Longer suffixes are matched first so `1min` is not read as `1mi` + `n`.
    let (num_str, mult) = if let Some(r) = s.strip_suffix("mins") {
        (r, 60.0)
    } else if let Some(r) = s.strip_suffix("min") {
        (r, 60.0)
    } else if let Some(r) = s.strip_suffix("mn") {
        (r, 60.0)
    } else if let Some(r) = s.strip_suffix("secs") {
        (r, 1.0)
    } else if let Some(r) = s.strip_suffix("sec") {
        (r, 1.0)
    } else if let Some(r) = s.strip_suffix("hrs") {
        (r, 3600.0)
    } else if let Some(r) = s.strip_suffix("hr") {
        (r, 3600.0)
    } else if let Some(r) = s.strip_suffix('h') {
        (r, 3600.0)
    } else if let Some(r) = s.strip_suffix('m') {
        (r, 60.0)
    } else if let Some(r) = s.strip_suffix('s') {
        (r, 1.0)
    } else {
        (s.as_str(), 1.0)
    };
    let value: f64 = num_str.trim().parse().ok()?;
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    Duration::try_from_secs_f64(value * mult).ok()
}

/// Format a duration as `M:SS` (or `H:MM:SS` past an hour).
pub fn format_time(d: Duration) -> String {
    let total = d.as_secs();
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{}:{:02}", m, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_duration_units() {
        assert_eq!(parse_duration("25s"), Some(Duration::from_secs(25)));
        assert_eq!(parse_duration("90s"), Some(Duration::from_secs(90)));
        assert_eq!(parse_duration("1mn"), Some(Duration::from_secs(60)));
        assert_eq!(parse_duration("1min"), Some(Duration::from_secs(60)));
        assert_eq!(parse_duration("2m"), Some(Duration::from_secs(120)));
        assert_eq!(parse_duration("1h"), Some(Duration::from_secs(3600)));
        assert_eq!(parse_duration("1hr"), Some(Duration::from_secs(3600)));
        // Bare number means seconds.
        assert_eq!(parse_duration("30"), Some(Duration::from_secs(30)));
        // Decimals + case-insensitivity.
        assert_eq!(parse_duration("1.5mn"), Some(Duration::from_secs(90)));
        assert_eq!(parse_duration(" 25S "), Some(Duration::from_secs(25)));
    }

    #[test]
    fn parse_duration_rejects_junk() {
        assert_eq!(parse_duration(""), None);
        assert_eq!(parse_duration("abc"), None);
        assert_eq!(parse_duration("s"), None);
        assert_eq!(parse_duration("-5s"), None);
        assert_eq!(parse_duration("1.2.3h"), None);
    }

    #[test]
    fn ts_is_not_media_but_m2ts_is() {
        assert!(!AUDIO_EXTS.contains(&"ts") && !VIDEO_EXTS.contains(&"ts"));
        assert!(VIDEO_EXTS.contains(&"m2ts"));
    }

    #[test]
    fn formats_times() {
        assert_eq!(format_time(Duration::from_secs(0)), "0:00");
        assert_eq!(format_time(Duration::from_secs(65)), "1:05");
        assert_eq!(format_time(Duration::from_secs(3661)), "1:01:01");
    }
}
