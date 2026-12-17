//! iTerm2 inline-images protocol output (OSC 1337).
//!
//! Used for the terminals that document this protocol: iTerm2,
//! WezTerm, VSCode, Tabby and Warp (Yazi's `Iip` driver). Unlike the
//! Kitty protocol there is no chunking and no image id — the terminal
//! anchors the image to the cells starting at the cursor, and erasing
//! those cells removes it, so no explicit delete command is needed.
//!
//! Framing: `ESC ] 1337 ; File=inline=1;width=<cols>;height=<rows>;
//! preserveAspectRatio=0:<base64 png> ESC \` (ST). Dimensions are in
//! terminal cells; the payload is a complete PNG.

/// Terminator used by the protocol (`ESC \`). BEL (`\x07`) is also
/// accepted by iTerm2; ST works everywhere we target.
const ST: &str = "\x1b\\";

/// Frame an already-encoded PNG payload as an inline image occupying
/// `cols × rows` cells at the cursor.
pub fn transmit(png: &[u8], cols: usize, rows: usize) -> String {
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD.encode(png);
    format!(
        "\x1b]1337;File=inline=1;width={};height={};preserveAspectRatio=0:{}{}",
        cols.max(1),
        rows.max(1),
        b64,
        ST
    )
}

/// Encode RGB pixels as PNG and frame them for display.
#[cfg(feature = "image")]
pub fn transmit_rgb(img: &image::RgbImage, cols: usize, rows: usize) -> anyhow::Result<String> {
    let png = super::kitty::encode_png(img)?;
    Ok(transmit(&png, cols, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_inline_image() {
        let seq = transmit(b"not-a-real-png", 40, 12);
        assert!(seq.starts_with("\x1b]1337;File=inline=1;width=40;height=12;"));
        assert!(seq.contains("preserveAspectRatio=0:"));
        assert!(seq.ends_with("\x1b\\"));
        assert_eq!(seq.matches("\x1b]1337").count(), 1);
    }

    #[test]
    fn clamps_empty_dimensions() {
        let seq = transmit(b"x", 0, 0);
        assert!(seq.contains("width=1;height=1;"));
    }

    #[cfg(feature = "image")]
    #[test]
    fn payload_is_the_png() {
        use base64::Engine;
        let img = image::RgbImage::from_pixel(8, 6, image::Rgb([1, 2, 3]));
        let seq = transmit_rgb(&img, 4, 2).unwrap();
        let payload = seq
            .split_once("preserveAspectRatio=0:")
            .unwrap()
            .1
            .trim_end_matches("\x1b\\");
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(payload)
            .unwrap();
        assert_eq!(&bytes[..4], b"\x89PNG");
    }
}
