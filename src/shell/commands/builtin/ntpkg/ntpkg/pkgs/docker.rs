//! docker — Docker Desktop (GUI + engine + compose), installed from Docker's
//! own platform installers. The standalone CLI binaries are `docker-cli`.

use super::super::download::download_with_progress;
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
use std::io::Read;
use std::path::Path;
use std::path::PathBuf;

/// Sparkle appcast Docker publishes per platform: one item with the current
/// version and that build's installer URL.
fn appcast_url(key: &str) -> Option<&'static str> {
    match key {
        "windows-x86_64" => Some("https://desktop.docker.com/win/main/amd64/appcast.xml"),
        "macos-x86_64" => Some("https://desktop.docker.com/mac/main/amd64/appcast.xml"),
        "macos-aarch64" => Some("https://desktop.docker.com/mac/main/arm64/appcast.xml"),
        "linux-x86_64" => Some("https://desktop.docker.com/linux/main/amd64/appcast.xml"),
        "linux-aarch64" => Some("https://desktop.docker.com/linux/main/arm64/appcast.xml"),
        _ => None,
    }
}

struct DesktopRelease {
    version: String,
    url: String,
}

fn attr_value<'a>(xml: &'a str, key: &str) -> Option<&'a str> {
    let start = xml.find(key)? + key.len();
    let rest = &xml[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn fetch_appcast(key: &str) -> Result<DesktopRelease> {
    let url = appcast_url(key)
        .ok_or_else(|| anyhow::anyhow!("Docker Desktop has no installer for '{key}'"))?;
    let response = ureq::get(url)
        .call()
        .with_context(|| format!("Failed to fetch Docker Desktop release info for {key}"))?;

    let mut body = response.into_body();
    let mut xml = String::new();
    body.as_reader()
        .read_to_string(&mut xml)
        .context("Failed to read Docker Desktop appcast")?;

    let version = attr_value(&xml, "sparkle:shortVersionString=\"")
        .map(str::to_string)
        .or_else(|| {
            let start = xml.find("<title>Version ")? + "<title>Version ".len();
            let rest = &xml[start..];
            rest.find(' ').map(|end| rest[..end].to_string())
        })
        .ok_or_else(|| anyhow::anyhow!("Docker Desktop appcast has no version"))?;

    let url = attr_value(&xml, "enclosure url=\"")
        .ok_or_else(|| anyhow::anyhow!("Docker Desktop appcast has no installer URL"))?
        // The Windows enclosure URL contains spaces.
        .replace(' ', "%20");

    Ok(DesktopRelease { version, url })
}

fn fetch_docker_versions() -> Result<Vec<String>> {
    let release = fetch_appcast(&platform_key())?;
    Ok(vec![release.version])
}

fn docker_source(version: &str) -> Option<PackageSource> {
    let key = platform_key();
    let release = fetch_appcast(&key).ok()?;

    let mut urls = HashMap::new();
    urls.insert(key, release.url);

    let archive_type = if cfg!(windows) {
        ArchiveType::Msi
    } else if cfg!(target_os = "macos") {
        ArchiveType::Pkg
    } else {
        ArchiveType::Tar
    };

    Some(PackageSource {
        name: "docker".to_string(),
        version: version.to_string(),
        urls,
        sha256: HashMap::new(),
        archive_type,
    })
}

/// `true` when `bin` can be found on `PATH`.
#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
fn command_exists(bin: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|dir| {
            dir.join(bin).is_file() || (cfg!(windows) && dir.join(format!("{bin}.exe")).is_file())
        })
    })
}

/// Docker CLI directory of a finished Docker Desktop install.
#[cfg(windows)]
fn installed_bin_dir() -> PathBuf {
    std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"))
        .join("Docker")
        .join("Docker")
        .join("resources")
        .join("bin")
}

