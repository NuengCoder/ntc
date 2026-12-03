use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "plugin.usage".into(),
        "Usage: plugin <list|info|install|remove|trust|untrust|enable|disable|run> ...".into(),
    );

    m.insert("plugin.status.enabled".into(), "enabled".into());
    m.insert("plugin.status.disabled".into(), "disabled".into());
    m.insert("plugin.status.untrusted".into(), "untrusted".into());
    m.insert("plugin.status.modified".into(), "modified".into());

    m.insert("plugin.list_empty".into(), "No plugins installed.".into());
    m.insert("plugin.list_hint".into(), "Plugin directory: {}".into());
    m.insert("plugin.list_header".into(), "Plugins ({}):".into());
    m.insert(
        "plugin.project_header".into(),
        "Project plugins ({}):".into(),
    );
    m.insert(
        "plugin.list_trust_hint".into(),
        "Trust a plugin with 'plugin trust <id>' before running it.".into(),
    );

    m.insert("plugin.info_header".into(), "Plugin {}".into());
    m.insert("plugin.info_name".into(), "name:".into());
    m.insert("plugin.info_version".into(), "version:".into());
    m.insert("plugin.info_abi".into(), "abi:".into());
    m.insert("plugin.info_status".into(), "status:".into());
    m.insert("plugin.info_path".into(), "path:".into());
    m.insert("plugin.info_entry".into(), "entry:".into());
    m.insert("plugin.info_hash".into(), "sha256:".into());
    m.insert("plugin.info_description".into(), "about:".into());
    m.insert("plugin.info_commands".into(), "commands:".into());
    m.insert("plugin.info_project".into(), "project:".into());
    m.insert("plugin.info_no_commands".into(), "(no commands)".into());

    m.insert(
        "plugin.installed".into(),
        "Installed '{}' (untrusted) at {}.".into(),
    );
    m.insert(
        "plugin.install_hint".into(),
        "Review it, then enable it with: plugin trust {}".into(),
    );
    m.insert("plugin.install_error".into(), "plugin install: {}".into());
    m.insert("plugin.removed".into(), "Removed plugin '{}'.".into());
    m.insert(
        "plugin.project_remove".into(),
        "Plugin '{}' belongs to this project; delete it from .ntc/plugins manually.".into(),
    );
    m.insert(
        "plugin.project_toggle".into(),
        "Plugin '{}' is a project plugin; untrust it to disable it.".into(),
    );
    m.insert(
        "plugin.trusted_project".into(),
        "Trusted project plugin '{}'.".into(),
    );
    m.insert(
        "plugin.untrusted_project".into(),
        "Untrusted project plugin '{}'.".into(),
    );
    m.insert(
        "plugin.trusted".into(),
        "Trusted '{}' and enabled it (sha256 {}…).".into(),
    );
    m.insert("plugin.trust_commands".into(), "Commands: {}".into());
    m.insert(
        "plugin.command_help_header".into(),
        "Plugin command {}".into(),
    );
    m.insert("plugin.command_help_usage".into(), "usage:".into());
    m.insert("plugin.command_help_about".into(), "about:".into());
    m.insert(
        "plugin.command_help_subcommands".into(),
        "subcommands:".into(),
    );
    m.insert("plugin.command_help_flags".into(), "flags:".into());
    m.insert("plugin.command_help_long".into(), "long form:".into());
    m.insert("plugin.info_direct".into(), "direct".into());
    m.insert("plugin.info_namespaced".into(), "namespaced".into());
    m.insert(
        "plugin.trust_conflict".into(),
        "Cannot trust '{}': {}".into(),
    );
    m.insert(
        "plugin.trust_alias_conflict".into(),
        "Cannot trust '{}': command '{}' collides with a run alias.".into(),
    );
    m.insert(
        "plugin.untrusted".into(),
        "Untrusted and disabled '{}'.".into(),
    );
    m.insert("plugin.trust_error".into(), "plugin {}: {}".into());
    m.insert("plugin.enabled".into(), "Enabled plugin '{}'.".into());
    m.insert("plugin.disabled".into(), "Disabled plugin '{}'.".into());

    m.insert(
        "plugin.not_installed".into(),
        "Plugin '{}' is not installed.".into(),
    );
    m.insert(
        "plugin.need_trust".into(),
        "Plugin '{}' is untrusted; run 'plugin trust {}' first.".into(),
    );
    m.insert(
        "plugin.modified_trust".into(),
        "Plugin '{}' changed since it was trusted; run 'plugin trust {}' again.".into(),
    );
    m.insert(
        "plugin.disabled_state".into(),
        "Plugin '{}' is disabled; run 'plugin enable {}' first.".into(),
    );
    m.insert(
        "plugin.unknown_command".into(),
        "Plugin '{}' has no command '{}'.".into(),
    );
    m.insert("plugin.load_error".into(), "plugin {}: {}".into());
    m.insert("plugin.scan_error".into(), "plugin at {}: {}".into());
    m.insert("plugin.run_error".into(), "plugin {}: {}".into());
    m.insert(
        "plugin.exit_code".into(),
        "plugin '{}' exited with code {}.".into(),
    );
    m.insert(
        "plugin.effect_chdir".into(),
        "plugin chdir '{}' failed: {}".to_string(),
    );
    m.insert(
        "plugin.not_a_source".into(),
        "'{}' is not a directory or a git URL".to_string(),
    );
    m.insert(
        "plugin.git_missing".into(),
        "git is required for URL sources ({})".to_string(),
    );
    m.insert(
        "plugin.clone_failed".into(),
        "cannot clone '{}': {}".to_string(),
    );
    m.insert(
        "plugin.bad_hash".into(),
        "'{}' is not a 64-character hex SHA-256".to_string(),
    );
}
