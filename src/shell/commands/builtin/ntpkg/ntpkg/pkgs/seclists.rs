//! SecLists — pinned password, path, subdomain and username wordlists.
//!
//! Every download points at the same SecLists commit and is checked against a
//! SHA-256 before it is installed. rockyou arrives as a tarball; the smaller
//! lists are plain text files.

use super::super::download::{download_with_progress, extract_archive, verify_sha256};
use super::super::manager::{load_manifest, save_manifest};
use super::super::types::{bin_dir, ArchiveType, PackageSource};
use super::common::platform_key;
use super::Pkg;
use crate::output::print_info;
use crate::t;
use anyhow::{bail, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Snapshot name shown by `ntpkg available` and `ntpkg list`.
pub(crate) const VERSION: &str = "2026.11";

const SOURCE_COMMIT: &str = "c34ab251571b9c5e7c93d2e258d0c5b1a678a01c";

struct Spec {
    name: &'static str,
    file: &'static str,
    path: &'static str,
    /// SHA-256 of the installed file.
    sha256: &'static str,
    /// Present for tarballs: SHA-256 of the downloaded archive.
    archive_sha256: Option<&'static str>,
    description_key: &'static str,
}

const ROCKYOU: Spec = Spec {
    name: "rockyou",
    file: "rockyou.txt",
    path: "Passwords/Leaked-Databases/rockyou.txt.tar.gz",
    sha256: "6dfa76aa0e02303994fd1062d0ac983f0b69ece5474d85a5bba36362e19c1076",
    archive_sha256: Some("47c070a029bcdb4cbd0e02c69fed136ef46dce4048ddbadf177daa5e885b8172"),
    description_key: "ntpkg.src_rockyou",
};

const COMMON_PASSWORDS: Spec = Spec {
    name: "common-passwords",
    file: "100k-most-used-passwords-NCSC.txt",
    path: "Passwords/Common-Credentials/100k-most-used-passwords-NCSC.txt",
    sha256: "c2e5696882c603b76bb67a47ee970897e5a76fc4c3f5547abe3d0ca340c576e0",
    archive_sha256: None,
    description_key: "ntpkg.src_common_passwords",
};

const COMMON_DIRS: Spec = Spec {
    name: "common-dirs",
    file: "common.txt",
    path: "Discovery/Web-Content/common.txt",
    sha256: "47fb86ca6fb3f97e5491161581900d6d99851fb16764eacddf16aa85617c956a",
    archive_sha256: None,
    description_key: "ntpkg.src_common_dirs",
};

const SUBDOMAINS: Spec = Spec {
    name: "subdomains",
    file: "subdomains-top1million-5000.txt",
    path: "Discovery/DNS/subdomains-top1million-5000.txt",
    sha256: "e331367c140298cb179114fdeefa78f58f696219f0dec017a28bb79487cfcf19",
    archive_sha256: None,
    description_key: "ntpkg.src_subdomains",
};

const USERNAMES: Spec = Spec {
    name: "usernames",
    file: "top-usernames-shortlist.txt",
    path: "Usernames/top-usernames-shortlist.txt",
    sha256: "dc44775d12dcdb4027017623ffaa935a018944839ce4b204ccb0c6ef566db5dd",
    archive_sha256: None,
    description_key: "ntpkg.src_usernames",
};

const SPECS: &[Spec] = &[
    ROCKYOU,
    COMMON_PASSWORDS,
    COMMON_DIRS,
    SUBDOMAINS,
    USERNAMES,
];

fn spec(name: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec.name == name)
}

pub(crate) fn data_file(name: &str) -> Option<&'static str> {
    spec(name).map(|spec| spec.file)
}

fn versions() -> Result<Vec<String>> {
    Ok(vec![VERSION.to_string()])
}

fn source(name: &str, version: &str) -> Option<PackageSource> {
    let spec = spec(name)?;
    if version != VERSION {
        return None;
    }

    let key = platform_key();
    let mut urls = HashMap::new();
    urls.insert(
        key.clone(),
        format!(
            "https://raw.githubusercontent.com/danielmiessler/SecLists/{SOURCE_COMMIT}/{}",
            spec.path
        ),
    );
    let mut sha256 = HashMap::new();
    sha256.insert(key, spec.archive_sha256.unwrap_or(spec.sha256).to_string());

    Some(PackageSource {
        name: spec.name.to_string(),
        version: version.to_string(),
        urls,
        sha256,
        archive_type: ArchiveType::TarGz,
    })
}

