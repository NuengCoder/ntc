//! On-disk plugin store.
//!
//! Layout (under the platform config directory):
//!
//! ```text
//! <config>/ntc/plugins/<id>/plugin.toml        manifest
//! <config>/ntc/plugins/<id>/plugin.state.toml  trust + enabled state
//! <config>/ntc/plugins/<id>/<entry>            plugin executable
//! ```
//!
//! Loading is explicit: a plugin runs only when its recorded manifest hash
//! matches the manifest on disk and it is enabled. Editing the manifest after
//! `plugin trust` marks the plugin `modified` until it is trusted again.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::manifest::PluginManifest;

/// Manifest file name inside a plugin directory.
pub(crate) const MANIFEST_FILE: &str = "plugin.toml";
/// Trust/enabled state file; written by the host, never by the plugin.
const STATE_FILE: &str = "plugin.state.toml";
/// Host-side trust records for project plugin directories.
const PROJECT_TRUST_FILE: &str = "project-trust.toml";
/// Directory (relative to a project root) holding that project's plugins.
pub(crate) const PROJECT_PLUGIN_DIR: &str = ".ntc/plugins";

/// Persisted host-side state for one installed plugin.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub(crate) struct PluginState {
    /// Whether a trusted plugin is allowed to load.
    #[serde(default)]
    pub enabled: bool,
    /// SHA-256 of the trusted manifest text (CRLF normalized), lowercase hex.
    #[serde(default)]
    pub trusted_hash: String,
}

/// What the host will do with this plugin right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    /// Trusted, hash matches, enabled: commands can run.
    Enabled,
    /// Trusted and unchanged, but disabled.
    Disabled,
    /// No trust record, or trust was cleared.
    Untrusted,
    /// Trusted, but the manifest changed since then.
    Modified,
}

impl Status {
    /// Translation key used when printing the status.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Enabled => "plugin.status.enabled",
            Self::Disabled => "plugin.status.disabled",
            Self::Untrusted => "plugin.status.untrusted",
            Self::Modified => "plugin.status.modified",
        }
    }
}

/// A plugin found on disk with its parsed manifest and state.
#[derive(Debug, Clone)]
pub(crate) struct InstalledPlugin {
    pub dir: PathBuf,
    pub manifest: PluginManifest,
    pub state: PluginState,
    pub manifest_hash: String,
}

impl InstalledPlugin {
    pub(crate) fn status(&self) -> Status {
        if self.state.trusted_hash.is_empty() {
            Status::Untrusted
        } else if self.state.trusted_hash != self.manifest_hash {
            Status::Modified
        } else if self.state.enabled {
            Status::Enabled
        } else {
            Status::Disabled
        }
    }

    /// Absolute path to the entry executable, validated to stay inside the
    /// plugin directory.
    pub(crate) fn entry_path(&self) -> Result<PathBuf> {
        entry_path(&self.dir, &self.manifest)
    }
}

/// Result of scanning the plugin directory.
pub(crate) struct Scan {
    pub plugins: Vec<InstalledPlugin>,
    pub errors: Vec<(PathBuf, String)>,
}

/// The user-level plugin store. Tests construct one at a tempdir.
pub(crate) struct PluginStore {
    root: PathBuf,
}

impl PluginStore {
    /// Store under `<config>/ntc/plugins`.
    pub(crate) fn user() -> Self {
        Self {
            root: crate::utils::paths::config_home()
                .join("ntc")
                .join("plugins"),
        }
    }

