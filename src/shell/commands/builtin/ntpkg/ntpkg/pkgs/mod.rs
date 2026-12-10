//! One module per package. Each module owns its versions, download source,
//! installer and Termux hint; [`PACKAGES`] is the only list of supported
//! packages in the codebase.

use anyhow::Result;
use std::path::Path;

use super::types::PackageSource;

mod act;
mod aircrack_ng;
mod cloudflare;
mod devops_tool;
mod docker;
mod docker_cli;
mod docker_compose;
mod dotnet;
mod ffmpeg;
mod flutter;
mod freebuff;
mod gh;
mod git;
mod go;
mod hashcat;
mod helm;
mod imagemagick;
pub(crate) mod java;
mod john_the_ripper;
mod kilocode;
mod kind;
mod kotlin;
mod kubectl;
mod kustomize;
mod lua;
mod mimocode;
mod msys2;
mod nginx;
mod nim;
mod nmap;
mod node;
mod omniroute;
mod opencode;
mod php;
mod postman;
mod python;
mod ruby;
mod rust;
mod scala;
mod seclists;
mod sqlite;
mod sqlitestudio;
mod sqlmap;
mod stockfish;
mod swift;
mod tesseract;
mod vscode;
mod wireshark;
mod zig;

pub(crate) mod common;
pub(crate) mod npm_guide;

/// Group shown by `ntpkg avail` and `ntpkg list`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PackageKind {
    ProgramLang,
    Engine,
    AiHarness,
    DevOps,
    CyberSecurity,
    Media,
}

impl PackageKind {
    pub(crate) const ALL: [Self; 6] = [
        Self::ProgramLang,
        Self::Engine,
        Self::AiHarness,
        Self::DevOps,
        Self::CyberSecurity,
        Self::Media,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::ProgramLang => "program_lang",
            Self::Engine => "Engine",
            Self::AiHarness => "AI_Harness",
            Self::DevOps => "DevOps",
            Self::CyberSecurity => "Cyber_Security",
            Self::Media => "Media",
        }
    }
}

/// Everything `ntpkg` needs to know about one package.
///
/// The `install` signature is the one every installer already had, so adding a
/// package means adding one module and one entry to [`PACKAGES`].
pub(crate) struct Pkg {
    pub(crate) name: &'static str,
    pub(crate) kind: PackageKind,
    /// `pkg install` name on Termux; `None` when Termux has no package.
    pub(crate) termux: Option<&'static str>,
    /// Translation key for the one-line description (`ntpkg.src_*`).
    pub(crate) description_key: &'static str,
    pub(crate) versions: fn() -> Result<Vec<String>>,
    pub(crate) source: fn(&str) -> Option<PackageSource>,
    pub(crate) install: fn(&str, &str, &PackageSource, &Path) -> Result<()>,
}

/// Every supported package, alphabetically by `name`.
pub(crate) static PACKAGES: &[&Pkg] = &[
    &act::PKG,
    &aircrack_ng::PKG,
    &cloudflare::PKG,
    &seclists::COMMON_DIRS_PKG,
    &seclists::COMMON_PASSWORDS_PKG,
    &devops_tool::PKG,
    &docker::PKG,
    &docker_cli::PKG,
    &docker_compose::PKG,
    &dotnet::PKG,
    &ffmpeg::PKG,
    &flutter::PKG,
    &freebuff::PKG,
    &gh::PKG,
    &git::PKG,
    &go::PKG,
    &hashcat::PKG,
    &helm::PKG,
    &imagemagick::PKG,
    &java::PKG,
    &john_the_ripper::PKG,
    &kilocode::PKG,
    &kind::PKG,
    &kotlin::PKG,
    &kubectl::PKG,
    &kustomize::PKG,
    &lua::PKG,
    &mimocode::PKG,
    &msys2::PKG,
    &nginx::PKG,
    &nim::PKG,
    &nmap::PKG,
    &node::PKG,
    &omniroute::PKG,
    &opencode::PKG,
    &php::PKG,
    &postman::PKG,
    &python::PKG,
    &seclists::ROCKYOU_PKG,
    &ruby::PKG,
    &rust::PKG,
    &scala::PKG,
    &sqlite::PKG,
    &sqlitestudio::PKG,
    &sqlmap::PKG,
    &stockfish::PKG,
    &seclists::SUBDOMAINS_PKG,
    &swift::PKG,
    &tesseract::PKG,
    &seclists::USERNAMES_PKG,
    &vscode::PKG,
    &wireshark::PKG,
    &zig::PKG,
];

