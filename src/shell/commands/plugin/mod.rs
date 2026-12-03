//! Plugin host.
//!
//! Plugins are out-of-process executables speaking JSON-RPC 2.0 over stdio.
//! Every command is available as `plugin <id> <command> [args...]`, and a
//! trusted plugin with `export = true` also exposes a top-level name. This
//! module owns the manifest types, the on-disk store, the runtime, the
//! process-wide registry that `reload()` fills from trusted, enabled manifests,
//! and the background cache for dynamic completion.
//!
//! A plugin can never shadow a built-in or alias. Editing an installed plugin's
//! manifest after trusting it marks it `modified` and keeps it out of the
//! registry until `plugin trust` records the new hash.

// Registry inspection helpers (`len`, `ids`, ...) and the manifest fields are
// part of the documented contract and are exercised by unit tests; keep them
// available for the help/completion tier without adding lints.
#![allow(dead_code)]

pub(crate) mod complete;
pub(crate) mod execute;
pub(crate) mod manifest;
pub(crate) mod registry;

use crate::t;
pub(crate) mod runtime;
pub(crate) mod store;

use std::sync::{LazyLock, RwLock};

static PLUGIN_REGISTRY: LazyLock<RwLock<registry::PluginRegistry>> =
    LazyLock::new(|| RwLock::new(registry::PluginRegistry::new()));

/// The process-wide plugin registry. Populated by [`reload`].
pub(crate) fn registry() -> &'static RwLock<registry::PluginRegistry> {
    &PLUGIN_REGISTRY
}

/// Rebuild the registry from the user store plus the current project's
/// `.ntc/plugins`, keeping only plugins that are trusted, unchanged and
/// enabled. Returns how many were loaded.
pub(crate) fn reload() -> usize {
    let store = store::PluginStore::user();
    let mut next = registry::PluginRegistry::new();
    let mut loaded = 0;
    for plugin in store.scan().plugins {
        if plugin.status() != store::Status::Enabled {
            continue;
        }
        if next
            .register_with_hash(plugin.manifest, &plugin.manifest_hash)
            .is_ok()
        {
            loaded += 1;
        }
    }
    if let Some(root) = store::current_project_root() {
        for plugin in store.scan_project(&root).plugins {
            if plugin.status() != store::Status::Enabled {
                continue;
            }
            // A user-level plugin with the same id wins; duplicates are
            // rejected by the registry rather than silently shadowing.
            if next
                .register_with_hash(plugin.manifest, &plugin.manifest_hash)
                .is_ok()
            {
                loaded += 1;
            }
        }
    }
    *PLUGIN_REGISTRY
        .write()
        .unwrap_or_else(|err| err.into_inner()) = next;
    // The hinter caches the root command set. Trust/enable changes must be
    // visible without restarting the shell.
    crate::shell::hinter::bump_generation();
    loaded
}

/// A loaded plugin manifest by id (registered = enabled + trusted).
pub(crate) fn manifest(id: &str) -> Option<manifest::PluginManifest> {
    PLUGIN_REGISTRY
        .read()
        .unwrap_or_else(|err| err.into_inner())
        .get(id)
        .cloned()
}

/// One command of a loaded plugin, cloned for the caller.
pub(crate) fn command(id: &str, command: &str) -> Option<manifest::PluginCommand> {
    manifest(id).and_then(|plugin| plugin.commands.get(command).cloned())
}

/// Resolve an exported top-level command name to its owning plugin.
pub(crate) fn direct(name: &str) -> Option<registry::DirectCommand> {
    PLUGIN_REGISTRY
        .read()
        .unwrap_or_else(|err| err.into_inner())
        .direct(name)
        .cloned()
}

/// Every exported top-level command name currently available.
pub(crate) fn direct_names() -> Vec<String> {
    PLUGIN_REGISTRY
        .read()
        .unwrap_or_else(|err| err.into_inner())
        .direct_names()
        .map(str::to_string)
        .collect()
}

/// Print help for an enabled direct plugin command. Returns false when the
/// name is not a loaded plugin command, so `help <topic>` can fall through.
pub(crate) fn print_command_help(name: &str) -> bool {
    let Some(direct) = direct(name) else {
        return false;
    };
    let Some(plugin) = manifest(&direct.plugin_id) else {
        return false;
    };
    let Some(command) = plugin.commands.get(&direct.command) else {
        return false;
    };
    println!();
    println!("  {}", t!("plugin.command_help_header", direct.command));
    println!(
        "  {:<12} {}",
        t!("plugin.command_help_usage"),
        command.usage
    );
    let summary = command.summary.get(execute::locale_code()).unwrap_or("");
    println!("  {:<12} {}", t!("plugin.command_help_about"), summary);
    if !command.subcommands.is_empty() {
        println!(
            "  {:<12} {}",
            t!("plugin.command_help_subcommands"),
            command.subcommands.join(", ")
        );
    }
    if !command.flags.is_empty() {
        println!(
            "  {:<12} {}",
            t!("plugin.command_help_flags"),
            command.flags.join(", ")
        );
    }
    println!(
        "  {:<12} plugin {} {} ...",
        t!("plugin.command_help_long"),
        direct.plugin_id,
        direct.command
    );
    println!();
    true
}

/// Check a manifest against the currently loaded plugins without mutating
/// trust or registry state. `plugin trust` uses this before writing state.
pub(crate) fn check_candidate(
    manifest: &manifest::PluginManifest,
) -> Result<(), registry::RegisterError> {
    PLUGIN_REGISTRY
        .read()
        .unwrap_or_else(|err| err.into_inner())
        .check_candidate(manifest)
}

#[cfg(test)]
mod tests {
    use crate::utils::test_support::IsolatedConfigHome;

    #[test]
    fn registry_starts_empty_without_installed_plugins() {
        let _home = IsolatedConfigHome::new();
        assert_eq!(super::reload(), 0);
        assert!(super::registry().read().unwrap().is_empty());
        assert!(super::manifest("com.example.hello").is_none());
        assert!(super::command("com.example.hello", "greet").is_none());
    }

    #[test]
    fn command_lookup_does_not_leak_between_ids() {
        assert!(super::command("com.example.other", "greet").is_none());
    }
}
