//! sqlmap — automatic SQL injection and database takeover tool.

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

pub(crate) const VERSION: &str = "1.10";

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
            format!("https://codeload.github.com/sqlmapproject/sqlmap/zip/refs/tags/{VERSION}"),
        );
    }

    Some(PackageSource {
        name: "sqlmap".to_string(),
        version: version.to_string(),
        urls,
        sha256: HashMap::new(),
        archive_type: ArchiveType::Zip,
    })
}

pub(crate) fn install_sqlmap(
    name: &str,
    version: &str,
    source: &PackageSource,
    vdir: &Path,
) -> Result<()> {
    #[cfg(windows)]
    {
        let (tmp_dir, extracted) = download_and_extract_asset(name, version, source)?;
        let script = find_sqlmap_script(&extracted)
            .ok_or_else(|| anyhow::anyhow!("Could not find sqlmap.py in the archive"))?;
        let root = script
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Invalid sqlmap archive layout"))?;

        fs::create_dir_all(vdir)?;
        copy_recursive(root, vdir)?;
        fs::write(
            vdir.join("sqlmap.bat"),
            "@echo off\r\n\
             where py >nul 2>nul\r\n\
             if not errorlevel 1 (\r\n\
               py -3 \"%~dp0sqlmap.py\" %*\r\n\
             ) else (\r\n\
               python \"%~dp0sqlmap.py\" %*\r\n\
             )\r\n",
        )?;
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

#[cfg(windows)]
fn find_sqlmap_script(dir: &Path) -> Option<std::path::PathBuf> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_sqlmap_script(&path) {
                    return Some(found);
                }
            } else if path.file_name().and_then(|n| n.to_str()) == Some("sqlmap.py") {
                return Some(path);
            }
        }
    }
    None
}

pub(crate) static PKG: Pkg = Pkg {
    name: "sqlmap",
    kind: super::PackageKind::CyberSecurity,
    termux: Some("sqlmap"),
    description_key: "ntpkg.src_sqlmap",
    versions,
    source,
    install: install_sqlmap,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlmap_source_uses_the_pinned_github_tag() {
        let src = source(VERSION).expect("sqlmap source");
        if let Some(url) = src.urls.get(&platform_key()) {
            assert!(url.ends_with("/tags/1.10"), "unexpected URL: {url}");
        }
        assert_eq!(src.archive_type, ArchiveType::Zip);
        assert!(source("1.9").is_none());
    }
}
