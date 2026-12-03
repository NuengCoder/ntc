//! hashcat — GPU password cracker (Windows release build).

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

pub(crate) const VERSION: &str = "8.0.0";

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
            format!(
                "https://github.com/hashcat/hashcat/releases/download/v{VERSION}/hashcat-{VERSION}.7z"
            ),
        );
    }

    Some(PackageSource {
        name: "hashcat".to_string(),
        version: version.to_string(),
        urls,
        sha256: HashMap::new(),
        archive_type: ArchiveType::SevenZ,
    })
}

pub(crate) fn install_hashcat(
    name: &str,
    version: &str,
    source: &PackageSource,
    vdir: &Path,
) -> Result<()> {
    #[cfg(windows)]
    {
        let (tmp_dir, extracted) = download_and_extract_asset(name, version, source)?;
        let exe = find_binary(&extracted, "hashcat")
            .ok_or_else(|| anyhow::anyhow!("Could not find hashcat.exe in the archive"))?;
        let root = exe
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Invalid hashcat archive layout"))?;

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
    name: "hashcat",
    kind: super::PackageKind::CyberSecurity,
    termux: Some("hashcat"),
    description_key: "ntpkg.src_hashcat",
    versions,
    source,
    install: install_hashcat,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashcat_source_is_pinned_to_the_seven_zip_release() {
        let src = source(VERSION).expect("hashcat source");
        if let Some(url) = src.urls.get(&platform_key()) {
            assert!(url.contains("hashcat-8.0.0.7z"), "unexpected URL: {url}");
        }
        assert_eq!(src.archive_type, ArchiveType::SevenZ);
        assert!(source("0.0.0").is_none());
    }
}
