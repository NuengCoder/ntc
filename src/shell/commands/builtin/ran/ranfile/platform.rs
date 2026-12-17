//! Platform scoping for ran targets.
//!
//! A target may name the platforms it belongs to (`os = ["windows"]`, or
//! `os = ["linux@arch"]` for one distribution). An empty list means "every
//! platform", so existing ranfiles keep working. The test runs against the
//! host tags, so a Windows-only packaging step is skipped on Linux — and a
//! dependency that does not apply is skipped with it, instead of failing
//! halfway through a release.

use std::sync::OnceLock;

/// Canonical platform names a target may use.
pub(crate) const KNOWN: &[&str] = &["windows", "linux", "mac", "android", "termux", "wsl"];

/// Distros accepted after `linux@`, taken from the `ID` / `ID_LIKE` values
/// `/etc/os-release` publishes. A target only runs where the host matches, so
/// this list exists to catch typos, not to limit what is possible.
pub(crate) const DISTROS: &[&str] = &[
    "almalinux",
    "alpine",
    "amzn",
    "arch",
    "artix",
    "cachyos",
    "centos",
    "debian",
    "deepin",
    "elementary",
    "endeavouros",
    "fedora",
    "funtoo",
    "garuda",
    "gentoo",
    "kali",
    "linuxmint",
    "manjaro",
    "mx",
    "neon",
    "nixos",
    "nobara",
    "ol",
    "opensuse",
    "opensuse-leap",
    "opensuse-tumbleweed",
    "parrot",
    "pop",
    "postmarketos",
    "raspbian",
    "rhel",
    "rocky",
    "slackware",
    "sles",
    "solus",
    "steamos",
    "suse",
    "ubuntu",
    "void",
    "zorin",
];

/// Distros named in `ran help` / `ran check` hints.
const DISTRO_EXAMPLES: &[&str] = &["arch", "debian", "ubuntu", "fedora"];

/// Spellings that mean "every platform".
const ANY: &[&str] = &["any", "all", "*"];

/// Canonical name for a platform spelling, when it names one we know.
pub(crate) fn canonical(tag: &str) -> Option<String> {
    let lower = tag.trim().to_ascii_lowercase();
    let platform = match lower.as_str() {
        "windows" | "win" | "win32" | "win64" => "windows",
        "linux" => "linux",
        "mac" | "macos" | "osx" | "darwin" => "mac",
        "android" => "android",
        "termux" => "termux",
        "wsl" | "wsl2" => "wsl",
        _ => {
            let distro = lower.strip_prefix("linux@")?;
            return canonical_distro(distro).map(|id| format!("linux@{}", id));
        }
    };
    Some(platform.to_string())
}

/// Canonical distro id (`ID`/`ID_LIKE` spelling), when it is one we know.
fn canonical_distro(raw: &str) -> Option<&'static str> {
    let id = match raw.trim() {
        "archlinux" => "arch",
        "alma" => "almalinux",
        "mint" => "linuxmint",
        "oracle" => "ol",
        other => other,
    };
    DISTROS.iter().find(|known| **known == id).copied()
}

/// True when `tag` says "every platform".
pub(crate) fn is_any(tag: &str) -> bool {
    ANY.contains(&tag.trim().to_ascii_lowercase().as_str())
}

/// Tags for the machine ntc runs on.
///
/// `termux` and `wsl` are additive: both are Linux, but a target may single
/// them out when a command differs from plain desktop Linux. So is
/// `linux@<distro>`: an Ubuntu host also answers to `linux@debian` through
/// `ID_LIKE`, so a target scoped to the family keeps running on its members.
pub(crate) fn host_tags() -> &'static [String] {
    static HOST: OnceLock<Vec<String>> = OnceLock::new();
    HOST.get_or_init(detect_host).as_slice()
}

fn detect_host() -> Vec<String> {
    #[allow(unused_mut)]
    let mut tags: Vec<String> = Vec::new();
    #[cfg(windows)]
    tags.push("windows".to_string());
    #[cfg(target_os = "macos")]
    tags.push("mac".to_string());
    #[cfg(any(target_os = "linux", target_os = "android"))]
    tags.push("linux".to_string());
    #[cfg(target_os = "android")]
    tags.push("android".to_string());
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("PREFIX")
            .map(|value| value.to_string_lossy().contains("com.termux"))
            .unwrap_or(false)
            || std::env::var_os("TERMUX_VERSION").is_some()
        {
            tags.push("termux".to_string());
        }
        if std::env::var_os("WSL_DISTRO_NAME").is_some()
            || std::env::var_os("WSL_INTEROP").is_some()
        {
            tags.push("wsl".to_string());
        }
        if let Some(distro) = crate::shell::ext_complete::platform::distro() {
            if let Some(id) = canonical_distro(&distro.id) {
                tags.push(format!("linux@{}", id));
            }
            for liked in &distro.id_like {
                if let Some(id) = canonical_distro(liked) {
                    let tag = format!("linux@{}", id);
                    if !tags.contains(&tag) {
                        tags.push(tag);
                    }
                }
            }
        }
    }
    tags
}

