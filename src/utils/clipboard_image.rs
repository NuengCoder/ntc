//! Clipboard image import for Windows, macOS and Linux.
//!
//! Screenshot tools put pixels on the clipboard, not a file path. The shell,
//! nfe and editor call this module when the user pastes so the image becomes a
//! normal `image_<n>.png` (or `<snip_name>_<n>.png`) in the current directory
//! instead of being ignored.
//!
//! Windows screenshot tools do not all publish the same clipboard format:
//! Snipping Tool usually offers `PNG` and `CF_DIB`, while Print Screen and some
//! older tools may only offer `CF_DIB`/`CF_DIBV5`. Read those raw formats first
//! and use arboard as a fallback. macOS and Linux read through arboard, which
//! uses NSPasteboard and image/png respectively.

#[cfg(all(not(target_os = "android"), feature = "image"))]
use crate::config::Config;
#[cfg(not(target_os = "android"))]
use anyhow::Result;
#[cfg(all(not(target_os = "android"), feature = "image"))]
use anyhow::{anyhow, Context};
#[cfg(not(target_os = "android"))]
use std::path::{Path, PathBuf};

/// Save the clipboard image as the next `<prefix>_<n>.png` in `dir`.
/// Returns `Ok(None)` when the clipboard holds no image.
#[cfg(all(not(target_os = "android"), feature = "image"))]
pub(crate) fn save_clipboard_image(dir: &Path) -> Result<Option<PathBuf>> {
    let prefix = Config::global_get_snip_name();

    #[cfg(target_os = "windows")]
    {
        match windows::read_clipboard_rgba() {
            Ok(Some((width, height, rgba))) => {
                return write_rgba(dir, width, height, rgba, &prefix).map(Some);
            }
            Ok(None) => {}
            Err(native_error) => {
                // Some clipboard owners only expose CF_BITMAP, which arboard
                // can still turn into an image. Keep the native error if the
                // fallback also finds nothing so paste failures are visible.
                return match read_with_arboard(dir, &prefix) {
                    Ok(Some(path)) => Ok(Some(path)),
                    Ok(None) => Err(native_error),
                    Err(arboard_error) => Err(native_error
                        .context(format!("clipboard fallback also failed: {arboard_error}"))),
                };
            }
        }
    }

    read_with_arboard(dir, &prefix)
}

/// Without the `image` feature the clipboard image cannot be encoded, so
/// paste falls back to normal text handling.
#[cfg(all(not(target_os = "android"), not(feature = "image")))]
pub(crate) fn save_clipboard_image(_dir: &Path) -> Result<Option<PathBuf>> {
    Ok(None)
}

#[cfg(all(not(target_os = "android"), feature = "image"))]
fn read_with_arboard(dir: &Path, prefix: &str) -> Result<Option<PathBuf>> {
    let mut clipboard = arboard::Clipboard::new().context("could not open the clipboard")?;
    let image = match clipboard.get_image() {
        Ok(image) => image,
        Err(arboard::Error::ContentNotAvailable) => return Ok(None),
        Err(error) => return Err(anyhow!("could not read the clipboard image: {error}")),
    };
    let path = write_rgba(
        dir,
        image.width as u32,
        image.height as u32,
        image.bytes.into_owned(),
        prefix,
    )?;
    Ok(Some(path))
}

/// Write RGBA bytes to the next available PNG in `dir`.
#[cfg(all(not(target_os = "android"), feature = "image"))]
fn write_rgba(
    dir: &Path,
    width: u32,
    height: u32,
    bytes: Vec<u8>,
    prefix: &str,
) -> Result<PathBuf> {
    let rgba = image::RgbaImage::from_raw(width, height, bytes)
        .ok_or_else(|| anyhow!("clipboard image data does not match its dimensions"))?;
    let path = next_image_path(dir, prefix);
    rgba.save(&path)
        .with_context(|| format!("could not write {}", path.display()))?;
    Ok(path)
}

