//! `plugin` — install, trust and run out-of-process plugins.
//!
//!   plugin list | info <id> | install <dir|git-url> [--sha256 <hash>]
//!   plugin remove <id>
//!   plugin trust <id> | untrust <id> | enable <id> | disable <id>
//!   plugin run <id> <command> [args...]
//!   plugin <id> <command> [args...]        (shorthand for run)
//!
//! Trusted commands can also be invoked directly by their exported name
//! (`fetch ...`); the namespaced form remains for scripts and disambiguation.
//! User plugins live under `<config>/ntc/plugins`; a project's `.ntc/plugins`
//! directories are visible too, but only load after an explicit
//! `plugin trust <id>` recorded in the host's project-trust file. See
//! `docs/architecture/plugins.md`.

pub(crate) mod completion;
pub(crate) mod help;

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Result};

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use super::super::support::text::tokenize;
use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_success};
use crate::shell::commands::plugin::{self as host, store};
use crate::t;

/// What `plugin …` was asked to do.
enum Command {
    List,
    Info(String),
    Install {
        source: String,
        sha256: Option<String>,
    },
    Remove(String),
    Trust(String),
    Untrust(String),
    Enable(String),
    Disable(String),
    Run {
        id: String,
        command: String,
        args: String,
    },
    Help,
}

/// Parse the verb grammar. `Err(())` means "print the usage line".
fn parse(tokens: &[String]) -> std::result::Result<Command, ()> {
    let Some(first) = tokens.first() else {
        return Ok(Command::List);
    };
    let rest = &tokens[1..];
    let one = |args: &[String]| -> std::result::Result<String, ()> {
        if args.len() == 1 {
            Ok(args[0].clone())
        } else {
            Err(())
        }
    };
    match first.to_ascii_lowercase().as_str() {
        "list" | "ls" => {
            if rest.is_empty() {
                Ok(Command::List)
            } else {
                Err(())
            }
        }
        "help" | "--help" | "-h" => {
            if rest.is_empty() {
                Ok(Command::Help)
            } else {
                Err(())
            }
        }
        "info" => one(rest).map(Command::Info),
        "install" => parse_install(rest),
        "remove" | "rm" | "uninstall" => one(rest).map(Command::Remove),
        "trust" => one(rest).map(Command::Trust),
        "untrust" => one(rest).map(Command::Untrust),
        "enable" => one(rest).map(Command::Enable),
        "disable" => one(rest).map(Command::Disable),
        "run" => {
            if rest.len() >= 2 {
                Ok(Command::Run {
                    id: rest[0].clone(),
                    command: rest[1].clone(),
                    args: rest[2..].join(" "),
                })
            } else {
                Err(())
            }
        }
        // `plugin <id>` shows info; `plugin <id> <command> …` runs it.
        _ => {
            if rest.is_empty() {
                Ok(Command::Info(first.clone()))
            } else {
                Ok(Command::Run {
                    id: first.clone(),
                    command: rest[0].clone(),
                    args: rest[1..].join(" "),
                })
            }
        }
    }
}

/// `install <source> [--sha256 <hex>]`, in either order.
fn parse_install(args: &[String]) -> std::result::Result<Command, ()> {
    let mut source: Option<String> = None;
    let mut sha256: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let token = &args[i];
        if token == "--sha256" {
            let value = args.get(i + 1).ok_or(())?;
            if sha256.replace(value.clone()).is_some() {
                return Err(());
            }
            i += 2;
            continue;
        }
        if let Some(value) = token.strip_prefix("--sha256=") {
            if value.is_empty() || sha256.replace(value.to_string()).is_some() {
                return Err(());
            }
            i += 1;
            continue;
        }
        if token.starts_with('-') && token.len() > 1 {
            return Err(());
        }
        if source.replace(token.clone()).is_some() {
            return Err(());
        }
        i += 1;
    }
    Ok(Command::Install {
        source: source.ok_or(())?,
        sha256,
    })
}

