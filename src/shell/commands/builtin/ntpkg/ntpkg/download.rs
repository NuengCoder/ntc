use anyhow::{bail, Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use super::types::ArchiveType;

/// Download a file from `url` to `dest_path` with a progress bar.
pub fn download_with_progress(url: &str, dest_path: &Path) -> Result<()> {
    let pb = ProgressBar::new(0);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{msg}\n{wide_bar} {bytes}/{total_bytes} ({eta})")?
            .progress_chars("##-"),
    );
    pb.set_message(format!("Downloading {}", url));

    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(900)))
        .build()
        .new_agent();

    let mut buf = Vec::new();
    let mut total = 0u64;
    let mut last_error: Option<String> = None;
    let mut completed = false;

    for attempt in 0..4 {
        let mut req = agent.get(url);
        if !buf.is_empty() {
            req = req.header("Range", format!("bytes={}-", buf.len()));
        }
        let response = match req.call() {
            Ok(response) => response,
            Err(e) => {
                last_error = Some(e.to_string());
                if attempt < 3 {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
                continue;
            }
        };

        // A server that ignores Range replies 200; restart instead of
        // appending a second copy of the file.
        if response.status().as_u16() == 200 && !buf.is_empty() {
            buf.clear();
            total = 0;
        }

        if buf.is_empty() {
            total = response
                .headers()
                .get("content-length")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            pb.set_length(total);
        }
        pb.set_position(buf.len() as u64);

        let mut body = response.into_body();
        let mut reader = body.as_reader();
        let mut chunk = vec![0u8; 64 * 1024];
        let mut read_failed = false;
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    pb.set_position(buf.len() as u64);
                }
                Err(e) => {
                    // Some CDNs close the TLS stream without close_notify after
                    // the full body; accept that only when every byte arrived.
                    if total == 0 || buf.len() as u64 != total {
                        read_failed = true;
                        last_error = Some(e.to_string());
                    }
                    break;
                }
            }
        }

        if total > 0 && buf.len() as u64 >= total {
            completed = true;
            break;
        }
        if total == 0 && !read_failed {
            completed = true;
            break;
        }
        if attempt < 3 {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    pb.finish_and_clear();

    if !completed {
        let detail = last_error.unwrap_or_else(|| "connection closed early".to_string());
        if total > 0 {
            let got = buf.len();
            anyhow::bail!(
                "Incomplete download from {url}: received {got} of {total} bytes ({detail})"
            );
        }
        anyhow::bail!("Failed to download {url}: {detail}");
    }

    // The caller may point at a not-yet-created directory (e.g. a fresh
    // package version dir). Ensure parents exist so a missing dir can't
    // surface as "Failed to write downloaded file".
    if let Some(parent) = dest_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).with_context(|| {
                format!("Failed to create download directory {}", parent.display())
            })?;
        }
    }

    fs::write(dest_path, &buf)
        .with_context(|| format!("Failed to write downloaded file {}", dest_path.display()))?;
    Ok(())
}

/// Verify a file's content matches expected SHA256.
#[allow(dead_code)]
pub fn verify_sha256(path: &Path, expected: &str) -> Result<bool> {
    if expected.starts_with("PLACEHOLDER") {
        return Ok(true);
    }

    use sha2::Digest;
    let data = fs::read(path).context("Failed to read file for SHA256")?;
    let hash = hex::encode(sha2::Sha256::digest(&data));

    if !hash.eq_ignore_ascii_case(expected) {
        bail!(
            "SHA256 mismatch for {}:\n  expected: {}\n  got:      {}",
            path.display(),
            expected,
            hash
        );
    }
    Ok(true)
}

/// Extract an archive to `dest_dir`.
pub fn extract_archive(archive_path: &Path, dest_dir: &Path, kind: ArchiveType) -> Result<()> {
    fs::create_dir_all(dest_dir)
        .with_context(|| format!("Failed to create {}", dest_dir.display()))?;

    match kind {
        ArchiveType::Tar => extract_tar(archive_path, dest_dir),
        ArchiveType::TarGz => extract_tar_gz(archive_path, dest_dir),
        ArchiveType::TarXz => extract_tar_xz(archive_path, dest_dir),
        ArchiveType::SevenZ => extract_7z(archive_path, dest_dir),
        ArchiveType::Zip => extract_zip(archive_path, dest_dir),
        ArchiveType::Msi | ArchiveType::Pkg => {
            // MSI/PKG installers are copied as-is for manual install
            let fname = archive_path.file_name().unwrap_or(archive_path.as_os_str());
            let dest = dest_dir.join(fname);
            fs::copy(archive_path, &dest)
                .with_context(|| format!("Failed to copy to {}", dest.display()))?;
            Ok(())
        }
    }
}

fn extract_tar(archive_path: &Path, dest_dir: &Path) -> Result<()> {
    use tar::Archive;

    let file = fs::File::open(archive_path)
        .with_context(|| format!("Failed to open {}", archive_path.display()))?;
    let mut archive = Archive::new(file);
    archive
        .unpack(dest_dir)
        .with_context(|| format!("Failed to extract tar to {}", dest_dir.display()))?;
    Ok(())
}

fn extract_tar_gz(archive_path: &Path, dest_dir: &Path) -> Result<()> {
    use flate2::read::GzDecoder;
    use tar::Archive;

    let file = fs::File::open(archive_path)
        .with_context(|| format!("Failed to open {}", archive_path.display()))?;
    let decoder = GzDecoder::new(file);
    let mut archive = Archive::new(decoder);
    archive
        .unpack(dest_dir)
        .with_context(|| format!("Failed to extract tar.gz to {}", dest_dir.display()))?;
    Ok(())
}

fn extract_tar_xz(archive_path: &Path, dest_dir: &Path) -> Result<()> {
    use tar::Archive;
    use xz2::read::XzDecoder;

    let file = fs::File::open(archive_path)
        .with_context(|| format!("Failed to open {}", archive_path.display()))?;
    let decoder = XzDecoder::new(file);
    let mut archive = Archive::new(decoder);
    archive
        .unpack(dest_dir)
        .with_context(|| format!("Failed to extract tar.xz to {}", dest_dir.display()))?;
    Ok(())
}

fn extract_7z(archive_path: &Path, dest_dir: &Path) -> Result<()> {
    sevenz_rust::decompress_file(archive_path, dest_dir)
        .with_context(|| format!("Failed to extract 7z to {}", dest_dir.display()))?;
    Ok(())
}

fn extract_zip(archive_path: &Path, dest_dir: &Path) -> Result<()> {
    let file = fs::File::open(archive_path)
        .with_context(|| format!("Failed to open {}", archive_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .with_context(|| format!("Failed to read zip {}", archive_path.display()))?;
    archive
        .extract(dest_dir)
        .with_context(|| format!("Failed to extract zip to {}", dest_dir.display()))?;
    Ok(())
}

/// Find a binary file inside an extracted directory tree.
pub fn find_binary(extract_dir: &Path, binary_name: &str) -> Option<PathBuf> {
    let target_name = if cfg!(windows) {
        format!("{}.exe", binary_name)
    } else {
        binary_name.to_string()
    };

    find_file_recursive(extract_dir, &target_name)
}

fn find_file_recursive(dir: &Path, name: &str) -> Option<PathBuf> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_file_recursive(&path, name) {
                    return Some(found);
                }
            } else if path.file_name().and_then(|n| n.to_str()) == Some(name) {
                return Some(path);
            }
        }
    }
    None
}
