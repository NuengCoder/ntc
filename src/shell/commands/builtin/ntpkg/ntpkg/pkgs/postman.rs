//! postman — Postman Desktop: build, test and document HTTP APIs.

use super::super::download::download_with_progress;
#[cfg(not(windows))]
use super::super::download::extract_archive;
#[cfg(not(windows))]
use super::super::download::find_binary;
use super::super::manager::load_manifest;
use super::super::manager::save_manifest;
use super::super::types::ArchiveType;
use super::super::types::PackageSource;
use super::common::platform_key;
use super::Pkg;
use crate::output::print_info;
use crate::output::print_success;
use crate::t;
use anyhow::Context;
use anyhow::Result;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

fn fetch_postman_versions() -> Result<Vec<String>> {
    // Postman publishes an evergreen "latest" download per platform only.
    Ok(vec!["latest".to_string()])
}

fn postman_source(version: &str) -> Option<PackageSource> {
    let mut urls = HashMap::new();
    urls.insert(
        "windows-x86_64".to_string(),
        "https://dl.pstmn.io/download/latest/win64".to_string(),
    );
    urls.insert(
        "macos-x86_64".to_string(),
        "https://dl.pstmn.io/download/latest/osx".to_string(),
    );
    urls.insert(
        "macos-aarch64".to_string(),
        "https://dl.pstmn.io/download/latest/osx_arm64".to_string(),
    );
    urls.insert(
        "linux-x86_64".to_string(),
        "https://dl.pstmn.io/download/latest/linux64".to_string(),
    );

    Some(PackageSource {
        name: "postman".to_string(),
        version: version.to_string(),
        urls,
        sha256: HashMap::new(),
        archive_type: if cfg!(windows) {
            ArchiveType::Msi
        } else if cfg!(target_os = "macos") {
            ArchiveType::Zip
        } else {
            ArchiveType::TarGz
        },
    })
}

/// First directory named `name` anywhere below `dir`.
#[cfg(not(windows))]
fn find_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if entry.file_name().to_string_lossy() == name {
                    return Some(path);
                }
                if let Some(found) = find_dir(&path, name) {
                    return Some(found);
                }
            }
        }
    }
    None
}

#[cfg(windows)]
fn install_platform(installer: &Path, _vdir: &Path) -> Result<PathBuf> {
    use std::process::Command;

    print_info("Running the Postman installer (no admin required)...");
    let status = Command::new(installer).arg("--silent").status();
    if let Ok(status) = &status {
        if !status.success() {
            print_info(&format!(
                "Postman installer returned {}; checking the install",
                status
            ));
        }
    }

    let bin = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("LOCALAPPDATA is not set"))?
        .join("Postman");

    if !bin.join("Postman.exe").exists() {
        anyhow::bail!(
            "Postman did not finish installing. Run the installer manually, then retry: {}",
            installer.display()
        );
    }
    Ok(bin)
}

#[cfg(not(windows))]
fn install_platform(archive: &Path, vdir: &Path, kind: ArchiveType) -> Result<PathBuf> {
    print_info(&t!("ntpkg.extracting"));
    extract_archive(archive, vdir, kind)?;

    if cfg!(target_os = "macos") {
        let app = find_dir(vdir, "Postman.app")
            .ok_or_else(|| anyhow::anyhow!("Postman.app not found in the downloaded archive"))?;
        Ok(app.join("Contents").join("MacOS"))
    } else {
        let binary = find_binary(vdir, "Postman")
            .ok_or_else(|| anyhow::anyhow!("Postman binary not found in the downloaded archive"))?;
        binary
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| anyhow::anyhow!("Postman binary has no parent directory"))
    }
}

pub(crate) fn install_postman(
    name: &str,
    version: &str,
    source: &PackageSource,
    vdir: &Path,
) -> Result<()> {
    let platform_key = platform_key();
    let url = source
        .urls
        .get(&platform_key)
        .ok_or_else(|| anyhow::anyhow!("No Postman download for platform '{platform_key}'"))?;

    let tmp_dir = std::env::temp_dir().join(format!("ntc-install-{name}"));
    if tmp_dir.exists() {
        let _ = fs::remove_dir_all(&tmp_dir);
    }
    fs::create_dir_all(&tmp_dir)?;

    let fname = if cfg!(windows) {
        "postman-installer.exe"
    } else if cfg!(target_os = "macos") {
        "postman.zip"
    } else {
        "postman.tar.gz"
    };
    let archive = tmp_dir.join(fname);

    print_info(&t!("ntpkg.downloading", format!("{name} {version}")));
    download_with_progress(url, &archive)?;

    fs::create_dir_all(vdir)?;

    #[cfg(windows)]
    let bin = install_platform(&archive, vdir)?;
    #[cfg(not(windows))]
    let bin = install_platform(&archive, vdir, source.archive_type)?;

    fs::write(vdir.join(".real_path"), bin.to_string_lossy().as_bytes())
        .context("Failed to write .real_path")?;

    let _ = fs::remove_dir_all(&tmp_dir);

    print_success(&format!("{name} {version} installed at {}", bin.display()));

    let mut manifest = load_manifest()?;
    manifest.add_version(name, version);
    manifest.activate(name, version);
    save_manifest(&manifest)?;

    Ok(())
}

pub(crate) static PKG: Pkg = Pkg {
    name: "postman",
    kind: super::PackageKind::DevOps,
    termux: None,
    description_key: "ntpkg.src_postman",
    versions: fetch_postman_versions,
    source: postman_source,
    install: install_postman,
};
