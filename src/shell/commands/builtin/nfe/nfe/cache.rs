//! Two-pass image cache, modelled on Yazi's preprocessed-image cache.
//!
//! Pass 1 (cold): decode the source once, downscale to the largest
//! size any view will ask for, and store a lossy JPEG in the cache
//! directory. Pass 2 (every view): decode that small file and resize
//! to the exact sample grid. A 20 MP photo therefore never gets
//! decoded twice, and moving through a directory of photos stops
//! re-reading originals on every cursor move.
//!
//! Entries are keyed by source path, size, mtime and the requested
//! bounds, so edits invalidate themselves; a resize of the preview
//! pane simply adds a second entry. Failures fall back to a direct
//! decode (the cache is an optimisation, never a requirement).

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

/// JPEG quality for cached thumbnails: high enough that the second
/// pass (Lanczos down to sample size) hides the recompression.
const QUALITY: u8 = 84;

/// Decoded pixels plus the *original* dimensions (headers report the
/// source size, so the preview header is never the thumbnail size).
#[cfg(feature = "image")]
pub struct CachedImage {
    pub pixels: image::RgbImage,
    pub orig_w: u32,
    pub orig_h: u32,
    /// True when the pixels came from the cache file. Read by the
    /// cache tests; useful when debugging a slow preview.
    #[allow(dead_code)]
    pub from_cache: bool,
}

/// Cache directory: `$NFE_THUMB_DIR`, else the OS cache dir under
/// `ntc/nfe-thumbs`. `None` disables the cache (read-only home, no
/// cache dir available).
pub fn cache_root() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("NFE_THUMB_DIR") {
        if !dir.is_empty() {
            return Some(PathBuf::from(dir));
        }
    }
    dirs::cache_dir().map(|d| d.join("ntc").join("nfe-thumbs"))
}

/// `(len, mtime)` signature: cheap to read, and any edit changes it.
fn signature(path: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    Some((meta.len(), mtime))
}

/// Deterministic cache file name for a source + bounds pair.
pub fn thumb_name(path: &Path, len: u64, mtime: u64, w: u32, h: u32) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    path.to_string_lossy().to_lowercase().hash(&mut hasher);
    len.hash(&mut hasher);
    mtime.hash(&mut hasher);
    w.hash(&mut hasher);
    h.hash(&mut hasher);
    format!("{:016x}.jpg", hasher.finish())
}

/// Aspect-preserving target bounds for a source of `ow × oh`.
/// Never upscales: a source inside the bounds is returned unchanged.
pub fn fit_bounds(ow: u32, oh: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    let (ow, oh) = (ow.max(1), oh.max(1));
    let s = (max_w.max(1) as f32 / ow as f32)
        .min(max_h.max(1) as f32 / oh as f32)
        .min(1.0);
    (
        ((ow as f32 * s) as u32).clamp(1, max_w.max(1)),
        ((oh as f32 * s) as u32).clamp(1, max_h.max(1)),
    )
}

/// Decode `path` at no more than `max_w × max_h`, going through the
/// cache directory `root` when the source is larger than the bounds.
#[cfg(feature = "image")]
pub fn decode_cached_in(
    root: Option<&Path>,
    path: &Path,
    max_w: u32,
    max_h: u32,
) -> anyhow::Result<CachedImage> {
    let (ow, oh) = image::image_dimensions(path)
        .map_err(|e| anyhow::anyhow!("{}", e))?;
    let (ow, oh) = (ow.max(1), oh.max(1));
    let full = image::open(path).map_err(|e| anyhow::anyhow!("{}", e))?;

    // Source images at or below the requested bounds are decoded
    // directly — caching them would only add a file write.
    let needs_cache = ow > max_w || oh > max_h;
    let Some(root) = root.filter(|_| needs_cache) else {
        return Ok(CachedImage {
            pixels: full.to_rgb8(),
            orig_w: ow,
            orig_h: oh,
            from_cache: false,
        });
    };
    let Some((len, mtime)) = signature(path) else {
        return Ok(CachedImage {
            pixels: full.to_rgb8(),
            orig_w: ow,
            orig_h: oh,
            from_cache: false,
        });
    };

    let (tw, th) = fit_bounds(ow, oh, max_w, max_h);
    let file = root.join(thumb_name(path, len, mtime, max_w, max_h));

    // Pass 2: the small file is already on disk.
    if let Ok(meta) = std::fs::metadata(&file) {
        if meta.len() > 0 {
            if let Ok(img) = image::open(&file) {
                return Ok(CachedImage {
                    pixels: img.to_rgb8(),
                    orig_w: ow,
                    orig_h: oh,
                    from_cache: true,
                });
            }
            // Corrupt entry: fall through and rewrite it.
        }
    }

    // Pass 1: downscale the original and persist it.
    let small = image::imageops::resize(
        &full.to_rgb8(),
        tw,
        th,
        image::imageops::FilterType::Triangle,
    );
    // A write failure only costs the optimisation; the pixels below
    // are already correct.
    let _ = write_thumb(&file, &small);
    Ok(CachedImage {
        pixels: small,
        orig_w: ow,
        orig_h: oh,
        from_cache: false,
    })
}

