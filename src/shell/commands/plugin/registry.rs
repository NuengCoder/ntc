//! The plugin registry. Trusted, enabled plugins contribute both their
//! namespaced commands (`plugin <id> <command>`) and, for commands with
//! `export = true`, direct top-level names. See `docs/architecture/plugins.md`.

use std::collections::BTreeMap;

use super::manifest::{CompletionPolicy, PluginManifest};

/// Why a plugin registration was rejected.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RegisterError {
    /// The manifest failed structural validation.
    Invalid(String),
    /// A plugin with this id is already registered.
    DuplicateId(String),
    /// The id or an exported command name collides with a built-in name or
    /// alias.
    ReservedName(String),
    /// A direct command name is already provided by another plugin.
    DuplicateCommand { name: String, owner: String },
}

impl std::fmt::Display for RegisterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(msg) => write!(f, "invalid manifest: {msg}"),
            Self::DuplicateId(id) => write!(f, "plugin '{id}' is already registered"),
            Self::ReservedName(name) => {
                write!(f, "'{name}' collides with a built-in command or alias")
            }
            Self::DuplicateCommand { name, owner } => {
                write!(
                    f,
                    "command '{name}' is already provided by plugin '{owner}'"
                )
            }
        }
    }
}

/// One exported command, resolved from the direct-name index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DirectCommand {
    pub plugin_id: String,
    pub command: String,
    pub completion: CompletionPolicy,
    /// Hash of the trusted manifest this entry came from. Dynamic completion
    /// cache entries are keyed by it, so editing a plugin can never reuse old
    /// candidates.
    pub manifest_hash: String,
}

/// An in-memory collection of plugin manifests keyed by id, plus the direct
/// command names they export.
#[derive(Default)]
pub(crate) struct PluginRegistry {
    plugins: BTreeMap<String, PluginManifest>,
    direct: BTreeMap<String, DirectCommand>,
}

