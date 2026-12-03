//! Metadata-only duration probing for `nms scan`.
//!
//! Nothing here opens an audio device, so it works on headless machines and on
//! Windows versions whose audio backend ntc no longer links against.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::time::Duration;

use rodio::{Decoder, Source};

use super::ffmpeg;

/// Best-effort media duration, read from decoder headers without playing or
/// fully decoding the file.
///
/// Returns `None` for unreadable / unsupported files, or when the format does
/// not expose a total length (some headerless streams). Containers the native
/// decoder refuses (most video) fall back to ffprobe.
pub fn probe_duration(path: &Path) -> Option<Duration> {
    let file = File::open(path).ok()?;
    if let Ok(decoder) = Decoder::new(BufReader::new(file)) {
        return decoder.total_duration();
    }
    ffmpeg::probe(path).and_then(|p| p.duration)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_has_no_duration() {
        assert_eq!(
            probe_duration(Path::new("ntc-definitely-missing.mp3")),
            None
        );
    }
}