    #[cfg(test)]
    pub(crate) fn at(root: PathBuf) -> Self {
        Self { root }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn plugin_dir(&self, id: &str) -> PathBuf {
        self.root.join(id)
    }

    /// Every plugin directory, sorted by id. Directories whose manifest does
    /// not parse are reported in `errors` instead of being silently skipped.
    pub(crate) fn scan(&self) -> Scan {
        scan_dir(&self.root, read_plugin)
    }

    /// Plugins under `<project>/.ntc/plugins`, with trust state taken from the
    /// host's project-trust file (never from the project directory itself).
    pub(crate) fn scan_project(&self, project_root: &Path) -> Scan {
        let trusted = self
            .load_project_trust()
            .projects
            .get(&project_key(project_root))
            .cloned()
            .unwrap_or_default();
        let mut scan = scan_dir(&project_plugins_dir(project_root), read_project_plugin);
        for plugin in &mut scan.plugins {
            plugin.state = PluginState {
                enabled: true,
                trusted_hash: trusted
                    .get(&plugin.manifest.id)
                    .cloned()
                    .unwrap_or_default(),
            };
        }
        scan
    }

    /// Load one project plugin by id from `<project>/.ntc/plugins`.
    pub(crate) fn load_project(&self, project_root: &Path, id: &str) -> Result<InstalledPlugin> {
        if !is_plain_id(id) {
            bail!("'{id}' is not a valid plugin id");
        }
        let dir = project_plugins_dir(project_root).join(id);
        if !dir.is_dir() {
            bail!("plugin '{id}' is not installed in this project");
        }
        let mut plugin = read_project_plugin(&dir)?;
        if plugin.manifest.id != id {
            bail!(
                "manifest id '{}' does not match the directory name",
                plugin.manifest.id
            );
        }
        let trusted = self
            .load_project_trust()
            .projects
            .get(&project_key(project_root))
            .cloned()
            .unwrap_or_default();
        plugin.state = PluginState {
            enabled: true,
            trusted_hash: trusted.get(id).cloned().unwrap_or_default(),
        };
        Ok(plugin)
    }

    /// Resolve an id from the user store first, then the current project.
    pub(crate) fn locate(&self, id: &str) -> Option<(InstalledPlugin, Option<PathBuf>)> {
        if let Ok(plugin) = self.load(id) {
            return Some((plugin, None));
        }
        let root = current_project_root()?;
        self.load_project(&root, id).ok().map(|p| (p, Some(root)))
    }

    /// Record trust for a project plugin. Returns the recorded hash.
    pub(crate) fn trust_project(&self, project_root: &Path, id: &str) -> Result<String> {
        let plugin = self.load_project(project_root, id)?;
        plugin.entry_path()?;
        let mut trust = self.load_project_trust();
        trust
            .projects
            .entry(project_key(project_root))
            .or_default()
            .insert(id.to_string(), plugin.manifest_hash.clone());
        self.save_project_trust(&trust)?;
        Ok(plugin.manifest_hash)
    }

    /// Forget trust for a project plugin (the project files are untouched).
    pub(crate) fn untrust_project(&self, project_root: &Path, id: &str) -> Result<()> {
        self.load_project(project_root, id)?;
        let mut trust = self.load_project_trust();
        let key = project_key(project_root);
        if let Some(plugins) = trust.projects.get_mut(&key) {
            plugins.remove(id);
            if plugins.is_empty() {
                trust.projects.remove(&key);
            }
        }
        self.save_project_trust(&trust)
    }

    fn load_project_trust(&self) -> ProjectTrustFile {
        let path = self.root.join(PROJECT_TRUST_FILE);
        match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).unwrap_or_default(),
            Err(_) => ProjectTrustFile::default(),
        }
    }

    fn save_project_trust(&self, trust: &ProjectTrustFile) -> Result<()> {
        fs::create_dir_all(&self.root)
            .with_context(|| format!("cannot create '{}'", self.root.display()))?;
        let text = toml::to_string(trust).context("cannot encode project trust")?;
        let path = self.root.join(PROJECT_TRUST_FILE);
        fs::write(&path, text).with_context(|| format!("cannot write '{}'", path.display()))
    }

    /// Load one plugin by id, verifying that the directory and manifest agree.
    pub(crate) fn load(&self, id: &str) -> Result<InstalledPlugin> {
        if !is_plain_id(id) {
            bail!("'{id}' is not a valid plugin id");
        }
        let dir = self.plugin_dir(id);
        if !dir.is_dir() {
            bail!("plugin '{id}' is not installed");
        }
        let plugin = read_plugin(&dir)?;
        if plugin.manifest.id != id {
            bail!(
                "manifest id '{}' does not match the directory name",
                plugin.manifest.id
            );
        }
        Ok(plugin)
    }

    /// Copy a plugin directory into the store. The copy starts untrusted; the
    /// caller prints a hint pointing at `plugin trust`. When `expected_hash`
    /// is given, the manifest bytes must match it before anything is copied.
    pub(crate) fn install(
        &self,
        source: &Path,
        expected_hash: Option<&str>,
    ) -> Result<InstalledPlugin> {
        if !source.is_dir() {
            bail!("'{}' is not a directory", source.display());
        }
        let manifest_path = source.join(MANIFEST_FILE);
        let text = fs::read_to_string(&manifest_path)
            .with_context(|| format!("cannot read '{}'", manifest_path.display()))?;
        if let Some(expected) = expected_hash {
            let actual = manifest_hash(&text);
            if !expected.eq_ignore_ascii_case(&actual) {
                bail!("manifest hash mismatch: expected {expected}, got {actual}");
            }
        }
        let manifest = PluginManifest::parse(&text)
            .map_err(|err| anyhow::anyhow!("{}: {err}", manifest_path.display()))?;
        if !is_plain_id(&manifest.id) {
            bail!("'{}' is not a usable plugin id", manifest.id);
        }
        let dest = self.plugin_dir(&manifest.id);
        if dest.exists() {
            bail!("plugin '{}' is already installed", manifest.id);
        }
        fs::create_dir_all(&self.root)
            .with_context(|| format!("cannot create '{}'", self.root.display()))?;
        copy_dir(source, &dest)?;
        // A plugin directory copied from elsewhere may carry its old state;
        // an installed copy must be trusted again in this store.
        let _ = fs::remove_file(dest.join(STATE_FILE));
        if let Err(err) = entry_path(&dest, &manifest) {
            let _ = fs::remove_dir_all(&dest);
            return Err(err);
        }
        read_plugin(&dest)
    }

    /// Delete a plugin directory and its trust record.
    pub(crate) fn remove(&self, id: &str) -> Result<()> {
        let plugin = self.load(id)?;
        fs::remove_dir_all(&plugin.dir)
            .with_context(|| format!("cannot remove '{}'", plugin.dir.display()))?;
        Ok(())
    }

    /// Record the current manifest hash and enable the plugin. Returns the
    /// recorded hash.
    pub(crate) fn trust(&self, id: &str) -> Result<String> {
        let plugin = self.load(id)?;
        plugin.entry_path()?;
        let state = PluginState {
            enabled: true,
            trusted_hash: plugin.manifest_hash.clone(),
        };
        write_state(&plugin.dir, &state)?;
        Ok(plugin.manifest_hash)
    }

    /// Forget the trust record and disable the plugin.
    pub(crate) fn untrust(&self, id: &str) -> Result<()> {
        let plugin = self.load(id)?;
        write_state(&plugin.dir, &PluginState::default())
    }

    /// Enable or disable a trusted, unchanged plugin.
    pub(crate) fn set_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        let plugin = self.load(id)?;
        match plugin.status() {
            Status::Enabled | Status::Disabled => {}
            Status::Untrusted => bail!("plugin '{id}' is not trusted"),
            Status::Modified => bail!("plugin '{id}' changed since it was trusted"),
        }
        let mut state = plugin.state;
        state.enabled = enabled;
        write_state(&plugin.dir, &state)
    }
}

