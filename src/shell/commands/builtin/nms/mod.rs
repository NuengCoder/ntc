//! `nms` command — NTC Music media scanner.
//!
//! - `nms scan [-d|--depth <n>] [-s|--size] [-l|--long <dur>] [--care]` lists
//!   audio + video files under the current directory, in the same style as
//!   `scan ext`; `-l`/`--long` keeps only media longer than a duration.
//! - `nms` / `nms help` prints the usage guide.
//!
//! Playback was removed: it required an OS audio backend (`cpal`) that links
//! against `ActivateAudioInterfaceAsync` on Windows, unavailable on Windows 7.
//! Scanning uses metadata only, so it works there without any sound DLL.

pub(crate) mod completion;
pub(crate) mod help;
#[allow(clippy::module_inception)] // engine submodule keeps its name for grep-ability
pub(crate) mod nms;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use crate::explorer::human_readable_size;
use crate::navigator::Navigator;
use crate::output::{print_error, print_info, print_success};
use crate::shell::commands::builtin::nms::nms::scan::ScanOpts;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;

/// Tokenize on whitespace, honoring double quotes (`nms scan "my folder"`).
fn tokenize(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in args.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ' ' | '\t' if !in_quotes => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn cmd_nms(args: &str, nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if tokens.is_empty() {
        print_usage();
        return Ok(false);
    }
    match tokens[0].to_lowercase().as_str() {
        "scan" | "list" | "ls" => cmd_nms_scan(&tokens[1..], nav),
        "help" | "-h" | "--help" => {
            print_usage();
            Ok(false)
        }
        other => {
            print_error(&t!("cmd.nms.unknown_sub", other));
            println!();
            print_usage();
            Ok(false)
        }
    }
}

fn print_usage() {
    println!("{}", t!("cmd.nms.usage_title").cyan().bold());
    println!("  {}", t!("cmd.nms.help_scan"));
    println!("  {}", t!("cmd.nms.help_help"));
    println!();
    println!("{}", t!("cmd.nms.options_title").green());
    println!("{}", t!("cmd.nms.help_depth"));
    println!("{}", t!("cmd.nms.help_size"));
    println!("{}", t!("cmd.nms.help_long"));
    println!("{}", t!("cmd.nms.help_care"));
    println!();
    println!("{}", t!("cmd.nms.examples_title").green());
    println!("    {}", t!("cmd.nms.example_scan"));
    println!("    {}", t!("cmd.nms.example_long"));
}

/// `nms scan [-d|--depth <n>] [-s|--size] [-l|--long <dur>] [--care]`
fn cmd_nms_scan(tokens: &[String], nav: &Navigator) -> Result<bool> {
    let mut max_depth: Option<usize> = None;
    let mut show_size = false;
    let mut care = false;
    let mut min_duration = None;

    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i].as_str();

        // Support the `--long=<dur>` spelling in addition to `--long <dur>`.
        if let Some(val) = tok.strip_prefix("--long=") {
            match crate::shell::commands::builtin::nms::nms::parse_duration(val) {
                Some(d) => min_duration = Some(d),
                None => {
                    print_error(&t!("cmd.nms.invalid_long", val));
                    return Ok(false);
                }
            }
            i += 1;
            continue;
        }

        match tok.to_lowercase().as_str() {
            "-d" | "--depth" => {
                let Some(val) = tokens.get(i + 1) else {
                    print_error(&t!("cmd.nms.depth_usage"));
                    return Ok(false);
                };
                match val.parse::<usize>() {
                    Ok(n) => max_depth = Some(n),
                    Err(_) => {
                        print_error(&t!("cmd.nms.invalid_depth", val));
                        return Ok(false);
                    }
                }
                i += 2;
            }
            "-s" | "--size" => {
                show_size = true;
                i += 1;
            }
            "-l" | "--long" => {
                let Some(val) = tokens.get(i + 1) else {
                    print_error(&t!("cmd.nms.long_usage"));
                    return Ok(false);
                };
                match crate::shell::commands::builtin::nms::nms::parse_duration(val) {
                    Some(d) => min_duration = Some(d),
                    None => {
                        print_error(&t!("cmd.nms.invalid_long", val));
                        return Ok(false);
                    }
                }
                i += 2;
            }
            "--care" => {
                care = true;
                i += 1;
            }
            other => {
                print_error(&t!("cmd.nms.unknown_option", other));
                return Ok(false);
            }
        }
    }

    let opts = ScanOpts {
        max_depth,
        care,
        min_duration,
    };
    let entries =
        crate::shell::commands::builtin::nms::nms::scan::scan_media(nav.current_path(), &opts);

    if entries.is_empty() {
        if let Some(thr) = min_duration {
            print_info(&t!(
                "cmd.nms.long_none",
                crate::shell::commands::builtin::nms::nms::format_time(thr)
            ));
        } else {
            print_info(&t!("cmd.nms.no_files"));
        }
        return Ok(false);
    }

    println!("{}", t!("cmd.nms.list_title").cyan().bold());
    let show_dur = min_duration.is_some();
    for e in &entries {
        let dur = e
            .duration
            .map(crate::shell::commands::builtin::nms::nms::format_time);
        let detail = match (show_dur, show_size) {
            (true, true) => Some(format!(
                "{}, {}",
                dur.unwrap_or_else(|| "--:--".into()),
                human_readable_size(e.size)
            )),
            (true, false) => Some(dur.unwrap_or_else(|| "--:--".into())),
            (false, true) => Some(human_readable_size(e.size)),
            (false, false) => None,
        };
        match detail {
            Some(d) => println!("  {} ({})", e.rel, d),
            None => println!("  {}", e.rel),
        }
    }
    println!("{}", "─".repeat(40));
    if show_size {
        let total: u64 = entries.iter().map(|e| e.size).sum();
        print_success(&t!(
            "cmd.nms.total_files_size",
            entries.len(),
            human_readable_size(total)
        ));
    } else {
        print_success(&t!("cmd.nms.total_files", entries.len()));
    }
    Ok(false)
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "nms",
    aliases: &[],
    help_topic: Some("nms"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: true,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_nms),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_respects_quotes() {
        assert_eq!(tokenize("scan \"my folder\""), vec!["scan", "my folder"]);
    }
}