pub(crate) fn cmd_plugin(args: &str, nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    let command = match parse(&tokens) {
        Ok(command) => command,
        Err(()) => {
            print_error(&t!("plugin.usage"));
            return Ok(false);
        }
    };

    let store = store::PluginStore::user();
    // Cheap directory scan; keeps trust/enable changes visible immediately.
    host::reload();

    match command {
        Command::Help => help::print_plugin_help_section(),
        Command::List => list(&store),
        Command::Info(id) => info(&store, &id),
        Command::Install { source, sha256 } => install(&store, &source, sha256.as_deref()),
        Command::Remove(id) => remove(&store, &id),
        Command::Trust(id) => trust(&store, &id, true),
        Command::Untrust(id) => trust(&store, &id, false),
        Command::Enable(id) => toggle(&store, &id, true),
        Command::Disable(id) => toggle(&store, &id, false),
        Command::Run { id, command, args } => {
            return host::execute::run_command(&store, &id, &command, &args, nav);
        }
    }
    Ok(false)
}

fn status_label(status: store::Status) -> String {
    t!(status.key())
}

/// Commands that will be available as top-level names when this plugin is
/// enabled.
fn exported_commands(
    manifest: &host::manifest::PluginManifest,
) -> Vec<(&str, &host::manifest::PluginCommand)> {
    manifest
        .commands
        .iter()
        .filter(|(_, command)| command.export)
        .map(|(name, command)| (name.as_str(), command))
        .collect()
}

fn alias_conflict(manifest: &host::manifest::PluginManifest) -> Option<String> {
    let aliases = crate::utils::config::Config::get_run_aliases_merged();
    exported_commands(manifest)
        .into_iter()
        .find(|(name, _)| aliases.keys().any(|alias| alias.eq_ignore_ascii_case(name)))
        .map(|(name, _)| name.to_string())
}

/// Check short-name ownership before writing trust state. The plugin's own
/// existing names are allowed so re-trusting after a manifest edit works.
fn can_trust(plugin: &store::InstalledPlugin) -> bool {
    if let Some(name) = alias_conflict(&plugin.manifest) {
        print_error(&t!("plugin.trust_alias_conflict", plugin.manifest.id, name));
        return false;
    }
    match host::check_candidate(&plugin.manifest) {
        Ok(()) => true,
        Err(err) => {
            print_error(&t!(
                "plugin.trust_conflict",
                plugin.manifest.id,
                err.to_string()
            ));
            false
        }
    }
}

fn print_trusted_commands(manifest: &host::manifest::PluginManifest) {
    let exported = exported_commands(manifest);
    if exported.is_empty() {
        return;
    }
    let names: Vec<&str> = exported.iter().map(|(name, _)| *name).collect();
    println!("  {}", t!("plugin.trust_commands", names.join(", ")));
    for (_, command) in exported {
        println!("  {}", command.usage);
    }
}

fn print_row(plugin: &store::InstalledPlugin) {
    let mut commands: Vec<String> = plugin
        .manifest
        .commands
        .iter()
        .map(|(name, command)| {
            if command.export {
                name.clone()
            } else {
                format!("{name} (namespaced)")
            }
        })
        .collect();
    commands.sort();
    let commands = if commands.is_empty() {
        "-".to_string()
    } else {
        commands.join(", ")
    };
    println!(
        "  {:<28} {:<9} {:<10} {}",
        plugin.manifest.id,
        plugin.manifest.version,
        status_label(plugin.status()),
        commands
    );
}