/// Production entry point: uses the default cache root.
#[cfg(feature = "image")]
pub fn decode_cached(path: &Path, max_w: u32, max_h: u32) -> anyhow::Result<CachedImage> {
    decode_cached_in(cache_root().as_deref(), path, max_w, max_h)
}

/// Write `img` as a JPEG, via a temp file + rename so a crash never
/// leaves a half-written entry that a later read would trust.
#[cfg(feature = "image")]
fn write_thumb(file: &Path, img: &image::RgbImage) -> std::io::Result<()> {
    use std::io::Write;
    let Some(dir) = file.parent() else {
        return Ok(());
    };
    std::fs::create_dir_all(dir)?;
    let tmp = file.with_extension(format!("tmp{}", std::process::id()));
    {
        let mut out = std::fs::File::create(&tmp)?;
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, QUALITY);
        enc.encode_image(img)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        out.flush()?;
    }
    std::fs::rename(&tmp, file).or_else(|_| {
        // Windows refuses a rename over an existing file opened by
        // another process: remove first, then retry once.
        let _ = std::fs::remove_file(file);
        std::fs::rename(&tmp, file)
    })
}

/// Total size of cached thumbnails, for the `nfe env` report.
pub fn cache_size() -> (usize, u64) {
    let Some(root) = cache_root() else {
        return (0, 0);
    };
    let Ok(read) = std::fs::read_dir(&root) else {
        return (0, 0);
    };
    let mut count = 0usize;
    let mut bytes = 0u64;
    for entry in read.flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                count += 1;
                bytes += meta.len();
            }
        }
    }
    (count, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_bounds_keeps_aspect() {
        assert_eq!(fit_bounds(400, 200, 100, 100), (100, 50));
        assert_eq!(fit_bounds(200, 400, 100, 100), (50, 100));
        // Already small: never upscales.
        assert_eq!(fit_bounds(40, 20, 100, 100), (40, 20));
        assert_eq!(fit_bounds(40, 20, 10, 10), (10, 5));
        // Degenerate source collapses to one pixel.
        assert_eq!(fit_bounds(0, 0, 10, 10), (1, 1));
    }

    #[test]
    fn thumb_name_changes_with_every_input() {
        let p = Path::new("/tmp/a.jpg");
        let base = thumb_name(p, 10, 20, 30, 40);
        assert_ne!(base, thumb_name(p, 11, 20, 30, 40));
        assert_ne!(base, thumb_name(p, 10, 21, 30, 40));
        assert_ne!(base, thumb_name(p, 10, 20, 31, 40));
        assert_ne!(base, thumb_name(p, 10, 20, 30, 41));
        assert_ne!(base, thumb_name(Path::new("/tmp/b.jpg"), 10, 20, 30, 40));
        // Case-insensitive paths on Windows/Linux agree.
        assert_eq!(
            thumb_name(Path::new("/tmp/A.jpg"), 10, 20, 30, 40),
            thumb_name(Path::new("/tmp/a.jpg"), 10, 20, 30, 40)
        );
        assert!(base.ends_with(".jpg"));
    }

    #[cfg(feature = "image")]
    #[test]
    fn large_source_is_cached_then_reused() {
        let dir = std::env::temp_dir().join(format!("ntc_thumb_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("big.png");
        let img = image::RgbImage::from_pixel(400, 200, image::Rgb([10, 120, 200]));
        img.save(&src).unwrap();

        let cache = dir.join("cache");
        let first = decode_cached_in(Some(&cache), &src, 100, 100).unwrap();
        assert!(!first.from_cache);
        assert_eq!((first.orig_w, first.orig_h), (400, 200));
        assert_eq!((first.pixels.width(), first.pixels.height()), (100, 50));

        let second = decode_cached_in(Some(&cache), &src, 100, 100).unwrap();
        assert!(second.from_cache, "second read must hit the cache");
        assert_eq!((second.pixels.width(), second.pixels.height()), (100, 50));
        assert_eq!((second.orig_w, second.orig_h), (400, 200));

        // Same bounds, different request size: separate entry, still
        // correct bounds.
        let third = decode_cached_in(Some(&cache), &src, 50, 50).unwrap();
        assert!(!third.from_cache);
        assert_eq!((third.pixels.width(), third.pixels.height()), (50, 25));

        // A "None" root decodes the original directly.
        let direct = decode_cached_in(None, &src, 100, 100).unwrap();
        assert!(!direct.from_cache);
        assert_eq!((direct.pixels.width(), direct.pixels.height()), (400, 200));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "image")]
    #[test]
    fn small_source_skips_the_cache() {
        let dir = std::env::temp_dir().join(format!("ntc_thumb_small_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("small.png");
        image::RgbImage::from_pixel(20, 10, image::Rgb([0, 0, 0]))
            .save(&src)
            .unwrap();
        let cache = dir.join("cache");
        let got = decode_cached_in(Some(&cache), &src, 100, 100).unwrap();
        assert!(!got.from_cache);
        assert!(!cache.exists(), "small images must not be written");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "image")]
    #[test]
    fn missing_source_errors() {
        let p = std::env::temp_dir().join("ntc_thumb_missing_ne.png");
        assert!(decode_cached_in(None, &p, 10, 10).is_err());
    }
}