/// `<project>/.ntc/plugins`: the per-project plugin directory.
pub(crate) fn project_plugins_dir(project_root: &Path) -> PathBuf {
    project_root.join(PROJECT_PLUGIN_DIR)
}

/// Nearest ancestor of `start` that has a `.ntc/plugins` directory.
pub(crate) fn find_project_root(start: &Path) -> Option<PathBuf> {
    let start = start.canonicalize().unwrap_or_else(|_| start.to_path_buf());
    start
        .ancestors()
        .find(|dir| project_plugins_dir(dir).is_dir())
        .map(Path::to_path_buf)
}

/// Project root for the shell's current directory, if any.
pub(crate) fn current_project_root() -> Option<PathBuf> {
    find_project_root(&std::env::current_dir().ok()?)
}

/// Stable key for the trust file; canonical paths keep `..` and drive-case
/// differences from splitting one project into two records.
fn project_key(root: &Path) -> String {
    display_path(&root.canonicalize().unwrap_or_else(|_| root.to_path_buf()))
}

fn scan_dir(dir: &Path, reader: fn(&Path) -> Result<InstalledPlugin>) -> Scan {
    let mut scan = Scan {
        plugins: Vec::new(),
        errors: Vec::new(),
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return scan;
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let Some(name) = dir.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        match reader(&dir) {
            Ok(plugin) if plugin.manifest.id == name => scan.plugins.push(plugin),
            Ok(plugin) => scan.errors.push((
                dir,
                format!(
                    "manifest id '{}' does not match the directory name",
                    plugin.manifest.id
                ),
            )),
            Err(err) => scan.errors.push((dir, err.to_string())),
        }
    }
    scan
}