fn list(store: &store::PluginStore) {
    let user = store.scan();
    let project_root = store::current_project_root();
    let project = project_root
        .as_deref()
        .map(|root| (root, store.scan_project(root)));

    let project_count = project.as_ref().map_or(0, |(_, scan)| scan.plugins.len());
    if user.plugins.is_empty() && user.errors.is_empty() && project_count == 0 {
        print_info(&t!("plugin.list_empty"));
        print_info(&t!("plugin.list_hint", store.root().display()));
        return;
    }

    if !user.plugins.is_empty() || !user.errors.is_empty() {
        println!();
        println!("{}", t!("plugin.list_header", user.plugins.len()));
        for plugin in &user.plugins {
            print_row(plugin);
        }
        for (dir, err) in &user.errors {
            print_error(&t!("plugin.scan_error", dir.display(), err));
        }
    }

    if let Some((root, scan)) = &project {
        if !scan.plugins.is_empty() || !scan.errors.is_empty() {
            println!();
            println!("{}", t!("plugin.project_header", store::display_path(root)));
            for plugin in &scan.plugins {
                print_row(plugin);
            }
            for (dir, err) in &scan.errors {
                print_error(&t!("plugin.scan_error", dir.display(), err));
            }
        }
    }

    println!();
    let any_enabled = user
        .plugins
        .iter()
        .any(|plugin| plugin.status() == store::Status::Enabled)
        || project.as_ref().is_some_and(|(_, scan)| {
            scan.plugins
                .iter()
                .any(|plugin| plugin.status() == store::Status::Enabled)
        });
    if !any_enabled {
        print_info(&t!("plugin.list_trust_hint"));
    }
}

fn info(store: &store::PluginStore, id: &str) {
    let Some((plugin, project)) = store.locate(id) else {
        print_error(&t!("plugin.not_installed", id));
        return;
    };
    println!();
    println!("  {}", t!("plugin.info_header", plugin.manifest.id));
    println!("  {:<10} {}", t!("plugin.info_name"), plugin.manifest.name);
    println!(
        "  {:<10} {}",
        t!("plugin.info_version"),
        plugin.manifest.version
    );
    println!("  {:<10} {}", t!("plugin.info_abi"), plugin.manifest.abi);
    println!(
        "  {:<10} {}",
        t!("plugin.info_status"),
        status_label(plugin.status())
    );
    println!("  {:<10} {}", t!("plugin.info_path"), plugin.dir.display());
    if let Some(root) = &project {
        println!(
            "  {:<10} {}",
            t!("plugin.info_project"),
            store::display_path(root)
        );
    }
    println!(
        "  {:<10} {}",
        t!("plugin.info_entry"),
        plugin.manifest.entry
    );
    println!(
        "  {:<10} {}",
        t!("plugin.info_hash"),
        &plugin.manifest_hash[..12.min(plugin.manifest_hash.len())]
    );
    if !plugin.manifest.description.is_empty() {
        println!(
            "  {:<10} {}",
            t!("plugin.info_description"),
            plugin.manifest.description
        );
    }
    if plugin.manifest.commands.is_empty() {
        println!("  {}", t!("plugin.info_no_commands"));
    } else {
        println!("  {}", t!("plugin.info_commands"));
        for (name, command) in &plugin.manifest.commands {
            let summary = command
                .summary
                .get(host::execute::locale_code())
                .unwrap_or("");
            let scope = if command.export {
                t!("plugin.info_direct")
            } else {
                t!("plugin.info_namespaced")
            };
            println!("    {:<16} {}  [{}]", name, summary, scope);
            println!("      {}", command.usage);
        }
    }
    println!();
}

/// A URL that `git clone` understands. Local directories win over this check.
fn is_git_source(source: &str) -> bool {
    let lower = source.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("git@")
        || lower.starts_with("ssh://")
        || lower.starts_with("file://")
        || lower.ends_with(".git")
}

/// Temporary clone directory; removed when installation finishes or fails.
struct TempClone {
    path: PathBuf,
}