/// Look up a package by its CLI name.
pub(crate) fn find(name: &str) -> Option<&'static Pkg> {
    PACKAGES.iter().copied().find(|pkg| pkg.name == name)
}

/// Group for a package name, used by `avail` and `list`.
pub(crate) fn kind(name: &str) -> Option<PackageKind> {
    find(name).map(|pkg| pkg.kind)
}

/// Every supported package name, in [`PACKAGES`] order (alphabetical).
pub(crate) fn names() -> impl Iterator<Item = &'static str> {
    PACKAGES.iter().map(|pkg| pkg.name)
}

/// A package whose data file cannot be installed by a system package manager.
pub(crate) fn is_data_package(name: &str) -> bool {
    data_file(name).is_some()
}

/// Snapshot version for a package that has no version picker.
pub(crate) fn fixed_version(name: &str) -> Option<&'static str> {
    if data_file(name).is_some() {
        return Some(seclists::VERSION);
    }
    match name {
        "hashcat" => Some(hashcat::VERSION),
        "sqlmap" => Some(sqlmap::VERSION),
        "aircrack-ng" => Some(aircrack_ng::VERSION),
        "nmap" => Some(nmap::VERSION),
        "wireshark" => Some(wireshark::VERSION),
        "john-the-ripper" => Some(john_the_ripper::VERSION),
        _ => None,
    }
}

/// Installed data-file name for a non-executable package.
pub(crate) fn data_file(name: &str) -> Option<&'static str> {
    seclists::data_file(name)
}

/// Every package paired with its localized one-line description.
pub(crate) fn with_descriptions() -> Vec<(&'static str, String)> {
    PACKAGES
        .iter()
        .map(|pkg| (pkg.name, crate::t!(pkg.description_key)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::seclists;
    use super::PACKAGES;
    use super::{find, names};

    #[test]
    fn package_set_is_unique_and_complete() {
        assert_eq!(PACKAGES.len(), 53, "supported package count drifted");
        let mut seen = std::collections::HashSet::new();
        for pkg in PACKAGES {
            assert!(!pkg.name.is_empty(), "package with empty name");
            assert!(seen.insert(pkg.name), "duplicate package '{}'", pkg.name);
            assert!(!pkg.description_key.is_empty());
            assert!(
                pkg.description_key.starts_with("ntpkg.src_"),
                "{} uses an unexpected description key",
                pkg.name
            );
        }
    }

    #[test]
    fn every_package_has_a_type_and_every_type_is_used() {
        use super::PackageKind;
        for pkg in PACKAGES {
            assert!(
                PackageKind::ALL.contains(&pkg.kind),
                "{} has an invalid type",
                pkg.name
            );
        }
        for kind in PackageKind::ALL {
            assert!(
                PACKAGES.iter().any(|pkg| pkg.kind == kind),
                "no package uses type '{}'",
                kind.label()
            );
        }
    }

    #[test]
    fn data_packages_have_a_fixed_version_and_file() {
        for name in [
            "rockyou",
            "common-passwords",
            "common-dirs",
            "subdomains",
            "usernames",
        ] {
            assert!(super::is_data_package(name), "{name} is not a data package");
            assert_eq!(super::fixed_version(name), Some(seclists::VERSION));
            assert!(super::data_file(name).is_some(), "{name} has no data file");
        }
        assert!(!super::is_data_package("python"));
        assert!(super::fixed_version("python").is_none());
        for name in [
            "hashcat",
            "sqlmap",
            "aircrack-ng",
            "nmap",
            "wireshark",
            "john-the-ripper",
        ] {
            assert!(
                super::fixed_version(name).is_some(),
                "{name} needs a fixed version"
            );
        }
    }

    #[test]
    fn every_name_round_trips_through_find() {
        for name in names() {
            let pkg = find(name).unwrap_or_else(|| panic!("find('{name}') returned None"));
            assert_eq!(pkg.name, name);
        }
        assert!(find("not-a-package").is_none());
    }

    #[test]
    fn every_description_key_resolves_in_all_language_packs() {
        use crate::utils::config::lang::{en, lo, th, zh};
        for (lang, map) in [
            ("en", en::build_map()),
            ("lo", lo::build_map()),
            ("th", th::build_map()),
            ("zh", zh::build_map()),
        ] {
            for pkg in PACKAGES {
                assert!(
                    map.contains_key(pkg.description_key),
                    "{} is missing '{}'",
                    lang,
                    pkg.description_key
                );
            }
        }
    }
}