/// Plugin ids are used as directory names, so reject anything that could
/// escape the store. Reverse-DNS ids from a valid manifest already pass.
fn is_plain_id(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && !id.contains(['/', '\\'])
        && !id.contains(std::path::MAIN_SEPARATOR)
}

/// Resolve and validate the entry point inside `dir`.
pub(crate) fn entry_path(dir: &Path, manifest: &PluginManifest) -> Result<PathBuf> {
    let entry = Path::new(&manifest.entry);
    if entry.is_absolute()
        || entry.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        bail!(
            "entry '{}' must be a relative path inside the plugin",
            manifest.entry
        );
    }
    let path = dir.join(entry);
    if !path.is_file() {
        bail!("entry '{}' was not found", path.display());
    }
    Ok(path)
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct ProjectTrustFile {
    #[serde(default)]
    projects: BTreeMap<String, BTreeMap<String, String>>,
}

fn read_plugin(dir: &Path) -> Result<InstalledPlugin> {
    read_manifest(dir, true)
}

/// Project plugins have no state file of their own; trust lives in the host's
/// project-trust record so a repository cannot ship its own approval.
fn read_project_plugin(dir: &Path) -> Result<InstalledPlugin> {
    read_manifest(dir, false)
}

fn read_manifest(dir: &Path, with_state: bool) -> Result<InstalledPlugin> {
    let manifest_path = dir.join(MANIFEST_FILE);
    let text = fs::read_to_string(&manifest_path)
        .with_context(|| format!("cannot read '{}'", manifest_path.display()))?;
    let manifest = PluginManifest::parse(&text)
        .map_err(|err| anyhow::anyhow!("{}: {err}", manifest_path.display()))?;
    let manifest_hash = manifest_hash(&text);
    let state = if with_state {
        read_state(dir)?
    } else {
        PluginState::default()
    };
    Ok(InstalledPlugin {
        dir: dir.to_path_buf(),
        manifest,
        state,
        manifest_hash,
    })
}

fn read_state(dir: &Path) -> Result<PluginState> {
    let path = dir.join(STATE_FILE);
    if !path.exists() {
        return Ok(PluginState::default());
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("cannot read '{}'", path.display()))?;
    toml::from_str(&text).with_context(|| format!("cannot parse '{}'", path.display()))
}