impl PluginRegistry {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.plugins.is_empty() && self.direct.is_empty()
    }

    pub(crate) fn len(&self) -> usize {
        self.plugins.len()
    }

    pub(crate) fn get(&self, id: &str) -> Option<&PluginManifest> {
        self.plugins.get(id)
    }

    pub(crate) fn ids(&self) -> impl Iterator<Item = &str> {
        self.plugins.keys().map(String::as_str)
    }

    /// Resolve an exported top-level command name.
    pub(crate) fn direct(&self, name: &str) -> Option<&DirectCommand> {
        self.direct.get(&name.to_ascii_lowercase())
    }

    /// Every exported top-level command name.
    pub(crate) fn direct_names(&self) -> impl Iterator<Item = &str> {
        self.direct.keys().map(String::as_str)
    }

    /// Validate a candidate without mutating the registry. Used by
    /// `plugin trust` so a collision is reported before the trust state is
    /// written.
    pub(crate) fn check_candidate(&self, manifest: &PluginManifest) -> Result<(), RegisterError> {
        manifest.validate().map_err(RegisterError::Invalid)?;
        let builtins = crate::shell::commands::registry_data::registry();
        if builtins.is_reserved(&manifest.id) {
            return Err(RegisterError::ReservedName(manifest.id.clone()));
        }
        for (name, command) in &manifest.commands {
            if !command.export {
                continue;
            }
            if builtins.is_reserved(name) {
                return Err(RegisterError::ReservedName(name.clone()));
            }
            if let Some(existing) = self.direct.get(name) {
                if existing.plugin_id != manifest.id {
                    return Err(RegisterError::DuplicateCommand {
                        name: name.clone(),
                        owner: existing.plugin_id.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Register a manifest without a hash. Production uses
    /// [`Self::register_with_hash`]; this keeps registry unit tests focused on
    /// names and collisions.
    #[allow(dead_code)]
    pub(crate) fn register(&mut self, manifest: PluginManifest) -> Result<(), RegisterError> {
        self.register_with_hash(manifest, "")
    }

    /// Register a manifest, rejecting anything that could shadow a built-in or
    /// another plugin's top-level command.
    pub(crate) fn register_with_hash(
        &mut self,
        manifest: PluginManifest,
        manifest_hash: &str,
    ) -> Result<(), RegisterError> {
        if self.plugins.contains_key(&manifest.id) {
            return Err(RegisterError::DuplicateId(manifest.id));
        }
        self.check_candidate(&manifest)?;

        // All checks passed: mutate both indexes as one registration.
        let exported: Vec<(String, CompletionPolicy)> = manifest
            .commands
            .iter()
            .filter(|(_, command)| command.export)
            .map(|(name, command)| (name.clone(), command.completion))
            .collect();
        for (name, completion) in exported {
            self.direct.insert(
                name.clone(),
                DirectCommand {
                    plugin_id: manifest.id.clone(),
                    command: name,
                    completion,
                    manifest_hash: manifest_hash.to_string(),
                },
            );
        }
        self.plugins.insert(manifest.id.clone(), manifest);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(id: &str, command: &str) -> PluginManifest {
        manifest_with_export(id, command, true)
    }

    fn manifest_with_export(id: &str, command: &str, export: bool) -> PluginManifest {
        let text = format!(
            r#"
id = "{id}"
name = "Test"
version = "0.1.0"
abi = 1
entry = "test.exe"

[commands."{command}"]
summary = {{ en = "A command" }}
usage = "plugin {id} {command}"
export = {export}
"#
        );
        PluginManifest::parse(&text).unwrap()
    }

    #[test]
    fn new_registry_is_empty() {
        let r = PluginRegistry::new();
        assert!(r.is_empty());
        assert_eq!(r.len(), 0);
        assert!(r.get("com.example.x").is_none());
        assert_eq!(r.ids().count(), 0);
        assert_eq!(r.direct_names().count(), 0);
    }

    #[test]
    fn registers_and_looks_up_a_plugin() {
        let mut r = PluginRegistry::new();
        r.register(manifest("com.example.hello", "greet")).unwrap();
        assert_eq!(r.len(), 1);
        assert!(r.get("com.example.hello").is_some());
        assert_eq!(r.ids().collect::<Vec<_>>(), vec!["com.example.hello"]);
        assert_eq!(r.direct_names().collect::<Vec<_>>(), vec!["greet"]);
        let direct = r.direct("greet").unwrap();
        assert_eq!(direct.plugin_id, "com.example.hello");
        assert_eq!(direct.command, "greet");
        assert!(direct.manifest_hash.is_empty());
    }

    #[test]
    fn rejects_duplicate_id() {
        let mut r = PluginRegistry::new();
        r.register(manifest("com.example.hello", "greet")).unwrap();
        let err = r
            .register(manifest("com.example.hello", "other"))
            .unwrap_err();
        assert_eq!(err, RegisterError::DuplicateId("com.example.hello".into()));
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn cannot_shadow_a_builtin_name_or_alias() {
        let builtins = crate::shell::commands::registry_data::registry();
        let mut r = PluginRegistry::new();
        // A command named like a built-in (canonical or alias) is rejected
        // when it is exported.
        for name in ["view", "cfg", "god", "r", "move"] {
            assert!(builtins.is_reserved(name), "{name} should be a builtin");
            let err = r.register(manifest("com.example.x", name)).unwrap_err();
            assert_eq!(err, RegisterError::ReservedName(name.into()));
        }
        assert!(r.is_empty());
    }

    #[test]
    fn unexported_commands_may_use_builtin_names() {
        let mut r = PluginRegistry::new();
        r.register(manifest_with_export("com.example.x", "view", false))
            .unwrap();
        assert!(r.get("com.example.x").is_some());
        assert!(r.direct("view").is_none());
    }

    #[test]
    fn rejects_two_plugins_exporting_the_same_name() {
        let mut r = PluginRegistry::new();
        r.register(manifest("com.example.a", "fetch")).unwrap();
        let err = r.register(manifest("com.example.b", "fetch")).unwrap_err();
        assert_eq!(
            err,
            RegisterError::DuplicateCommand {
                name: "fetch".into(),
                owner: "com.example.a".into()
            }
        );
        // The second registration is atomic: nothing from it is indexed.
        assert!(r.get("com.example.b").is_none());
        assert_eq!(r.direct("fetch").unwrap().plugin_id, "com.example.a");
    }

    #[test]
    fn candidate_check_reports_owner_without_mutating() {
        let mut r = PluginRegistry::new();
        r.register(manifest("com.example.a", "fetch")).unwrap();
        let candidate = manifest("com.example.b", "fetch");
        let err = r.check_candidate(&candidate).unwrap_err();
        assert_eq!(
            err,
            RegisterError::DuplicateCommand {
                name: "fetch".into(),
                owner: "com.example.a".into()
            }
        );
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn direct_lookup_is_case_insensitive() {
        let mut r = PluginRegistry::new();
        r.register(manifest("com.example.hello", "fetch")).unwrap();
        assert!(r.direct("FETCH").is_some());
    }

    #[test]
    fn rejects_invalid_manifest() {
        let mut r = PluginRegistry::new();
        let mut m = manifest("com.example.x", "greet");
        m.abi = 99;
        assert!(matches!(r.register(m), Err(RegisterError::Invalid(_))));
        assert!(r.is_empty());
    }
}
