//! Mechanics shared by more than one package: platform detection, copying,
//! installer launching, version validation and GitHub release fetching.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use super::super::download::{download_with_progress, extract_archive};
use super::super::types::{ArchiveType, PackageSource};
use crate::output::print_error;
#[cfg(windows)]
use crate::output::print_info;
#[cfg(windows)]
use crate::t;

/// `os-arch` key used by every `PackageSource.urls` map.
pub(crate) fn platform_key() -> String {
    let os = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(any(target_os = "linux", target_os = "android")) {
        "linux"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "unknown"
    };

    let arch = if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else {
        "unknown"
    };

    format!("{os}-{arch}")
}

pub(crate) fn copy_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path).with_context(|| {
                format!(
                    "Failed to copy {} to {}",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
        }
    }
    Ok(())
}

pub(crate) fn find_system_binary(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    let exe_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    for dir in std::env::split_paths(&paths) {
        let candidate = dir.join(&exe_name);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

/// `x.y.z`-style version with three numeric segments.
pub(crate) fn is_valid_version(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    if !parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit())) {
        return false;
    }
    true
}

pub(crate) fn fetch_github_releases(owner: &str, repo: &str) -> Result<Vec<String>> {
    let url = format!("https://api.github.com/repos/{owner}/{repo}/releases?per_page=100");
    let response = ureq::get(&url)
        .header("User-Agent", "ntc")
        .call()
        .with_context(|| format!("Failed to fetch {owner}/{repo} versions from GitHub"))?;

    let mut body = response.into_body();
    let mut raw = String::new();
    body.as_reader()
        .read_to_string(&mut raw)
        .context("Failed to read GitHub response body")?;

    let releases: Vec<serde_json::Value> =
        serde_json::from_str(&raw).context("Failed to parse GitHub releases JSON")?;

    let mut versions: Vec<String> = Vec::new();
    for release in releases {
        let tag = release["tag_name"].as_str().unwrap_or("");
        let stripped = tag.strip_prefix('v').unwrap_or(tag);
        if !stripped.is_empty() && !versions.iter().any(|v| v == stripped) {
            versions.push(stripped.to_string());
        }
    }

    Ok(versions)
}

/// Download the current platform's asset for a package into a fresh temp
/// directory and extract it. The caller owns the returned directory.
#[cfg(windows)]
pub(crate) fn download_and_extract_asset(
    name: &str,
    version: &str,
    source: &PackageSource,
) -> Result<(std::path::PathBuf, std::path::PathBuf)> {
    let key = platform_key();
    let url = source
        .urls
        .get(&key)
        .ok_or_else(|| anyhow::anyhow!("No download URL for platform '{key}'"))?;

    let tmp_dir = std::env::temp_dir().join(format!("ntc-install-{name}-{version}"));
    if tmp_dir.exists() {
        let _ = fs::remove_dir_all(&tmp_dir);
    }
    fs::create_dir_all(&tmp_dir)?;

    let fname = url.rsplit('/').next().unwrap_or("archive");
    let archive_path = tmp_dir.join(fname);
    print_info(&format!("Downloading {name} {version}..."));
    download_with_progress(url, &archive_path)?;

    print_info(&t!("ntpkg.extracting"));
    let extract_dir = tmp_dir.join("unpacked");
    extract_archive(&archive_path, &extract_dir, source.archive_type)?;

    Ok((tmp_dir, extract_dir))
}

/// Register a completed install in the package manifest.
#[cfg(windows)]
pub(crate) fn record_install(name: &str, version: &str) -> Result<()> {
    let mut manifest = super::super::manager::load_manifest()?;
    manifest.add_version(name, version);
    manifest.activate(name, version);
    super::super::manager::save_manifest(&manifest)?;
    Ok(())
}

/// A source for packages that are installed by an external tool (npm) or that
/// bundle several binaries: no direct download, no checksums.
pub(crate) fn empty_source(name: &'static str, version: &str) -> Option<PackageSource> {
    Some(PackageSource {
        name: name.to_string(),
        version: version.to_string(),
        urls: HashMap::new(),
        sha256: HashMap::new(),
        archive_type: ArchiveType::Zip,
    })
}

/// Launch an installer (.exe/.pkg) and wait for the user to finish.
/// On Windows, uses ShellExecute (via PowerShell) to request administrator elevation.
pub(crate) fn launch_installer_and_wait(
    installer: &Path,
    name: &str,
    _version: &str,
) -> Result<()> {
    #[cfg(windows)]
    {
        let installer_disp = installer.display();
        let script = format!(
            "Start-Process -FilePath '{}' -Wait -Verb RunAs",
            installer_disp.to_string().replace('\'', "''")
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .status()
            .with_context(|| format!("Failed to launch {} installer (elevated)", name))?;

        if let Some(code) = status.code() {
            if code != 0 && code != 1 {
                print_error(&format!(
                    "{} installer exited with code {:?}",
                    name,
                    status.code()
                ));
            }
        }
    }

    #[cfg(not(windows))]
    {
        let status = Command::new(installer)
            .status()
            .with_context(|| format!("Failed to launch {} installer", name))?;

        if !status.success() {
            print_error(&format!(
                "{} installer exited with code {:?}",
                name,
                status.code()
            ));
        }
    }

    Ok(())
}

/// Find an installer (.exe/.pkg) in the given directory.
pub(crate) fn find_installer_in_dir(dir: &Path, name: &str, _version: &str) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }
    let ext = if cfg!(windows) { "exe" } else { "pkg" };

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(fname) = path.file_name().and_then(|n| n.to_str()) {
                    if fname.starts_with(&format!("{name}-")) && fname.ends_with(&format!(".{ext}"))
                    {
                        return Some(path);
                    }
                }
            }
        }
    }
    None
}