/// `<prefix>_1.png`, `<prefix>_2.png`, … skipping names already on disk.
#[cfg(all(not(target_os = "android"), feature = "image"))]
fn next_image_path(dir: &Path, prefix: &str) -> PathBuf {
    let mut n = 1u64;
    loop {
        let path = dir.join(format!("{prefix}_{n}.png"));
        if !path.exists() {
            return path;
        }
        n += 1;
    }
}

/// Path shown to the user: relative to the process cwd with `/` separators,
/// or absolute when it lives outside the cwd.
#[cfg(not(target_os = "android"))]
pub(crate) fn display_path(path: &Path) -> String {
    let cwd = std::env::current_dir().ok();
    let shown = cwd
        .as_deref()
        .and_then(|cwd| path.strip_prefix(cwd).ok())
        .unwrap_or(path);
    shown.to_string_lossy().replace('\\', "/")
}

#[cfg(all(test, not(target_os = "android"), feature = "image"))]
mod tests {
    use super::*;

    #[test]
    fn next_image_path_skips_existing_names() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("image_1.png"), b"x").unwrap();
        std::fs::write(dir.path().join("image_3.png"), b"x").unwrap();
        assert_eq!(
            next_image_path(dir.path(), "image"),
            dir.path().join("image_2.png")
        );
    }

    #[test]
    fn next_image_path_uses_configured_prefix() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("ntcpng_1.png"), b"x").unwrap();
        assert_eq!(
            next_image_path(dir.path(), "ntcpng"),
            dir.path().join("ntcpng_2.png")
        );
    }

    #[test]
    fn write_rgba_produces_a_valid_png() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_rgba(
            dir.path(),
            2,
            1,
            vec![255, 0, 0, 255, 0, 255, 0, 255],
            "image",
        )
        .unwrap();
        assert_eq!(path.file_name().unwrap(), "image_1.png");
        let decoded = image::open(&path).unwrap().to_rgba8();
        assert_eq!(decoded.width(), 2);
        assert_eq!(decoded.height(), 1);
        assert_eq!(decoded.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(decoded.get_pixel(1, 0).0, [0, 255, 0, 255]);
    }

    #[test]
    #[ignore = "writes to the system clipboard"]
    fn clipboard_image_is_written() {
        let mut clipboard = arboard::Clipboard::new().unwrap();
        clipboard
            .set_image(arboard::ImageData {
                width: 2,
                height: 1,
                bytes: std::borrow::Cow::Owned(vec![255, 0, 0, 255, 0, 255, 0, 255]),
            })
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = save_clipboard_image(dir.path()).unwrap().unwrap();
        assert_eq!(path.file_name().unwrap(), "image_1.png");
        let decoded = image::open(path).unwrap().to_rgba8();
        assert_eq!(decoded.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(decoded.get_pixel(1, 0).0, [0, 255, 0, 255]);
    }

    #[test]
    #[ignore = "reads an image already placed on the system clipboard"]
    fn clipboard_image_from_external_app_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = save_clipboard_image(dir.path())
            .expect("clipboard read failed")
            .expect("no image on clipboard");
        let decoded = image::open(&path).unwrap().to_rgba8();
        assert!(decoded.width() > 0);
        assert!(decoded.height() > 0);
        assert!(
            decoded.pixels().any(|pixel| pixel.0[3] > 0),
            "clipboard image decoded fully transparent"
        );
    }

    #[test]
    fn display_path_uses_forward_slashes_under_cwd() {
        let cwd = std::env::current_dir().unwrap();
        let path = cwd.join("sub").join("image_1.png");
        assert_eq!(display_path(&path), "sub/image_1.png");
    }
}

#[cfg(all(target_os = "windows", feature = "image"))]
mod windows {
    use anyhow::{anyhow, bail, Context, Result};
    use std::time::Duration;

    /// `CF_DIB` — a packed DIB without the 14-byte BITMAPFILEHEADER.
    const CF_DIB: u32 = 8;
    /// `CF_DIBV5` — a DIB with the extended header/masks.
    const CF_DIBV5: u32 = 17;
    /// `BI_RGB`: uncompressed BGR/BGRA pixels.
    const BI_RGB: u32 = 0;
    /// `BI_BITFIELDS`: channel masks follow the header.
    const BI_BITFIELDS: u32 = 3;
    /// `BI_ALPHABITFIELDS`: channel masks, including alpha, follow the header.
    const BI_ALPHABITFIELDS: u32 = 6;