impl Drop for TempClone {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn clone_repository(url: &str) -> Result<TempClone> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path =
        std::env::temp_dir().join(format!("ntc-plugin-clone-{}-{stamp}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    let output = std::process::Command::new("git")
        .args(["clone", "--depth", "1", "--quiet", url])
        .arg(&path)
        .output()
        .map_err(|err| anyhow!(t!("plugin.git_missing", format!("{err:#}"))))?;
    if !output.status.success() {
        let _ = std::fs::remove_dir_all(&path);
        bail!(t!(
            "plugin.clone_failed",
            url,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(TempClone { path })
}

fn install(store: &store::PluginStore, source: &str, sha256: Option<&str>) {
    if let Some(hash) = sha256 {
        if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
            print_error(&t!("plugin.bad_hash", hash));
            return;
        }
    }
    let expanded = crate::utils::paths::expand_path_str(source);
    let path = Path::new(&expanded);

    let result = if path.is_dir() {
        store.install(path, sha256)
    } else if is_git_source(&expanded) {
        match clone_repository(&expanded) {
            Ok(clone) => store.install(&clone.path, sha256),
            Err(err) => {
                print_error(&t!("plugin.install_error", format!("{err:#}")));
                return;
            }
        }
    } else {
        print_error(&t!(
            "plugin.install_error",
            t!("plugin.not_a_source", expanded)
        ));
        return;
    };

    match result {
        Ok(plugin) => {
            print_success(&t!(
                "plugin.installed",
                plugin.manifest.id,
                plugin.dir.display()
            ));
            print_info(&t!("plugin.install_hint", plugin.manifest.id));
        }
        Err(err) => print_error(&t!("plugin.install_error", format!("{err:#}"))),
    }
}

fn remove(store: &store::PluginStore, id: &str) {
    if store
        .locate(id)
        .is_some_and(|(_, project)| project.is_some())
    {
        print_error(&t!("plugin.project_remove", id));
        return;
    }
    match store.remove(id) {
        Ok(()) => {
            host::reload();
            print_success(&t!("plugin.removed", id));
        }
        Err(err) => print_error(&t!("plugin.load_error", id, format!("{err:#}"))),
    }
}

fn trust(store: &store::PluginStore, id: &str, trusted: bool) {
    let Some((plugin, project)) = store.locate(id) else {
        print_error(&t!("plugin.not_installed", id));
        return;
    };
    if trusted && !can_trust(&plugin) {
        return;
    }

    match project {
        Some(root) => {
            // Project plugins keep their approval in the host's config, never
            // in the repository's `.ntc/plugins` directory.
            let result = if trusted {
                store.trust_project(&root, id).map(|_| ())
            } else {
                store.untrust_project(&root, id)
            };
            match result {
                Ok(()) => {
                    host::reload();
                    if trusted {
                        print_success(&t!("plugin.trusted_project", id));
                        print_trusted_commands(&plugin.manifest);
                    } else {
                        print_success(&t!("plugin.untrusted_project", id));
                    }
                }
                Err(err) => print_error(&t!("plugin.trust_error", id, format!("{err:#}"))),
            }
        }
        None => {
            let hash = if trusted {
                store.trust(id).map(Some)
            } else {
                store.untrust(id).map(|()| None)
            };
            match hash {
                Ok(Some(hash)) => {
                    host::reload();
                    print_success(&t!("plugin.trusted", id, &hash[..12.min(hash.len())]));
                    print_trusted_commands(&plugin.manifest);
                }
                Ok(None) => {
                    host::reload();
                    print_success(&t!("plugin.untrusted", id));
                }
                Err(err) => print_error(&t!("plugin.trust_error", id, format!("{err:#}"))),
            }
        }
    }
}

fn toggle(store: &store::PluginStore, id: &str, enabled: bool) {
    let Some((plugin, project)) = store.locate(id) else {
        print_error(&t!("plugin.not_installed", id));
        return;
    };
    if project.is_some() {
        print_error(&t!("plugin.project_toggle", id));
        return;
    }
    match plugin.status() {
        store::Status::Untrusted => {
            print_error(&t!("plugin.need_trust", id, id));
            return;
        }
        store::Status::Modified => {
            print_error(&t!("plugin.modified_trust", id, id));
            return;
        }
        _ => {}
    }
    match store.set_enabled(id, enabled) {
        Ok(()) => {
            host::reload();
            if enabled {
                print_success(&t!("plugin.enabled", id));
            } else {
                print_success(&t!("plugin.disabled", id));
            }
        }
        Err(err) => print_error(&t!("plugin.load_error", id, format!("{err:#}"))),
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "plugin",
    aliases: &[],
    help_topic: Some("plugin"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: true,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_plugin),
};

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(args: &str) -> std::result::Result<Command, ()> {
        parse(&tokenize(args))
    }

    fn is_run(command: &Command, id: &str, name: &str, args: &str) -> bool {
        matches!(command, Command::Run { id: got_id, command: got_name, args: got_args }
            if got_id == id && got_name == name && got_args == args)
    }

    #[test]
    fn bare_plugin_lists_and_help_is_help() {
        assert!(matches!(cmd(""), Ok(Command::List)));
        assert!(matches!(cmd("list"), Ok(Command::List)));
        assert!(matches!(cmd("ls"), Ok(Command::List)));
        assert!(matches!(cmd("help"), Ok(Command::Help)));
        assert!(matches!(cmd("--help"), Ok(Command::Help)));
    }

    #[test]
    fn one_argument_verbs_parse() {
        assert!(
            matches!(cmd("info com.example.hello"), Ok(Command::Info(id)) if id == "com.example.hello")
        );
        assert!(
            matches!(cmd("trust com.example.hello"), Ok(Command::Trust(id)) if id == "com.example.hello")
        );
        assert!(
            matches!(cmd("untrust com.example.hello"), Ok(Command::Untrust(id)) if id == "com.example.hello")
        );
        assert!(
            matches!(cmd("enable com.example.hello"), Ok(Command::Enable(id)) if id == "com.example.hello")
        );
        assert!(
            matches!(cmd("disable com.example.hello"), Ok(Command::Disable(id)) if id == "com.example.hello")
        );
        assert!(
            matches!(cmd("remove com.example.hello"), Ok(Command::Remove(id)) if id == "com.example.hello")
        );
    }

    #[test]
    fn install_accepts_a_source_and_an_optional_hash() {
        assert!(matches!(
            cmd("install ./hello"),
            Ok(Command::Install { source, sha256: None }) if source == "./hello"
        ));
        assert!(matches!(
            cmd("install https://example.com/hello.git"),
            Ok(Command::Install { source, sha256: None }) if source.ends_with(".git")
        ));
        assert!(matches!(
            cmd("install ./hello --sha256 abc"),
            Ok(Command::Install { sha256: Some(hash), .. }) if hash == "abc"
        ));
        assert!(matches!(
            cmd("install --sha256=abc ./hello"),
            Ok(Command::Install { sha256: Some(hash), .. }) if hash == "abc"
        ));
        for args in [
            "install",
            "install a b",
            "install a --sha256",
            "install a --bogus",
        ] {
            assert!(cmd(args).is_err(), "{args} accepted");
        }
    }

    #[test]
    fn git_sources_are_recognized() {
        for source in [
            "https://github.com/x/y",
            "http://example.com/y.git",
            "git@github.com:x/y.git",
            "ssh://host/y",
            "file:///tmp/y",
            "./local/repo.git",
        ] {
            assert!(is_git_source(source), "{source}");
        }
        for source in ["./local", "C:/plugins/hello", "hello"] {
            assert!(!is_git_source(source), "{source}");
        }
    }

    #[test]
    fn run_and_shorthand_capture_the_argument_string() {
        assert!(is_run(
            &cmd("run com.example.hello greet World").unwrap(),
            "com.example.hello",
            "greet",
            "World"
        ));
        assert!(is_run(
            &cmd("com.example.hello greet \"big world\"").unwrap(),
            "com.example.hello",
            "greet",
            "big world"
        ));
        // `plugin <id>` shows info instead of failing.
        assert!(
            matches!(cmd("com.example.hello"), Ok(Command::Info(id)) if id == "com.example.hello")
        );
        assert!(is_run(
            &cmd("com.example.hello greet").unwrap(),
            "com.example.hello",
            "greet",
            ""
        ));
    }

    #[test]
    fn malformed_invocations_are_usage_errors() {
        for args in [
            "list extra",
            "trust",
            "trust a b",
            "run com.example.hello",
            "help extra",
            "install",
        ] {
            assert!(cmd(args).is_err(), "{args} accepted");
        }
    }
}
