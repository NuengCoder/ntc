//! `config` — settings dispatcher and management subcommands.

pub(crate) mod completion;
pub(crate) mod help;

mod env;
mod manage;
mod runtime;
mod serve;
mod settings;

use crate::navigator::Navigator;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use env::{config_env, config_rmenv};
use manage::{config_backup, config_editor, config_open, config_reset, config_restore, config_show};
use runtime::{config_history, config_lang, config_qsc, config_threads, config_watch};
use serve::config_serve;
use settings::{
    config_auto_clear_screen, config_autosuggest, config_code_tools, config_color, config_debug,
    config_curzor_symbol, config_datetime, config_depth, config_dir_view, config_exec_info,
    config_file_view, config_git,
    config_idle_hint, config_integration_shell, config_intro_view, config_linenumbers, config_nfe,
    config_output, config_size, config_snip_name, config_todo, config_update_check,
};

pub fn cmd_config(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let args = args.trim();
    // Accept `cfg snip_name=name` as well as the space-separated form. Only
    // this key opts into `=` because `config env NAME=value` owns its own syntax.
    if let Some((key, value)) = args.split_once('=') {
        if key.trim().eq_ignore_ascii_case("snip_name") {
            return config_snip_name(value.trim());
        }
    }
    let parts: Vec<&str> = args.splitn(2, ' ').collect();
    let subcmd = parts.first().copied().unwrap_or("");
    let subargs = parts.get(1).unwrap_or(&"").trim();

    match subcmd {
        "output" | "out" => config_output(subargs),
        "depth" | "d" => config_depth(subargs),
        "linenumbers" | "ln" | "line" => config_linenumbers(subargs),
        "color" | "c" => config_color(subargs),
        "autosuggest" | "as" => config_autosuggest(subargs),
        "idle" | "idle-hint" | "ghost_typing" | "ghost-typing" | "gt" => config_idle_hint(subargs),
        "threads" | "t" => config_threads(subargs),
        "history" | "h" => config_history(subargs),
        "watch" | "w" => config_watch(subargs),
        "git" => config_git(subargs),
        "datetime" | "date_time" | "dt" => config_datetime(subargs),
        "curzor_symbol" | "cursor_symbol" | "cs" => config_curzor_symbol(subargs),
        "editor" | "ed" => config_editor(subargs),
        "backup" | "bk" => config_backup(subargs),
        "reset" => config_reset(_nav),
        "restore" | "pull" => config_restore(_nav),
        "open" => config_open(_nav),
        "show" => config_show(_nav),
        "debug" | "dbg" => config_debug(subargs),
        "info" => config_exec_info(subargs),
        "dir_view" | "dv" => config_dir_view(subargs),
        "file_view" | "fv" => config_file_view(subargs),
        "auto_clear_screen" | "auto-clear-screen" | "acs" => config_auto_clear_screen(subargs),
        "todo" | "td" => config_todo(subargs),
        "size" | "s" => config_size(subargs),
        "snip_name" => config_snip_name(subargs),
        "update_check" | "uc" => config_update_check(subargs),
        "intro_view" | "iv" => config_intro_view(subargs),
        "integration_shell" | "int_shell" | "is" => config_integration_shell(subargs),
        "code_tools" | "ct" => config_code_tools(subargs),
        "nfe" | "nf" => config_nfe(subargs),
        "qsc" => config_qsc(subargs),
        "serve" => config_serve(subargs),
        "lang" | "language" => config_lang(subargs),
        "env" | "vars" => config_env(subargs),
        "rmenv" | "envrm" | "unsetenv" => config_rmenv(subargs),
        _ => {
            println!("{}", t!("cmd.config.title").cyan().bold());
            println!();
            println!("{}", t!("cmd.config.settings_header").yellow());
            println!("  {}", t!("help.config.output"));
            println!("  {}", t!("help.config.depth"));
            println!("  {}", t!("help.config.linenumbers"));
            println!("  {}", t!("help.config.color"));
            println!("  {}", t!("help.config.autosuggest"));
            println!("  {}", t!("help.config.idle"));
            println!("  {}", t!("help.config.git"));
            println!("  {}", t!("help.config.datetime"));
            println!("  {}", t!("help.config.curzor_symbol"));
            println!("  {}", t!("help.config.editor"));
            println!("  {}", t!("help.config.backup"));
            println!("  {}", t!("help.config.debug"));
            println!("  {}", t!("help.config.info"));
            println!("  {}", t!("help.config.dir_view"));
            println!("  {}", t!("help.config.file_view"));
            println!("  {}", t!("help.config.auto_clear_screen"));
            println!("  {}", t!("help.config.todo"));
            println!("  {}", t!("help.config.size"));
            println!("  {}", t!("help.config.snip_name"));
            println!("  {}", t!("help.config.update_check"));
            println!("  {}", t!("help.config.intro_view"));
            println!("  {}", t!("help.config.integration_shell"));
            println!("  {}", t!("help.config.code_tools"));
            println!("  {}", t!("help.config.nfe"));
            println!("  {}", t!("help.config.threads"));
            println!("  {}", t!("help.config.history"));
            println!("  {}", t!("help.config.watch"));
            println!("  {}", t!("help.config.qsc"));
            println!("  {}", t!("help.config.qsc_off"));
            println!("  {}", t!("help.config.serve"));
            println!("  {}", t!("help.config.watch_trigger"));
            println!("  {}", t!("help.config.watch_trigger_off"));
            println!("  {}", t!("help.config.lang"));
            println!();
            println!("{}", t!("cmd.config.mgmt_header").yellow());
            println!("  {}", t!("help.config.show"));
            println!("  {}", t!("help.config.open"));
            println!("  {}", t!("help.config.reset"));
            println!("  {}", t!("help.config.restore"));
            println!("  {}", t!("help.local.init"));
            println!("  {}", t!("help.local.deinit"));
            println!("  {}", t!("help.local.help"));
            println!("  {}", t!("help.showenv.usage"));
            println!("  {}", t!("help.showenv.all"));
            println!("  {}", t!("help.showenv.depth"));
            println!("  {}", t!("help.config.env"));
            println!("  {}", t!("help.config.env_os"));
            println!("  {}", t!("help.config.rmenv"));
            println!();
            println!("{}", t!("cmd.config.examples_header").green());
            println!("  {}", t!("cmd.config.example_output"));
            println!("  {}", t!("cmd.config.example_depth"));
            println!("  {}", t!("cmd.config.example_linenumbers"));
            println!("  {}", t!("cmd.config.example_history"));
            println!("  {}", t!("cmd.config.example_watch"));
            Ok(false)
        }
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "config",
    aliases: &["cfg"],
    help_topic: Some("config"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &["cfg"],
    complete: &completion::COMPLETION,
    subcommand_highlight: true,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_config),
};

#[cfg(test)]
mod tests {
    use super::serve::config_serve;
    use super::settings::{parse_size_action, SizeAction, SizeTarget};
    use super::*;
    use crate::config::{Config, ServeService};
    use std::path::PathBuf;

    #[test]
    fn serve_config_rejects_unknown_service() {
        // Error paths return before touching the global singleton.
        assert!(config_serve("nope").is_ok());
        assert!(config_serve("files --port-default 0").is_ok());
        assert!(config_serve("files --port-default 99999").is_ok());
        assert!(config_serve("files --port-default abc").is_ok());
        assert!(config_serve("files --bind-default").is_ok());
        assert!(config_serve("files --nope").is_ok());
    }

    #[test]
    fn serve_config_set_then_show_roundtrip() {
        // The setter path persists via save() to the test config file
        // (tests never write the real config.toml). Back it up and restore
        // afterwards so the suite never leaves residue behind. The file
        // restore runs INSIDE the serial guard so a parallel test's save()
        // can never land after our restore (a stale-default write was once
        // observed clobbering a live [serve.chess] table).
        let cfg_path = crate::config::test_config_file();
        let backup: Option<(PathBuf, Option<Vec<u8>>)> =
            Some((cfg_path.clone(), std::fs::read(&cfg_path).ok()));
        fn restore(backup: &Option<(PathBuf, Option<Vec<u8>>)>) {
            if let Some((p, prev)) = backup {
                match prev {
                    Some(bytes) => {
                        let _ = std::fs::write(p, bytes);
                    }
                    None => {
                        let _ = std::fs::remove_file(p);
                    }
                }
            }
        }
        // Swap in a clean config so global reads are deterministic.
        Config::with_test_config(Config::new(), || {
            assert!(config_serve("files --port-default 9000").is_ok());
            assert_eq!(Config::global_get_serve_port(ServeService::Files), 9000);
            assert!(config_serve("http-server --bind-default 127.0.0.1").is_ok());
            assert_eq!(
                Config::global_get_serve_bind(ServeService::Http),
                "127.0.0.1"
            );
            // Untouched service keeps defaults.
            assert_eq!(Config::global_get_serve_port(ServeService::Http), 5080);
            // Show paths don't mutate.
            assert!(config_serve("").is_ok());
            assert!(config_serve("files").is_ok());
            assert!(
                config_serve("http-server --port-default 9001 --bind-default 127.0.0.2").is_ok()
            );
            assert_eq!(Config::global_get_serve_port(ServeService::Http), 9001);
            // chess is a real service now.
            assert!(config_serve("chess").is_ok());
            assert!(config_serve("chess --port-default 9100").is_ok());
            assert_eq!(Config::global_get_serve_port(ServeService::Chess), 9100);
            assert!(config_serve("help").is_ok());
            restore(&backup);
        });
        // Best-effort outer restore (covers a panic inside the guard).
        restore(&backup);
    }

    #[test]
    fn parse_size_show_all_when_empty() {
        assert_eq!(parse_size_action(""), Some(SizeAction::ShowAll));
        assert_eq!(parse_size_action("   "), Some(SizeAction::ShowAll));
    }

    #[test]
    fn parse_size_set_all_on_off() {
        assert_eq!(
            parse_size_action("on"),
            Some(SizeAction::Set {
                target: SizeTarget::All,
                state: true
            })
        );
        assert_eq!(
            parse_size_action("off"),
            Some(SizeAction::Set {
                target: SizeTarget::All,
                state: false
            })
        );
        assert_eq!(
            parse_size_action("ON"),
            Some(SizeAction::Set {
                target: SizeTarget::All,
                state: true
            })
        );
    }

    #[test]
    fn parse_size_set_target() {
        assert_eq!(
            parse_size_action("file on"),
            Some(SizeAction::Set {
                target: SizeTarget::Files,
                state: true
            })
        );
        assert_eq!(
            parse_size_action("dirs off"),
            Some(SizeAction::Set {
                target: SizeTarget::Dirs,
                state: false
            })
        );
        assert_eq!(
            parse_size_action("all off"),
            Some(SizeAction::Set {
                target: SizeTarget::All,
                state: false
            })
        );
    }

    #[test]
    fn parse_size_show_target() {
        assert_eq!(
            parse_size_action("file"),
            Some(SizeAction::ShowTarget(SizeTarget::Files))
        );
        assert_eq!(
            parse_size_action("dir"),
            Some(SizeAction::ShowTarget(SizeTarget::Dirs))
        );
        assert_eq!(
            parse_size_action("all"),
            Some(SizeAction::ShowTarget(SizeTarget::All))
        );
    }

    #[test]
    fn parse_size_rejects_invalid() {
        assert_eq!(parse_size_action("bogus"), None);
        assert_eq!(parse_size_action("file maybe"), None);
        assert_eq!(parse_size_action("all on extra"), None);
    }

    #[test]
    fn snip_name_accepts_space_and_equals_forms() {
        let mut nav = Navigator::new().unwrap();
        Config::with_test_config(Config::new(), || {
            cmd_config("snip_name ntcpng", &mut nav).unwrap();
            assert_eq!(Config::global_get_snip_name(), "ntcpng");
            cmd_config("snip_name=team-shot_2", &mut nav).unwrap();
            assert_eq!(Config::global_get_snip_name(), "team-shot_2");
            // Invalid values leave the previous prefix in place.
            assert!(cmd_config("snip_name ../evil", &mut nav).is_ok());
            assert_eq!(Config::global_get_snip_name(), "team-shot_2");
        });
    }

    /// `config gt` / `config ghost_typing` are second names for the idle ghost
    /// typing switch, so they must reach the same setting as `config idle`.
    #[test]
    fn ghost_typing_names_toggle_the_idle_switch() {
        let mut nav = Navigator::new().unwrap();
        Config::with_test_config(Config::new(), || {
            cmd_config("gt off", &mut nav).unwrap();
            assert!(!Config::global_get_idle_hint_enabled());
            cmd_config("ghost_typing on", &mut nav).unwrap();
            assert!(Config::global_get_idle_hint_enabled());
            cmd_config("idle off", &mut nav).unwrap();
            assert!(!Config::global_get_idle_hint_enabled());
            // A bare name only reports, an unknown value is refused.
            assert!(cmd_config("gt", &mut nav).is_ok());
            assert!(cmd_config("gt maybe", &mut nav).is_ok());
            assert!(!Config::global_get_idle_hint_enabled());
        });
    }

    /// `config info` gates the Executing/completion/exit notices around
    /// external commands. Defaults to ON (old behaviour).
    #[test]
    fn exec_info_switch_defaults_on_and_toggles() {
        let mut nav = Navigator::new().unwrap();
        Config::with_test_config(Config::new(), || {
            assert!(Config::global_get_exec_info_enabled());
            cmd_config("info off", &mut nav).unwrap();
            assert!(!Config::global_get_exec_info_enabled());
            cmd_config("info on", &mut nav).unwrap();
            assert!(Config::global_get_exec_info_enabled());
            // Bare form reports, junk is refused and changes nothing.
            assert!(cmd_config("info", &mut nav).is_ok());
            assert!(cmd_config("info maybe", &mut nav).is_ok());
            assert!(Config::global_get_exec_info_enabled());
        });
    }

    /// `config acs` / `config auto_clear_screen` gate the screen wipe that
    /// `cd`, `tp`, `tpb` and `gos` perform. Defaults to ON (old behaviour).
    #[test]
    fn auto_clear_screen_switch_defaults_on_and_toggles() {
        let mut nav = Navigator::new().unwrap();
        Config::with_test_config(Config::new(), || {
            assert!(Config::global_get_auto_clear_screen());
            cmd_config("acs off", &mut nav).unwrap();
            assert!(!Config::global_get_auto_clear_screen());
            cmd_config("auto_clear_screen on", &mut nav).unwrap();
            assert!(Config::global_get_auto_clear_screen());
            // Bare form reports, junk is refused and changes nothing.
            assert!(cmd_config("acs", &mut nav).is_ok());
            assert!(cmd_config("acs maybe", &mut nav).is_ok());
            assert!(Config::global_get_auto_clear_screen());
        });
    }
}
