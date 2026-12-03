//! Shared execution path for plugin commands.
//!
//! Both `plugin com.example.id fetch` and the direct exported `fetch` call this
//! module, so trust checks, timeouts, effects and pipeline status cannot drift
//! between the two spellings.

use std::io::IsTerminal;
use std::path::PathBuf;

use anyhow::{anyhow, Result};

use super::runtime;
use super::store::{self, PluginStore, Status};
use crate::navigator::Navigator;
use crate::output::print_error;
use crate::t;

/// Run one plugin command after re-reading its trust state from disk.
pub(crate) fn run_command(
    store: &PluginStore,
    id: &str,
    command: &str,
    args: &str,
    nav: &mut Navigator,
) -> Result<bool> {
    let Some((plugin, _project)) = store.locate(id) else {
        print_error(&t!("plugin.not_installed", id));
        return Ok(false);
    };

    match plugin.status() {
        Status::Enabled => {}
        Status::Untrusted => {
            print_error(&t!("plugin.need_trust", id, id));
            return Ok(false);
        }
        Status::Modified => {
            print_error(&t!("plugin.modified_trust", id, id));
            return Ok(false);
        }
        Status::Disabled => {
            print_error(&t!("plugin.disabled_state", id, id));
            return Ok(false);
        }
    }

    if !plugin.manifest.commands.contains_key(command) {
        print_error(&t!("plugin.unknown_command", id, command));
        return Ok(false);
    }

    let entry = match store::entry_path(&plugin.dir, &plugin.manifest) {
        Ok(path) => path,
        Err(err) => {
            print_error(&t!("plugin.run_error", id, format!("{err:#}")));
            return Ok(false);
        }
    };

    let cwd = nav.current_path().to_path_buf();
    let result = match runtime::run(
        &entry,
        &plugin.dir,
        command,
        args,
        &cwd,
        locale_code(),
        std::io::stdin().is_terminal(),
        runtime::DEFAULT_TIMEOUT,
    ) {
        Ok(result) => result,
        Err(err) => {
            print_error(&t!("plugin.run_error", id, format!("{err:#}")));
            return Ok(false);
        }
    };

    print_plugin_output(&result.stdout);
    if let Err(err) = apply_effects(&result.effects, nav) {
        print_error(&format!("{err:#}"));
    }
    if result.exit_code != 0 {
        print_error(&t!("plugin.exit_code", id, result.exit_code));
        // `print_error` marks the pipeline failed; keep the explicit call so
        // the exit-status contract does not depend on output formatting.
        crate::shell::pipeline::mark_failed();
    }
    Ok(false)
}

/// Plugin output is untrusted text: strip ANSI when stdout is not a terminal.
fn print_plugin_output(text: &str) {
    if text.is_empty() {
        return;
    }
    let clean = if std::io::stdout().is_terminal() {
        text.to_string()
    } else {
        crate::shell::pipeline::strip_ansi_text(text)
    };
    print!("{clean}");
    if !clean.ends_with('\n') {
        println!();
    }
}

fn apply_effects(effects: &[runtime::Effect], nav: &mut Navigator) -> Result<()> {
    for effect in effects {
        match effect {
            runtime::Effect::Chdir(path) => {
                let requested = PathBuf::from(path);
                let target = if requested.is_absolute() {
                    requested
                } else {
                    nav.current_path().join(requested)
                };
                nav.go_to(&target)
                    .map_err(|err| anyhow!(t!("plugin.effect_chdir", path, format!("{err:#}"))))?;
            }
            runtime::Effect::SetEnv { name, value } => std::env::set_var(name, value),
            runtime::Effect::UnsetEnv(name) => std::env::remove_var(name),
        }
    }
    Ok(())
}

/// Manifest strings are keyed by short locale code (`en`, `th`, `zh`, `lo`).
pub(crate) fn locale_code() -> &'static str {
    match crate::utils::config::Config::global_get_language().as_str() {
        "thai" => "th",
        "chinese" => "zh",
        "lao" => "lo",
        _ => "en",
    }
}