#[cfg(windows)]
fn install_platform(installer: &Path) -> Result<PathBuf> {
    use std::process::Command;

    print_info("Starting Docker Desktop installer (administrator prompt)...");
    let script = format!(
        "Start-Process -FilePath '{}' -ArgumentList 'install','--quiet','--accept-license' -Wait -Verb RunAs",
        installer.display().to_string().replace('\'', "''")
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status()
        .context("Failed to launch the Docker Desktop installer")?;
    if !status.success() {
        anyhow::bail!(
            "Docker Desktop installer failed ({}). Run it manually as administrator: {}",
            status,
            installer.display()
        );
    }

    let bin = installed_bin_dir();
    if !bin.join("docker.exe").exists() {
        anyhow::bail!(
            "Docker Desktop finished but {} has no docker.exe; open Docker Desktop once, then run `ntpkg install docker` again",
            bin.display()
        );
    }
    Ok(bin)
}

#[cfg(target_os = "macos")]
fn install_platform(installer: &Path) -> Result<PathBuf> {
    use std::process::Command;

    print_info("Mounting Docker.dmg...");
    let output = Command::new("hdiutil")
        .args(["attach", "-nobrowse", "-quiet"])
        .arg(installer)
        .output()
        .context("Failed to mount the Docker.dmg image")?;
    if !output.status.success() {
        anyhow::bail!("hdiutil could not mount {}", installer.display());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mount = stdout
        .lines()
        .last()
        .and_then(|line| line.trim().split('\t').last())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("Could not find the Docker.dmg mount point"))?;

    let app_src = mount.join("Docker.app");
    let app_dst = PathBuf::from("/Applications/Docker.app");
    if !app_src.exists() {
        let _ = Command::new("hdiutil")
            .args(["detach", "-quiet"])
            .arg(&mount)
            .status();
        anyhow::bail!("{} does not contain Docker.app", mount.display());
    }

    if app_dst.exists() {
        print_info("Replacing /Applications/Docker.app...");
        let _ = fs::remove_dir_all(&app_dst);
    }
    let copied = Command::new("cp")
        .arg("-R")
        .arg(&app_src)
        .arg("/Applications/")
        .status()
        .context("Failed to copy Docker.app to /Applications")?;
    let _ = Command::new("hdiutil")
        .args(["detach", "-quiet"])
        .arg(&mount)
        .status();
    if !copied.success() {
        anyhow::bail!("Could not copy Docker.app to /Applications (permission denied?)");
    }

    let bin = app_dst.join("Contents").join("Resources").join("bin");
    if !bin.join("docker").exists() {
        anyhow::bail!(
            "Docker.app installed but {} has no docker binary; launch Docker Desktop once and retry",
            bin.display()
        );
    }
    Ok(bin)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn install_platform(installer: &Path) -> Result<PathBuf> {
    use std::process::Command;

    print_info("Installing the Docker Desktop package (sudo)...");
    let status = if command_exists("apt-get") {
        Command::new("sudo")
            .args(["apt-get", "install", "-y"])
            .arg(installer)
            .status()
    } else if command_exists("dnf") {
        Command::new("sudo")
            .args(["dnf", "install", "-y"])
            .arg(installer)
            .status()
    } else if command_exists("dpkg") {
        Command::new("sudo")
            .args(["dpkg", "-i"])
            .arg(installer)
            .status()
    } else {
        anyhow::bail!(
            "No dpkg/apt/dnf found. Install the package manually: {}",
            installer.display()
        );
    }
    .context("Failed to run the Docker Desktop package installer")?;

    if !status.success() {
        anyhow::bail!(
            "Docker Desktop package install failed ({}). Install manually: {}",
            status,
            installer.display()
        );
    }

    let bin = PathBuf::from("/usr/bin");
    if !bin.join("docker").exists() {
        anyhow::bail!(
            "Docker Desktop installed but {} has no docker binary; start it with `systemctl --user start docker-desktop`",
            bin.display()
        );
    }
    print_info("Start the engine with: systemctl --user start docker-desktop");
    Ok(bin)
}

pub(crate) fn install_docker(
    name: &str,
    version: &str,
    source: &PackageSource,
    vdir: &Path,
) -> Result<()> {
    let platform_key = platform_key();
    let url = source.urls.get(&platform_key).ok_or_else(|| {
        anyhow::anyhow!("No Docker Desktop installer for platform '{platform_key}'")
    })?;

    let tmp_dir = std::env::temp_dir().join(format!("ntc-install-{name}-{version}"));
    if tmp_dir.exists() {
        let _ = fs::remove_dir_all(&tmp_dir);
    }
    fs::create_dir_all(&tmp_dir)?;

    let fname = url
        .rsplit('/')
        .next()
        .unwrap_or("docker-desktop-installer")
        .replace("%20", " ");
    let installer = tmp_dir.join(fname);

    print_info(&t!("ntpkg.downloading", format!("{name} {version}")));
    download_with_progress(url, &installer)?;

    let bin = install_platform(&installer)?;

    fs::create_dir_all(vdir)?;
    fs::write(vdir.join(".real_path"), bin.to_string_lossy().as_bytes())
        .context("Failed to write .real_path")?;

    let _ = fs::remove_dir_all(&tmp_dir);

    print_success(&format!(
        "{name} {version} installed (bin: {})",
        bin.display()
    ));
    print_info("Open Docker Desktop once to finish setup, then `docker run hello-world`.");

    let mut manifest = load_manifest()?;
    manifest.add_version(name, version);
    manifest.activate(name, version);
    save_manifest(&manifest)?;

    Ok(())
}

pub(crate) static PKG: Pkg = Pkg {
    name: "docker",
    kind: super::PackageKind::DevOps,
    termux: None,
    description_key: "ntpkg.src_docker",
    versions: fetch_docker_versions,
    source: docker_source,
    install: install_docker,
};
