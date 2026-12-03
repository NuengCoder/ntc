//! nmap — network discovery and port scanner.

#[cfg(windows)]
use super::super::download::find_binary;
use super::super::types::{ArchiveType, PackageSource};
use super::common::platform_key;
#[cfg(windows)]
use super::common::{copy_recursive, download_and_extract_asset, record_install};
use super::Pkg;
#[cfg(windows)]
use crate::output::print_success;
use anyhow::Result;
use std::collections::HashMap;
#[cfg(windows)]
use std::fs;
use std::path::Path;

/// Latest official Windows portable build. Newer Nmap releases only ship a
/// self-installer that requires Npcap and administrator rights, so ntpkg uses
/// this standalone zip instead.
pub(crate) const VERSION: &str = "7.92";

fn versions() -> Result<Vec<String>> {
    Ok(vec![VERSION.to_string()])
}

fn source(version: &str) -> Option<PackageSource> {
    if version != VERSION {
        return None;
    }

    let key = platform_key();
    let mut urls = HashMap::new();
    if key.starts_with("windows-") {
        urls.insert(
            key,
            format!("https://nmap.org/dist/nmap-{VERSION}-win32.zip"),
        );
    }

    Some(PackageSource {
        name: "nmap".to_string(),
        version: version.to_string(),
        urls,
        sha256: HashMap::new(),
        archive_type: ArchiveType::Zip,
    })
}

pub(crate) fn install_nmap(
    name: &str,
    version: &str,
    source: &PackageSource,
    vdir: &Path,
) -> Result<()> {
    #[cfg(windows)]
    {
        let (tmp_dir, extracted) = download_and_extract_asset(name, version, source)?;
        let exe = find_binary(&extracted, "nmap")
            .ok_or_else(|| anyhow::anyhow!("Could not find nmap.exe in the archive"))?;
        let root = exe
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Invalid Nmap archive layout"))?;

        fs::create_dir_all(vdir)?;
        copy_recursive(root, vdir)?;
        let _ = fs::remove_dir_all(&tmp_dir);

        record_install(name, version)?;
        print_success(&format!("{name} {version} installed at {}", vdir.display()));
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = (version, source, vdir);
        anyhow::bail!("{name} prebuilt packages are Windows-only; use your system package manager")
    }
}

pub(crate) static PKG: Pkg = Pkg {
    name: "nmap",
    kind: super::PackageKind::CyberSecurity,
    termux: Some("nmap"),
    description_key: "ntpkg.src_nmap",
    versions,
    source,
    install: install_nmap,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nmap_source_uses_the_portable_zip() {
        let src = source(VERSION).expect("nmap source");
        if let Some(url) = src.urls.get(&platform_key()) {
            assert!(
                url.ends_with("nmap-7.92-win32.zip"),
                "unexpected URL: {url}"
            );
        }
        assert_eq!(src.archive_type, ArchiveType::Zip);
        assert!(source("7.95").is_none());
    }
}