    /// Read the first raster image on the clipboard as RGBA.
    pub(super) fn read_clipboard_rgba() -> Result<Option<(u32, u32, Vec<u8>)>> {
        open_clipboard()?;
        let _guard = ClipboardGuard;

        let mut failures = Vec::new();
        let mut saw_image_format = false;

        // Most screenshot tools publish an encoded PNG alongside the DIB. It
        // keeps alpha exactly, so prefer it whenever available.
        for name in ["PNG", "image/png"] {
            let format = register_clipboard_format(name);
            if format == 0 {
                continue;
            }
            if let Some(bytes) = clipboard_bytes(format)? {
                saw_image_format = true;
                match png_to_rgba(&bytes) {
                    Ok(image) => return Ok(Some(image)),
                    Err(error) => failures.push(format!("{name}: {error}")),
                }
            }
        }

        for (format, label) in [(CF_DIBV5, "CF_DIBV5"), (CF_DIB, "CF_DIB")] {
            if let Some(bytes) = clipboard_bytes(format)? {
                saw_image_format = true;
                match dib_to_rgba(&bytes) {
                    Ok(image) => return Ok(Some(image)),
                    Err(error) => failures.push(format!("{label}: {error}")),
                }
            }
        }

        if saw_image_format {
            Err(anyhow!(
                "clipboard image could not be decoded ({})",
                failures.join("; ")
            ))
        } else {
            Ok(None)
        }
    }

    /// The clipboard is briefly locked while Snip & Sketch / another app is
    /// finishing its copy. Retry before giving up.
    fn open_clipboard() -> Result<()> {
        for attempt in 0..12 {
            let opened = unsafe {
                windows_sys::Win32::System::DataExchange::OpenClipboard(std::ptr::null_mut())
            };
            if opened != 0 {
                return Ok(());
            }
            let delay = if attempt < 6 { 10 } else { 25 };
            std::thread::sleep(Duration::from_millis(delay));
        }
        Err(anyhow!(
            "could not open the clipboard (another application may be holding it)"
        ))
    }