fn write_state(dir: &Path, state: &PluginState) -> Result<()> {
    let text = toml::to_string(state).context("cannot encode plugin state")?;
    let path = dir.join(STATE_FILE);
    fs::write(&path, text).with_context(|| format!("cannot write '{}'", path.display()))
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Hash the manifest text with line endings normalized, so a git checkout
/// with `core.autocrlf` hashes the same as the committed blob.
fn manifest_hash(text: &str) -> String {
    sha256_hex(text.replace("\r\n", "\n").as_bytes())
}

/// Display path without the Windows extended-length prefix.
pub(crate) fn display_path(path: &Path) -> String {
    crate::filetype::strip_unc_prefix(path)
}

/// Recursive copy, excluding the host state file. Symlinks are refused so a
/// plugin directory cannot pull files from outside itself.
fn copy_dir(source: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest).with_context(|| format!("cannot create '{}'", dest.display()))?;
    for entry in
        fs::read_dir(source).with_context(|| format!("cannot read '{}'", source.display()))?
    {
        let entry = entry?;
        if entry.file_name() == STATE_FILE {
            continue;
        }
        let file_type = entry.file_type()?;
        let target = dest.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if file_type.is_file() {
            fs::copy(entry.path(), &target).with_context(|| {
                format!(
                    "cannot copy '{}' to '{}'",
                    entry.path().display(),
                    target.display()
                )
            })?;
        } else {
            bail!("'{}' is a symlink or special file", entry.path().display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
id = "com.example.hello"
name = "Hello"
version = "0.1.0"
abi = 1
entry = "hello.exe"

[commands.greet]
summary = { en = "Greet someone" }
usage = "plugin com.example.hello greet <name>"
"#;

    fn source_plugin(root: &Path) -> PathBuf {
        let dir = root.join("src-plugin");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(MANIFEST_FILE), MANIFEST).unwrap();
        fs::write(dir.join("hello.exe"), "fake").unwrap();
        dir
    }

    #[test]
    fn install_trust_and_enable_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let source = source_plugin(tmp.path());
        let store = PluginStore::at(tmp.path().join("plugins"));

        let installed = store.install(&source, None).unwrap();
        assert_eq!(installed.manifest.id, "com.example.hello");
        assert_eq!(installed.status(), Status::Untrusted);

        let hash = store.trust("com.example.hello").unwrap();
        assert_eq!(hash.len(), 64);
        let plugin = store.load("com.example.hello").unwrap();
        assert_eq!(plugin.status(), Status::Enabled);
        assert_eq!(plugin.entry_path().unwrap(), plugin.dir.join("hello.exe"));

        store.set_enabled("com.example.hello", false).unwrap();
        assert_eq!(
            store.load("com.example.hello").unwrap().status(),
            Status::Disabled
        );
        store.set_enabled("com.example.hello", true).unwrap();
        assert_eq!(
            store.load("com.example.hello").unwrap().status(),
            Status::Enabled
        );

        store.remove("com.example.hello").unwrap();
        assert!(!store.plugin_dir("com.example.hello").exists());
    }

    #[test]
    fn editing_a_trusted_manifest_marks_it_modified() {
        let tmp = tempfile::tempdir().unwrap();
        let source = source_plugin(tmp.path());
        let store = PluginStore::at(tmp.path().join("plugins"));
        store.install(&source, None).unwrap();
        store.trust("com.example.hello").unwrap();

        let manifest = store.plugin_dir("com.example.hello").join(MANIFEST_FILE);
        let text = fs::read_to_string(&manifest).unwrap();
        let edited = text.replace("version = \"0.1.0\"", "version = \"0.1.1\"");
        assert_ne!(edited, text);
        fs::write(&manifest, edited).unwrap();

        assert_eq!(
            store.load("com.example.hello").unwrap().status(),
            Status::Modified
        );
        assert!(store.set_enabled("com.example.hello", false).is_err());
    }

    #[test]
    fn install_refuses_duplicates_and_missing_entries() {
        let tmp = tempfile::tempdir().unwrap();
        let source = source_plugin(tmp.path());
        let store = PluginStore::at(tmp.path().join("plugins"));
        store.install(&source, None).unwrap();
        assert!(store.install(&source, None).is_err());

        let broken = tmp.path().join("broken");
        fs::create_dir_all(&broken).unwrap();
        fs::write(broken.join(MANIFEST_FILE), MANIFEST).unwrap();
        let broken_store = PluginStore::at(tmp.path().join("plugins2"));
        let err = broken_store.install(&broken, None).unwrap_err().to_string();
        assert!(err.contains("was not found"), "{err}");
        // A failed install must not leave a half-copied plugin behind.
        assert!(!broken_store.plugin_dir("com.example.hello").exists());
    }

    #[test]
    fn entry_must_stay_inside_the_plugin() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let mut manifest = PluginManifest::parse(MANIFEST).unwrap();
        for entry in ["../outside.exe", "C:/Windows/system32/cmd.exe", "/bin/sh"] {
            manifest.entry = entry.into();
            assert!(entry_path(dir, &manifest).is_err(), "{entry} accepted");
        }
        manifest.entry = "hello.exe".into();
        fs::write(dir.join("hello.exe"), "fake").unwrap();
        assert!(entry_path(dir, &manifest).is_ok());
    }

    #[test]
    fn scan_reports_broken_directories() {
        let tmp = tempfile::tempdir().unwrap();
        let store = PluginStore::at(tmp.path().join("plugins"));
        fs::create_dir_all(store.plugin_dir("broken")).unwrap();
        let scan = store.scan();
        assert!(scan.plugins.is_empty());
        assert_eq!(scan.errors.len(), 1);
    }

    #[test]
    fn load_rejects_traversal_ids() {
        let tmp = tempfile::tempdir().unwrap();
        let store = PluginStore::at(tmp.path().join("plugins"));
        assert!(store.load("../escape").is_err());
        assert!(store.load("com/example").is_err());
    }

    #[test]
    fn install_verifies_a_manifest_hash_before_copying() {
        let tmp = tempfile::tempdir().unwrap();
        let source = source_plugin(tmp.path());
        let store = PluginStore::at(tmp.path().join("plugins"));
        let expected = manifest_hash(MANIFEST);

        let wrong = "0".repeat(64);
        let err = store
            .install(&source, Some(&wrong))
            .unwrap_err()
            .to_string();
        assert!(err.contains("hash mismatch"), "{err}");
        assert!(!store.plugin_dir("com.example.hello").exists());

        let installed = store.install(&source, Some(&expected)).unwrap();
        assert_eq!(installed.manifest_hash, expected);
    }

    #[test]
    fn project_plugins_need_explicit_trust() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        let dir = project.join(".ntc/plugins/com.example.hello");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(MANIFEST_FILE), MANIFEST).unwrap();
        fs::write(dir.join("hello.exe"), "fake").unwrap();
        let store = PluginStore::at(tmp.path().join("plugins"));

        let scan = store.scan_project(&project);
        assert_eq!(scan.plugins.len(), 1);
        assert_eq!(scan.plugins[0].status(), Status::Untrusted);

        store.trust_project(&project, "com.example.hello").unwrap();
        assert_eq!(
            store
                .load_project(&project, "com.example.hello")
                .unwrap()
                .status(),
            Status::Enabled
        );
        // Trust is host-side: the project directory stays clean.
        assert!(!dir.join(STATE_FILE).exists());

        let edited = MANIFEST.replace("version = \"0.1.0\"", "version = \"0.1.1\"");
        fs::write(dir.join(MANIFEST_FILE), edited).unwrap();
        assert_eq!(
            store
                .load_project(&project, "com.example.hello")
                .unwrap()
                .status(),
            Status::Modified
        );

        store
            .untrust_project(&project, "com.example.hello")
            .unwrap();
        assert_eq!(
            store
                .load_project(&project, "com.example.hello")
                .unwrap()
                .status(),
            Status::Untrusted
        );
    }

    #[test]
    fn manifest_hash_ignores_crlf() {
        assert_eq!(manifest_hash("a\r\nb\r\n"), manifest_hash("a\nb\n"));
    }

    #[test]
    fn project_root_is_found_from_a_nested_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        let nested = project.join("src").join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir_all(project.join(".ntc/plugins")).unwrap();
        assert_eq!(
            find_project_root(&nested).unwrap(),
            project.canonicalize().unwrap()
        );
    }
}