fn install(name: &str, version: &str, source: &PackageSource, vdir: &Path) -> Result<()> {
    let spec = spec(name).ok_or_else(|| anyhow::anyhow!("Unknown SecLists wordlist '{name}'"))?;
    let key = platform_key();
    let url = source
        .urls
        .get(&key)
        .ok_or_else(|| anyhow::anyhow!("No download URL for platform '{key}'"))?;
    let expected = source
        .sha256
        .get(&key)
        .ok_or_else(|| anyhow::anyhow!("No SHA-256 for platform '{key}'"))?;

    let result = (|| -> Result<()> {
        fs::create_dir_all(vdir)?;
        let target_dir = bin_dir(name, version);
        fs::create_dir_all(&target_dir)?;
        let target = target_dir.join(spec.file);

        print_info(&t!(
            "ntpkg.downloading",
            format!("{} ({VERSION})", spec.file)
        ));

        if spec.archive_sha256.is_some() {
            let archive = vdir.join("source.tar.gz");
            download_with_progress(url, &archive)?;
            verify_sha256(&archive, expected)?;
            print_info(&t!("ntpkg.extracting"));
            extract_archive(&archive, vdir, ArchiveType::TarGz)?;
            let extracted = vdir.join(spec.file);
            if !extracted.is_file() {
                bail!("The archive did not contain {}", spec.file);
            }
            verify_sha256(&extracted, spec.sha256)?;
            if extracted != target {
                if fs::rename(&extracted, &target).is_err() {
                    fs::copy(&extracted, &target)?;
                    fs::remove_file(&extracted)?;
                }
            }
            fs::remove_file(&archive)?;
        } else {
            download_with_progress(url, &target)?;
            verify_sha256(&target, spec.sha256)?;
        }

        let mut manifest = load_manifest()?;
        if !manifest.is_installed(name, version) {
            manifest.add_version(name, version);
        }
        manifest.activate(name, version);
        save_manifest(&manifest)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(vdir);
    }
    result
}

fn rockyou_source(version: &str) -> Option<PackageSource> {
    source("rockyou", version)
}

fn common_passwords_source(version: &str) -> Option<PackageSource> {
    source("common-passwords", version)
}

fn common_dirs_source(version: &str) -> Option<PackageSource> {
    source("common-dirs", version)
}

fn subdomains_source(version: &str) -> Option<PackageSource> {
    source("subdomains", version)
}

fn usernames_source(version: &str) -> Option<PackageSource> {
    source("usernames", version)
}

pub(crate) static ROCKYOU_PKG: Pkg = Pkg {
    name: "rockyou",
    kind: super::PackageKind::CyberSecurity,
    termux: None,
    description_key: ROCKYOU.description_key,
    versions,
    source: rockyou_source,
    install,
};

pub(crate) static COMMON_PASSWORDS_PKG: Pkg = Pkg {
    name: "common-passwords",
    kind: super::PackageKind::CyberSecurity,
    termux: None,
    description_key: COMMON_PASSWORDS.description_key,
    versions,
    source: common_passwords_source,
    install,
};

pub(crate) static COMMON_DIRS_PKG: Pkg = Pkg {
    name: "common-dirs",
    kind: super::PackageKind::CyberSecurity,
    termux: None,
    description_key: COMMON_DIRS.description_key,
    versions,
    source: common_dirs_source,
    install,
};

pub(crate) static SUBDOMAINS_PKG: Pkg = Pkg {
    name: "subdomains",
    kind: super::PackageKind::CyberSecurity,
    termux: None,
    description_key: SUBDOMAINS.description_key,
    versions,
    source: subdomains_source,
    install,
};

pub(crate) static USERNAMES_PKG: Pkg = Pkg {
    name: "usernames",
    kind: super::PackageKind::CyberSecurity,
    termux: None,
    description_key: USERNAMES.description_key,
    versions,
    source: usernames_source,
    install,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wordlist_is_unique_and_pinned() {
        let mut names = std::collections::HashSet::new();
        for spec in SPECS {
            assert!(names.insert(spec.name), "duplicate '{}'", spec.name);
            assert!(!spec.file.is_empty());
            assert!(
                spec.path.starts_with("Passwords/")
                    || spec.path.starts_with("Discovery/")
                    || spec.path.starts_with("Usernames/")
            );
            assert_eq!(spec.sha256.len(), 64);
            if let Some(archive) = spec.archive_sha256 {
                assert_eq!(archive.len(), 64);
            }
            assert!(source(spec.name, VERSION).is_some());
            assert!(source(spec.name, "latest").is_none());
        }
    }

    #[test]
    fn source_is_commit_pinned_and_carries_the_archive_checksum_for_rockyou() {
        let rockyou = source("rockyou", VERSION).expect("rockyou source");
        let url = rockyou.urls.values().next().expect("url");
        assert!(url.contains(SOURCE_COMMIT));
        assert!(url.ends_with("rockyou.txt.tar.gz"));
        assert_eq!(
            rockyou.sha256.values().next().map(String::as_str),
            ROCKYOU.archive_sha256
        );
    }

    #[test]
    fn plain_lists_download_the_file_checksum() {
        let common = source("common-dirs", VERSION).expect("common-dirs source");
        assert_eq!(
            common.sha256.values().next().map(String::as_str),
            Some(COMMON_DIRS.sha256)
        );
    }
}
