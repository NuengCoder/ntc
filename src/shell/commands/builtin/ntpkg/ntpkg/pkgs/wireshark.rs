//! wireshark — network protocol analyzer (Wireshark GUI and tshark).

#[cfg(windows)]
use super::super::download::{download_with_progress, find_binary};
use super::super::types::{ArchiveType, PackageSource};
use super::common::platform_key;
#[cfg(windows)]
use super::common::{copy_recursive, record_install};
use super::Pkg;
#[cfg(windows)]
use crate::output::{print_info, print_success};
#[cfg(windows)]
use crate::t;
#[cfg(windows)]
use anyhow::Context;
use anyhow::Result;
use std::collections::HashMap;
#[cfg(windows)]
use std::fs;
use std::path::Path;
#[cfg(windows)]
use std::process::Command;

pub(crate) const VERSION: &str = "4.6.10";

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
            format!("https://www.wireshark.org/download/win64/Wireshark-{VERSION}-x64.msi"),
        );
    }

    Some(PackageSource {
        name: "wireshark".to_string(),
        version: version.to_string(),
        urls,
        sha256: HashMap::new(),
        archive_type: ArchiveType::Msi,
    })
}

pub(crate) fn install_wireshark(
    name: &str,
    version: &str,
    source: &PackageSource,
    vdir: &Path,
) -> Result<()> {
    #[cfg(windows)]
    {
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
        let msi = tmp_dir.join("Wireshark.msi");
        download_with_progress(url, &msi)?;

        // Administrative extraction lays out the files without registering
        // Wireshark system-wide or requiring Npcap.
        let layout = tmp_dir.join("layout");
        fs::create_dir_all(&layout)?;
        print_info(&t!("ntpkg.extracting"));
        let target = format!("TARGETDIR={}", layout.display());
        let msi_arg = msi.to_string_lossy().to_string();
        let status = Command::new("msiexec")
            .args(["/a", msi_arg.as_str(), "/qn", target.as_str()])
            .status()
            .context("Failed to run msiexec for Wireshark")?;
        if !status.success() {
            let _ = fs::remove_dir_all(&tmp_dir);
            anyhow::bail!("Wireshark MSI extraction failed with {status}");
        }

        let exe = find_binary(&layout, "Wireshark")
            .or_else(|| find_binary(&layout, "tshark"))
            .ok_or_else(|| anyhow::anyhow!("Could not find Wireshark or tshark in the MSI"))?;
        let bin = exe
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Invalid Wireshark layout"))?;

        fs::create_dir_all(vdir)?;
        copy_recursive(bin, vdir)?;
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
    name: "wireshark",
    kind: super::PackageKind::CyberSecurity,
    termux: None,
    description_key: "ntpkg.src_wireshark",
    versions,
    source,
    install: install_wireshark,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wireshark_source_points_at_the_official_msi() {
        let src = source(VERSION).expect("wireshark source");
        if let Some(url) = src.urls.get(&platform_key()) {
            assert!(
                url.ends_with("Wireshark-4.6.10-x64.msi"),
                "unexpected URL: {url}"
            );
        }
        assert_eq!(src.archive_type, ArchiveType::Msi);
        assert!(source("4.4.20").is_none());
    }
}
