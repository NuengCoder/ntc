//! aircrack-ng — Wi-Fi security auditing suite.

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

pub(crate) const VERSION: &str = "1.7";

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
            format!("https://download.aircrack-ng.org/aircrack-ng-{VERSION}-win.zip"),
        );
    }

    Some(PackageSource {
        name: "aircrack-ng".to_string(),
        version: version.to_string(),
        urls,
        sha256: HashMap::new(),
        archive_type: ArchiveType::Zip,
    })
}

pub(crate) fn install_aircrack(
    name: &str,
    version: &str,
    source: &PackageSource,
    vdir: &Path,
) -> Result<()> {
    #[cfg(windows)]
    {
        let (tmp_dir, extracted) = download_and_extract_asset(name, version, source)?;
        let exe = find_binary(&extracted, "aircrack-ng")
            .ok_or_else(|| anyhow::anyhow!("Could not find aircrack-ng.exe in the archive"))?;
        let bin = exe
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Invalid aircrack-ng archive layout"))?;

        fs::create_dir_all(vdir)?;
        copy_recursive(bin, vdir)?;
        if find_binary(vdir, "aircrack-ng").is_none() {
            anyhow::bail!(
                "aircrack-ng.exe is missing after extraction; antivirus software may have removed it"
            );
        }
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
    name: "aircrack-ng",
    kind: super::PackageKind::CyberSecurity,
    termux: Some("aircrack-ng"),
    description_key: "ntpkg.src_aircrack_ng",
    versions,
    source,
    install: install_aircrack,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aircrack_source_points_at_the_official_windows_zip() {
        let src = source(VERSION).expect("aircrack source");
        if let Some(url) = src.urls.get(&platform_key()) {
            assert!(
                url.ends_with("aircrack-ng-1.7-win.zip"),
                "unexpected URL: {url}"
            );
        }
        assert_eq!(src.archive_type, ArchiveType::Zip);
        assert!(source("1.6").is_none());
    }
}