    struct ClipboardGuard;

    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            unsafe {
                windows_sys::Win32::System::DataExchange::CloseClipboard();
            }
        }
    }

    fn register_clipboard_format(name: &str) -> u32 {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { windows_sys::Win32::System::DataExchange::RegisterClipboardFormatW(wide.as_ptr()) }
    }

    /// Copy a global-memory clipboard handle into a Rust buffer. Must be
    /// called while the clipboard is open.
    fn clipboard_bytes(format: u32) -> Result<Option<Vec<u8>>> {
        use windows_sys::Win32::System::DataExchange::{
            GetClipboardData, IsClipboardFormatAvailable,
        };
        use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

        if unsafe { IsClipboardFormatAvailable(format) } == 0 {
            return Ok(None);
        }
        let handle = unsafe { GetClipboardData(format) };
        if handle.is_null() {
            return Ok(None);
        }
        let pointer = unsafe { GlobalLock(handle) } as *const u8;
        if pointer.is_null() {
            bail!("could not lock clipboard memory for format {format}");
        }
        let size = unsafe { GlobalSize(handle) };
        let bytes = if size == 0 {
            Vec::new()
        } else {
            unsafe { std::slice::from_raw_parts(pointer, size) }.to_vec()
        };
        unsafe {
            GlobalUnlock(handle);
        }
        if bytes.is_empty() {
            Ok(None)
        } else {
            Ok(Some(bytes))
        }
    }

    fn png_to_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>)> {
        let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
            .context("invalid PNG data")?
            .to_rgba8();
        let (width, height) = image.dimensions();
        Ok((width, height, image.into_raw()))
    }

    /// Decode a packed Windows DIB (CF_DIB / CF_DIBV5) into RGBA.
    fn dib_to_rgba(data: &[u8]) -> Result<(u32, u32, Vec<u8>)> {
        if data.len() < 40 {
            bail!("DIB header is truncated");
        }
        let header_size = read_u32(data, 0).unwrap_or(0) as usize;
        if header_size < 40 || header_size > data.len() {
            bail!("unsupported DIB header size {header_size}");
        }
        let width = read_i32(data, 4).ok_or_else(|| anyhow!("missing DIB width"))?;
        let raw_height = read_i32(data, 8).ok_or_else(|| anyhow!("missing DIB height"))?;
        if width <= 0 || raw_height == 0 {
            bail!("invalid DIB dimensions {width}x{raw_height}");
        }
        let width = width as u32;
        let height = raw_height.unsigned_abs();
        let bit_count = read_u16(data, 14).ok_or_else(|| anyhow!("missing DIB bit depth"))?;
        let compression = read_u32(data, 16).ok_or_else(|| anyhow!("missing DIB compression"))?;

        let (offset, masks) = match compression {
            BI_RGB => (header_size, None),
            BI_BITFIELDS | BI_ALPHABITFIELDS => {
                let mask_count = if compression == BI_ALPHABITFIELDS {
                    4
                } else {
                    3
                };
                if header_size >= 52 {
                    let masks = [
                        read_u32(data, 40).unwrap_or(0),
                        read_u32(data, 44).unwrap_or(0),
                        read_u32(data, 48).unwrap_or(0),
                        read_u32(data, 52).unwrap_or(0),
                    ];
                    (header_size, Some(masks))
                } else {
                    let end = header_size + mask_count * 4;
                    if data.len() < end {
                        bail!("DIB channel masks are truncated");
                    }
                    let masks = [
                        read_u32(data, header_size).unwrap_or(0),
                        read_u32(data, header_size + 4).unwrap_or(0),
                        read_u32(data, header_size + 8).unwrap_or(0),
                        if mask_count == 4 {
                            read_u32(data, header_size + 12).unwrap_or(0)
                        } else {
                            0
                        },
                    ];
                    (end, Some(masks))
                }
            }
            other => bail!("unsupported DIB compression {other}"),
        };

        if bit_count != 24 && bit_count != 32 {
            bail!("unsupported DIB bit depth {bit_count}");
        }
        let bytes_per_pixel = (bit_count / 8) as usize;
        let stride = ((width as usize * bytes_per_pixel + 3) / 4) * 4;
        let pixels = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| anyhow!("DIB dimensions overflow"))?;
        if pixels > 100_000_000 {
            bail!("DIB image is too large ({width}x{height})");
        }
        let needed = offset
            .checked_add(
                stride
                    .checked_mul(height as usize)
                    .ok_or_else(|| anyhow!("DIB size overflow"))?,
            )
            .ok_or_else(|| anyhow!("DIB size overflow"))?;
        if data.len() < needed {
            bail!("DIB pixel data is truncated");
        }
        let top_down = raw_height < 0;
        let mut rgba = vec![0u8; pixels * 4];
        let mut any_alpha = false;

        for y in 0..height as usize {
            let source_y = if top_down { y } else { height as usize - 1 - y };
            let row = &data[offset + source_y * stride..offset + (source_y + 1) * stride];
            for x in 0..width as usize {
                let pixel = &row[x * bytes_per_pixel..(x + 1) * bytes_per_pixel];
                let (r, g, b, a) = if bit_count == 24 {
                    (pixel[2], pixel[1], pixel[0], 255)
                } else if let Some([red, green, blue, alpha]) = masks {
                    let value = u32::from_le_bytes([pixel[0], pixel[1], pixel[2], pixel[3]]);
                    (
                        masked_channel(value, red),
                        masked_channel(value, green),
                        masked_channel(value, blue),
                        if alpha == 0 {
                            255
                        } else {
                            masked_channel(value, alpha)
                        },
                    )
                } else {
                    (pixel[2], pixel[1], pixel[0], pixel[3])
                };
                any_alpha |= a != 0;
                let target = (y * width as usize + x) * 4;
                rgba[target] = r;
                rgba[target + 1] = g;
                rgba[target + 2] = b;
                rgba[target + 3] = a;
            }
        }

        // CF_DIB 32-bit BI_RGB pixels are often written with an all-zero alpha
        // byte (the convention is "alpha unused"), which would turn every
        // screenshot fully transparent. Only repair the all-zero case so real
        // transparency is preserved.
        if bit_count == 32 && masks.is_none() && !any_alpha {
            for alpha in rgba.iter_mut().skip(3).step_by(4) {
                *alpha = 255;
            }
        }

        Ok((width, height, rgba))
    }

    fn masked_channel(pixel: u32, mask: u32) -> u8 {
        if mask == 0 {
            return 0;
        }
        let shift = mask.trailing_zeros();
        let maximum = mask >> shift;
        if maximum == 0 {
            return 0;
        }
        let value = (pixel & mask) >> shift;
        ((value as u64 * 255 + maximum as u64 / 2) / maximum as u64) as u8
    }

    fn read_u16(data: &[u8], offset: usize) -> Option<u16> {
        let bytes = data.get(offset..offset + 2)?;
        Some(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
        let bytes = data.get(offset..offset + 4)?;
        Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn read_i32(data: &[u8], offset: usize) -> Option<i32> {
        read_u32(data, offset).map(|value| value as i32)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn dib_header(width: i32, height: i32, bit_count: u16, compression: u32) -> Vec<u8> {
            let mut data = vec![0u8; 40];
            data[0..4].copy_from_slice(&40u32.to_le_bytes());
            data[4..8].copy_from_slice(&width.to_le_bytes());
            data[8..12].copy_from_slice(&height.to_le_bytes());
            data[12..14].copy_from_slice(&1u16.to_le_bytes());
            data[14..16].copy_from_slice(&bit_count.to_le_bytes());
            data[16..20].copy_from_slice(&compression.to_le_bytes());
            data
        }

        #[test]
        fn decodes_bottom_up_24_bit_dib() {
            // 2x2, 24-bit, bottom-up. Rows are padded to 8 bytes.
            let mut data = dib_header(2, 2, 24, BI_RGB);
            // Bottom row: blue, green.
            data.extend_from_slice(&[255, 0, 0, 0, 255, 0, 0, 0]);
            // Top row: red, white.
            data.extend_from_slice(&[0, 0, 255, 255, 255, 255, 0, 0]);

            let (width, height, rgba) = dib_to_rgba(&data).unwrap();
            assert_eq!((width, height), (2, 2));
            assert_eq!(&rgba[0..4], &[255, 0, 0, 255], "top-left red");
            assert_eq!(&rgba[4..8], &[255, 255, 255, 255], "top-right white");
            assert_eq!(&rgba[8..12], &[0, 0, 255, 255], "bottom-left blue");
            assert_eq!(&rgba[12..16], &[0, 255, 0, 255], "bottom-right green");
        }

        #[test]
        fn decodes_top_down_32_bit_dib_and_repairs_zero_alpha() {
            let mut data = dib_header(1, -1, 32, BI_RGB);
            data.extend_from_slice(&[30, 20, 10, 0]);

            let (_, _, rgba) = dib_to_rgba(&data).unwrap();
            assert_eq!(rgba, [10, 20, 30, 255]);
        }

        #[test]
        fn decodes_bitfield_dib_masks() {
            let mut data = dib_header(1, -1, 32, BI_ALPHABITFIELDS);
            data.extend_from_slice(&0x00ff_0000u32.to_le_bytes());
            data.extend_from_slice(&0x0000_ff00u32.to_le_bytes());
            data.extend_from_slice(&0x0000_00ffu32.to_le_bytes());
            data.extend_from_slice(&0xff00_0000u32.to_le_bytes());
            // Pixel 0x11223344: alpha 0x11, red 0x22, green 0x33, blue 0x44.
            data.extend_from_slice(&0x1122_3344u32.to_le_bytes());

            let (_, _, rgba) = dib_to_rgba(&data).unwrap();
            assert_eq!(rgba, [0x22, 0x33, 0x44, 0x11]);
        }
    }
}