/// `os` entries that are neither a known platform nor "any".
pub(crate) fn unknown(os: &[String]) -> Vec<String> {
    os.iter()
        .filter(|tag| !is_any(tag) && canonical(tag).is_none())
        .cloned()
        .collect()
}

/// True when a target restricted to `os` may run here.
///
/// An empty list, or any spelling of "any", means the target belongs to every
/// platform. An unknown entry matches nothing, which keeps a typo from
/// silently running Windows-only work everywhere; [`unknown`] is what
/// `ran check` reports.
pub(crate) fn applies(os: &[String]) -> bool {
    if os.is_empty() {
        return true;
    }
    let host = host_tags();
    os.iter().any(|tag| {
        if is_any(tag) {
            return true;
        }
        matches!(canonical(tag), Some(name) if host.contains(&name))
    })
}

/// Human label for a target's `os` list (`windows, linux@arch`).
pub(crate) fn label(os: &[String]) -> String {
    os.iter()
        .map(|tag| canonical(tag).unwrap_or_else(|| tag.trim().to_string()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Accepted spellings, for a diagnostic that names what would have worked.
pub(crate) fn accepted() -> String {
    format!(
        "{}, linux@<distro> (e.g. {})",
        KNOWN.join(", "),
        DISTRO_EXAMPLES.join(", ")
    )
}

/// This machine, for messages.
pub(crate) fn host_label() -> String {
    let host = host_tags();
    if host.is_empty() {
        std::env::consts::OS.to_string()
    } else {
        host.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|tag| tag.to_string()).collect()
    }

    #[test]
    fn spellings_map_to_one_canonical_name() {
        assert_eq!(canonical("WIN").as_deref(), Some("windows"));
        assert_eq!(canonical("win64").as_deref(), Some("windows"));
        assert_eq!(canonical("osx").as_deref(), Some("mac"));
        assert_eq!(canonical("darwin").as_deref(), Some("mac"));
        assert_eq!(canonical("macos").as_deref(), Some("mac"));
        assert_eq!(canonical(" plan9 "), None);
    }

    #[test]
    fn distro_tags_use_the_os_release_spelling() {
        assert_eq!(
            canonical("linux@Arch").as_deref(),
            Some("linux@arch")
        );
        assert_eq!(
            canonical("linux@archlinux").as_deref(),
            Some("linux@arch")
        );
        assert_eq!(
            canonical("linux@Ubuntu").as_deref(),
            Some("linux@ubuntu")
        );
        // Unknown distros are typos, not silent matches.
        assert_eq!(canonical("linux@ubutnu"), None);
        assert_eq!(canonical("linux@"), None);
        assert_eq!(canonical("win@arch"), None);
    }

    #[test]
    fn an_empty_list_or_any_runs_everywhere() {
        assert!(applies(&[]));
        assert!(applies(&os(&["any"])));
        assert!(applies(&os(&["all", "windows"])));
    }

    #[test]
    fn the_host_platform_is_recognised() {
        let own = if cfg!(windows) {
            "windows"
        } else if cfg!(target_os = "macos") {
            "mac"
        } else {
            "linux"
        };
        assert!(applies(&os(&[own])));
        assert!(host_tags().iter().any(|tag| tag == own));
    }

    #[test]
    fn another_platform_and_a_typo_do_not_apply() {
        let other = if cfg!(windows) { "linux" } else { "windows" };
        assert!(!applies(&os(&[other])));
        assert!(!applies(&os(&["winows"])));
        assert_eq!(
            unknown(&os(&["winows", "windows", "any", "linux@ubutnu"])),
            vec!["winows".to_string(), "linux@ubutnu".to_string()]
        );
    }

    #[test]
    fn a_distro_target_runs_only_on_that_distro() {
        let all = ["arch", "debian", "ubuntu", "fedora"];
        let host = host_tags();
        for distro in all {
            let tag = format!("linux@{}", distro);
            assert_eq!(
                applies(&os(&[&tag])),
                host.contains(&tag),
                "{tag} should follow the host tags {:?}",
                host
            );
        }
        if cfg!(windows) {
            assert!(!applies(&os(&["linux@arch"])));
        }
    }

    #[test]
    fn labels_use_canonical_names() {
        assert_eq!(label(&os(&["win", "macos"])), "windows, mac");
        assert_eq!(label(&os(&["linux@arch"])), "linux@arch");
        assert!(!host_label().is_empty());
        assert!(accepted().contains("linux@<distro>"));
    }
}
