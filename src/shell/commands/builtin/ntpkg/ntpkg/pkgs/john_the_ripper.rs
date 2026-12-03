//! john-the-ripper — John the Ripper jumbo Windows build.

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

pub(crate) const VERSION: &str = "1.9.1-ce";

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
                "https://github.com/openwall/john-packages/releases/download/v{VERSION}/winX64_1_JtR.7z"
            ),
        );
    }

    Some(PackageSource {
        name: "john-the-ripper".to_string(),
        version: version.to_string(),
        urls,
        sha256: HashMap::new(),
        archive_type: ArchiveType::SevenZ,
    })
}

pub(crate) fn install_john(
    name: &str,
    version: &str,
    source: &PackageSource,
    vdir: &Path,
) -> Result<()> {
    #[cfg(windows)]
    {
        let (tmp_dir, extracted) = download_and_extract_asset(name, version, source)?;
        let exe = find_binary(&extracted, "john")
            .ok_or_else(|| anyhow::anyhow!("Could not find john.exe in the archive"))?;
        let run_dir = exe
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Invalid John the Ripper archive layout"))?;

        fs::create_dir_all(vdir)?;
        copy_recursive(run_dir, vdir)?;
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
    name: "john-the-ripper",
    kind: super::PackageKind::CyberSecurity,
    termux: None,
    description_key: "ntpkg.src_john_the_ripper",
    versions,
    source,
    install: install_john,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn john_source_uses_the_jumbo_windows_build() {
        let src = source(VERSION).expect("john source");
        if let Some(url) = src.urls.get(&platform_key()) {
            assert!(url.contains("winX64_1_JtR.7z"), "unexpected URL: {url}");
        }
        assert_eq!(src.archive_type, ArchiveType::SevenZ);
        assert!(source("1.9.0").is_none());
    }
}
