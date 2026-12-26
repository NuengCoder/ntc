//! Shared ignore/care write helpers.

use crate::config::{Config, ConfigScope};
use crate::output::{print_info, print_success};
use crate::t;
use anyhow::Result;

pub(crate) fn apply_igcare(
    args: &str,
    usage: &str,
    action: fn(&str, ConfigScope) -> std::result::Result<(), Box<dyn std::error::Error>>,
    action_desc: &str,
    scope: ConfigScope,
) -> Result<bool> {
    if args.is_empty() {
        println!("{}", usage);
    } else {
        let mut count = 0;
        for item in args.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            match action(item, scope) {
                Ok(()) => count += 1,
                Err(e) => crate::output::print_error(&e.to_string()),
            }
        }
        Config::reload_global();
        if count > 0 {
            print_success(&t!("cmd.ignore.applied", action_desc, count));
            print_info(&t!("cmd.ignore.scope_target", scope_label(scope)));
            print_info(&t!("cmd.ignore.check_hint"));
        }
    }
    Ok(false)
}

/// Human label of the config store a write targets.
fn scope_label(scope: ConfigScope) -> String {
    if scope.is_local() {
        t!("cmd.ignore.scope_local").to_string()
    } else {
        t!("cmd.ignore.scope_global").to_string()
    }
}


/// `ignore show [dir|ext|file]` / `care show [dir|ext|file]`: print only the
/// ignore sets (for `ignore`) or only the care sets (for `care`) from the
/// global and local stores, in the same layout as `igcared`.
pub(crate) fn show_igcare(care_only: bool, filter: &str) -> Result<bool> {
    use crate::shell::commands::builtin::igcared::render_igcare_row;
    use crate::utils::theme::style::ThemeColorize;

    let which = match filter.trim().to_ascii_lowercase().as_str() {
        "" | "all" => None,
        "dir" | "dirs" => Some(0u8),
        "ext" | "exts" | "extension" | "extensions" => Some(1u8),
        "file" | "files" => Some(2u8),
        _ => {
            crate::output::print_error(&t!("cmd.igcare.show_usage"));
            return Ok(false);
        }
    };

    let render = |sets: &crate::config::IgcareSets| -> String {
        let mut out = String::new();
        let dirs = which.is_none() || which == Some(0);
        let exts = which.is_none() || which == Some(1);
        let files = which.is_none() || which == Some(2);
        if care_only {
            if dirs {
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.cared_dirs"),
                    &sets.cared_directory_names,
                    false,
                ));
            }
            if exts {
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.cared_exts"),
                    &sets.cared_extensions,
                    true,
                ));
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.extra_exts"),
                    &sets.extra_supported_extensions,
                    true,
                ));
            }
            if files {
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.cared_files"),
                    &sets.cared_files,
                    false,
                ));
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.extra_files"),
                    &sets.extra_supported_files,
                    false,
                ));
            }
        } else {
            if dirs {
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.ignored_dirs"),
                    &sets.ignored_directory_names,
                    false,
                ));
            }
            if exts {
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.ignored_exts"),
                    &sets.ignored_extensions,
                    true,
                ));
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.extra_exts"),
                    &sets.extra_supported_extensions,
                    true,
                ));
            }
            if files {
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.ignored_files"),
                    &sets.ignored_files,
                    false,
                ));
                out.push_str(&render_igcare_row(
                    &t!("cmd.igcared.extra_files"),
                    &sets.extra_supported_files,
                    false,
                ));
            }
        }
        out
    };

    let global = Config::global_igcare_sets();
    let local = Config::local_igcare_sets();
    let local_path = Config::get_local_config_path();

    println!();
    println!("{}", t!("cmd.igcared.section_global").cyan().bold());
    println!();
    print!("{}", render(&global));

    println!();
    println!("{}", t!("cmd.igcared.section_local").cyan().bold());
    if let Some(ref path) = local_path {
        println!(
            "{}",
            t!("cmd.igcared.local_config", path.display()).dimmed()
        );
        println!();
        print!("{}", render(&local));
    } else {
        println!();
        println!("  {}", t!("cmd.igcared.no_local").dimmed());
    }
    println!();
    println!("{}", t!("cmd.igcared.scope_help").dimmed());
    Ok(false)
}
