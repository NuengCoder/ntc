//! Language/localization system for ntc.
//! Provides a global language pack loaded from built-in English defaults
//! with optional external `.ntc_lang` overrides from `~/.config/ntc/lang/`.

pub mod en;
pub mod lo;
pub mod th;
pub mod zh;

use std::collections::HashMap;
use std::sync::RwLock;

/// Macro to get a localized string by dot-notation key.
///
/// # Examples
/// ```
/// let title = ntc::t!("help.cd.title");
/// let label = ntc::t!("config.lang.set", "thai");
/// assert!(!title.is_empty());
/// assert!(!label.is_empty());
/// ```
#[macro_export]
macro_rules! t {
    ($key:expr) => {
        $crate::utils::config::lang::get($key)
    };
    ($key:expr $(, $arg:expr)* $(,)?) => {
        $crate::utils::config::lang::format_get($key, &[$($arg.to_string()),*])
    };
}

/// Flatten nested TOML tables into dot-notation keys, merging into `map`.
fn flatten_toml(value: &toml::Value, prefix: &str, map: &mut HashMap<String, String>) {
    match value {
        toml::Value::Table(table) => {
            for (k, v) in table {
                let new_prefix = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{}.{}", prefix, k)
                };
                flatten_toml(v, &new_prefix, map);
            }
        }
        toml::Value::String(s) => {
            map.insert(prefix.to_string(), s.clone());
        }
        _ => {}
    }
}

/// Load a language pack: start with built-in English defaults,
/// then merge external `.ntc_lang` if available.
pub fn load(code: &str) -> HashMap<String, String> {
    let mut map = match code {
        "chinese" => zh::build_map(),
        "thai" => th::build_map(),
        "lao" => lo::build_map(),
        _ => en::build_map(),
    };

    let lang_dir = dirs::config_dir().map(|d| d.join("ntc").join("lang"));
    if let Some(dir) = lang_dir {
        let lang_file = dir.join(format!("{}.ntc_lang", code));
        if lang_file.exists() {
            if let Ok(content) = std::fs::read_to_string(&lang_file) {
                if let Ok(toml_value) = content.parse::<toml::Value>() {
                    flatten_toml(&toml_value, "", &mut map);
                }
            }
        }
    }

    map
}

/// Global language pack singleton.
static LANG_PACK: std::sync::LazyLock<RwLock<HashMap<String, String>>> =
    std::sync::LazyLock::new(|| RwLock::new(en::build_map()));

/// Directly set the global language pack (no GLOBAL_CONFIG access — safe during boot).
pub fn set_map(map: HashMap<String, String>) {
    if let Ok(mut guard) = LANG_PACK.write() {
        *guard = map;
    }
}

/// Snapshot of the active language pack. Test-only: help captures pin the
/// built-in English pack and restore whatever was active afterwards.
#[cfg(test)]
pub(crate) fn snapshot() -> HashMap<String, String> {
    match LANG_PACK.read() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    }
}

/// Re-initialize the global language pack from the current config setting.
pub fn reload() {
    let code = crate::utils::config::Config::global_get_language();
    let map = load(&code);
    set_map(map);
}

/// Get a localized string by key. Falls back to the key itself if not found.
pub fn get(key: &str) -> String {
    if let Ok(guard) = LANG_PACK.read() {
        guard.get(key).cloned().unwrap_or_else(|| key.to_string())
    } else {
        key.to_string()
    }
}

/// Get a localized string with runtime `{}` substitution.
/// Replaces `{}` in the template with the given args in order.
pub fn format_get(key: &str, args: &[String]) -> String {
    let template = get(key);
    if args.is_empty() {
        return template;
    }
    let mut result = String::with_capacity(template.len());
    let mut rest = template.as_str();
    for arg in args {
        if let Some(pos) = rest.find("{}") {
            result.push_str(&rest[..pos]);
            result.push_str(arg);
            rest = &rest[pos + 2..];
        } else {
            result.push_str(rest);
            rest = "";
            break;
        }
    }
    result.push_str(rest);
    result
}

/// List all available language codes: built-in + external `.ntc_lang` files.
pub fn available_languages() -> Vec<String> {
    let mut langs: Vec<String> = vec![
        "english".to_string(),
        "thai".to_string(),
        "lao".to_string(),
        "chinese".to_string(),
    ];

    if let Some(dir) = dirs::config_dir().map(|d| d.join("ntc").join("lang")) {
        if dir.exists() {
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map_or(false, |e| e == "ntc_lang") {
                        if let Some(stem) = path.file_stem() {
                            let code = stem.to_string_lossy().to_string();
                            if !langs.contains(&code) {
                                langs.push(code);
                            }
                        }
                    }
                }
            }
        }
    }

    langs
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    /// Keys referenced by the Termux / npm-guide / cloudflared features.
    /// Every key must exist in ALL four bundled language packs so that
    /// non-English users never see a raw key string.
    const REQUIRED_KEYS: &[&str] = &[
        // Termux pkg recommendation
        "ntpkg.termux_use_pkg",
        "ntpkg.termux_cmd",
        "ntpkg.termux_no_pkg",
        // npm guide
        "ntpkg.npm_section_node_first",
        "ntpkg.npm_node_found_at",
        "ntpkg.npm_node_not_found",
        "ntpkg.npm_install_via_pkg",
        "ntpkg.npm_install_via_ntpkg",
        "ntpkg.npm_ntpkg_cmd",
        "ntpkg.npm_cmd",
        "ntpkg.npm_or_download_nodejs",
        "ntpkg.npm_or_fnm_nvm_volta",
        "ntpkg.npm_found_at",
        "ntpkg.npm_not_found",
        "ntpkg.npm_then_run",
        "ntpkg.npm_then_rerun",
        "ntpkg.npm_bin_not_in_path",
        "ntpkg.path_add_label",
        "ntpkg.npm_install_section",
        "ntpkg.npm_run_cmd_label",
        // cloudflared tunnel
        "cmd.serve.cloudflared_starting",
        "cmd.serve.cloudflared_missing",
        // contextual --help <cr> hint
        "help.context.cr",
        // editor status lines that previously leaked raw keys
        "help.deadlock.clear",
        "editor.mode_search_count",
        "editor.query_upper_lower_required",
    ];

    const TIME_KEYS: &[&str] = &[
        "cmd.time.count_usage",
        "cmd.time.run_usage",
        "cmd.time.executing",
        "cmd.time.elapsed",
        "cmd.time.exit_status",
        "cmd.time.terminated",
        "cmd.time.first_command",
        "cmd.time.second_command",
        "cmd.time.first_result",
        "cmd.time.second_result",
        "cmd.time.outputs_match",
        "cmd.time.outputs_differ",
        "cmd.time.large_diff",
        "cmd.time.invalid_duration",
        "cmd.time.cancelled",
        "cmd.time.finished",
        "cmd.time.remaining",
        "cmd.time.compare_usage",
        "cmd.time.bench_usage",
        "cmd.time.invalid_runs",
        "cmd.time.bench_header",
        "cmd.time.bench_run",
        "cmd.time.bench_summary",
        "cmd.time.bench_min",
        "cmd.time.bench_max",
        "cmd.time.bench_mean",
        "cmd.time.bench_median",
        "cmd.time.bench_note",
        "cmd.time.status_ok",
        "cmd.time.status_failed",
        "cmd.time.ignoring_whitespace",
        "help.time.title",
        "help.time.run",
        "help.time.compare",
        "help.time.bench",
        "help.time.count",
        "help.time.help",
        "help.time.note",
    ];

    #[test]
    fn time_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", TIME_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", TIME_KEYS);
        assert_keys_present(super::th::build_map(), "thai", TIME_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", TIME_KEYS);
    }

    const UPTIMI_KEYS: &[&str] = &[
        "cmd.uptimi.line",
        "cmd.uptimi.line_no_load",
        "help.uptimi.title",
        "help.uptimi.usage",
        "help.uptimi.example1",
        "help.compact.uptimi",
    ];

    #[test]
    fn uptimi_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", UPTIMI_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", UPTIMI_KEYS);
        assert_keys_present(super::th::build_map(), "thai", UPTIMI_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", UPTIMI_KEYS);
    }

    #[test]
    fn uptimi_keys_are_translated_outside_english() {
        let en = super::en::build_map();
        assert_translated(super::zh::build_map(), &en, "chinese", UPTIMI_KEYS);
        assert_translated(super::th::build_map(), &en, "thai", UPTIMI_KEYS);
        assert_translated(super::lo::build_map(), &en, "lao", UPTIMI_KEYS);
    }

    const QUR_KEYS: &[&str] = &[
        "misc.qur.usage",
        "misc.qur.example1",
        "misc.qur.example2",
        "misc.qur.example3",
        "misc.qur.example4",
        "misc.qur.searching",
        "misc.qur.no_files",
        "misc.qur.no_matches",
        "misc.qur.files_header",
        "misc.qur.summary_header",
        "misc.qur.summary_hint",
        "misc.qur.replace_preview",
        "misc.qur.confirm",
        "misc.qur.cancelled",
        "misc.qur.replaced",
        "misc.qur.skipped",
        "misc.qur.many_results",
        "misc.qur.replace_needs_select",
        "misc.qur.display_needs_select",
        "misc.qur.empty_select",
        "misc.qur.empty_replace",
        "misc.qur.stdin_needs_select",
        "misc.qur.mode_conflict",
        "help.context.qur.needs_glob",
        "help.context.qur.select_value",
        "help.context.qur.replace_value",
        "help.context.qur.depth_value",
        "help.context.qur.limit_value",
        "help.context.qur.next_select",
        "help.context.qur.next_display_replace",
        "help.context.qur.next_depth",
        "help.qur.usage",
    ];

    /// Every `ran check` key must exist in all four bundled language packs.
    const RAN_CHECK_KEYS: &[&str] = &[
        "ran.check_title",
        "ran.check_ok",
        "ran.check_problems",
        "ran.check_error",
        "ran.check_hint",
        "ran.help_check_fmt",
        "help.ran.check",
    ];

    #[test]
    fn ran_check_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", RAN_CHECK_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", RAN_CHECK_KEYS);
        assert_keys_present(super::th::build_map(), "thai", RAN_CHECK_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", RAN_CHECK_KEYS);
    }

    /// Every `ran info` key must exist in all four bundled language packs.
    const RAN_INFO_KEYS: &[&str] = &[
        "ran.help_info",
        "ran.info_usage",
        "ran.info_title",
        "ran.info_file",
        "ran.info_deps",
        "ran.info_order",
        "ran.info_command",
        "ran.info_env",
        "ran.info_good",
        "ran.info_bad",
        "ran.info_none",
        "ran.info_os",
        "ran.info_os_other",
        "help.ran.info",
    ];

    #[test]
    fn ran_info_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", RAN_INFO_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", RAN_INFO_KEYS);
        assert_keys_present(super::th::build_map(), "thai", RAN_INFO_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", RAN_INFO_KEYS);
    }

    /// Every hook key must exist in all four bundled language packs.
    const RAN_HOOK_KEYS: &[&str] = &[
        "ran.dry_run.good",
        "ran.dry_run.bad",
        "ran.section_hooks",
        "ran.desc_hooks",
        "ran.hook_good",
        "ran.hook_bad",
        "ran.good_failed",
        "ran.bad_failed",
        "ranfile.on_good",
        "ranfile.on_bad",
        "help.ran.hooks",
    ];

    #[test]
    fn ran_hook_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", RAN_HOOK_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", RAN_HOOK_KEYS);
        assert_keys_present(super::th::build_map(), "thai", RAN_HOOK_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", RAN_HOOK_KEYS);
    }

    /// Every `ran fmt` key must exist in all four bundled language packs.
    const RAN_FMT_KEYS: &[&str] = &[
        "ran.help_fmt",
        "ran.fmt.usage",
        "ran.fmt.unknown",
        "ran.fmt.current",
        "ran.fmt.no_file",
        "ran.fmt.already",
        "ran.fmt.confirm",
        "ran.fmt.skipped",
        "ran.fmt.exists",
        "ran.fmt.written",
        "ran.fmt.old_kept",
        "ran.fmt.no_terminal",
        "help.ran.fmt",
    ];

    /// Every `doctor` key must exist in all four bundled language packs.
    /// `doctor.title` is the command name and stays identical everywhere, so
    /// it is checked for presence but not for translation.
    const DOCTOR_KEYS: &[&str] = &[
        "doctor.title",
        "doctor.platform",
        "doctor.no_config_dir",
        "doctor.config_new",
        "doctor.config_ok",
        "doctor.config_unwritable",
        "doctor.settings",
        "doctor.install",
        "doctor.install_missing",
        "doctor.ran_none",
        "doctor.ran_ok",
        "doctor.ran_env",
        "doctor.ran_problems",
        "doctor.ran_error",
        "doctor.ntpkg_none",
        "doctor.ntpkg_ok",
        "doctor.ntpkg_error",
        "doctor.ntpkg_path",
        "doctor.ok",
        "doctor.issues",
        "help.doctor.title",
        "help.doctor.usage",
        "help.doctor.example1",
        "help.compact.doctor",
    ];

    #[test]
    fn doctor_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", DOCTOR_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", DOCTOR_KEYS);
        assert_keys_present(super::th::build_map(), "thai", DOCTOR_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", DOCTOR_KEYS);
    }

    #[test]
    fn doctor_keys_are_translated_outside_english() {
        let en = super::en::build_map();
        let translated = &DOCTOR_KEYS[1..];
        assert_translated(super::zh::build_map(), &en, "chinese", translated);
        assert_translated(super::th::build_map(), &en, "thai", translated);
        assert_translated(super::lo::build_map(), &en, "lao", translated);
    }

    /// Every string the interactive `gs` pager paints must exist in all four
    /// packs. The key bindings themselves (`j/k`, `n/p`) are language-neutral and
    /// so live in the presence list only.
    const GS_PAGER_KEYS: &[&str] = &[
        "misc.gs.pager.header",
        "misc.gs.pager.hint_help",
        "misc.gs.pager.hint_pattern",
        "misc.gs.pager.hint_open",
        "misc.gs.pager.hint_row",
        "misc.gs.pager.hint_move",
        "misc.gs.pager.hint_page",
        "misc.gs.pager.hint_context",
        "misc.gs.pager.hint_quit",
        "misc.gs.pager.hint_type",
        "misc.gs.pager.hint_accept",
        "misc.gs.pager.hint_cancel",
        "misc.gs.pager.pattern_box",
        "misc.gs.pager.searching",
        "help.gs.interactive",
    ];

    #[test]
    fn gs_pager_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", GS_PAGER_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", GS_PAGER_KEYS);
        assert_keys_present(super::th::build_map(), "thai", GS_PAGER_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", GS_PAGER_KEYS);
    }

    #[test]
    fn gs_pager_prose_is_translated_outside_english() {
        let prose: Vec<&str> = GS_PAGER_KEYS
            .iter()
            .copied()
            .filter(|k| !matches!(*k, "misc.gs.pager.hint_move" | "misc.gs.pager.hint_page"))
            .collect();
        let en = super::en::build_map();
        assert_translated(super::zh::build_map(), &en, "chinese", &prose);
        assert_translated(super::th::build_map(), &en, "thai", &prose);
        assert_translated(super::lo::build_map(), &en, "lao", &prose);
    }

    #[test]
    fn ran_fmt_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", RAN_FMT_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", RAN_FMT_KEYS);
        assert_keys_present(super::th::build_map(), "thai", RAN_FMT_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", RAN_FMT_KEYS);
    }

    #[test]
    fn ran_fmt_keys_are_translated_outside_english() {
        let en = super::en::build_map();
        assert_translated(super::zh::build_map(), &en, "chinese", RAN_FMT_KEYS);
        assert_translated(super::th::build_map(), &en, "thai", RAN_FMT_KEYS);
        assert_translated(super::lo::build_map(), &en, "lao", RAN_FMT_KEYS);
    }

    #[test]
    fn qur_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", QUR_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", QUR_KEYS);
        assert_keys_present(super::th::build_map(), "thai", QUR_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", QUR_KEYS);
    }

    /// Every `secops` shell and help key must exist in all four packs.
    const SECOPS_KEYS: &[&str] = &[
        "secops.no_args",
        "secops.editor_fail",
        "secops.unknown_cmd",
        "secops.hint_help",
        "secops.bye",
        "secops.scan_usage",
        "secops.report_written",
        "secops.report_usage",
        "secops.firewall_usage",
        "secops.firewall_policy_usage",
        "secops.firewall_add_usage",
        "secops.firewall_remove_usage",
        "secops.firewall_block_usage",
        "secops.firewall_program_usage",
        "secops.firewall_log_usage",
        "secops.firewall_profile_usage",
        "secops.firewall_reset_confirm",
        "secops.firewall_reset_cancelled",
        "secops.firewall_export_usage",
        "secops.firewall_import_usage",
        "secops.firewall_no_profiles",
        "secops.firewall_ufw_program",
        "secops.firewall_ufw_hint",
        "secops.firewall_linux_remove_hint",
        "secops.firewall_linux_import_hint",
        "secops.firewall_missing_value",
        "secops.firewall_unknown_flag",
        "secops.admin_required",
        "secops.linux_ufw_missing",
        "secops.not_supported",
        "secops.macos_rules",
        "secops.audit_admin_hint",
        "secops.audit_unavailable",
        "secops.admin_hint_users",
        "help.secops.title",
        "help.secops.launch",
        "help.secops.overview",
        "help.secops.firewall",
        "help.secops.hardening",
        "help.secops.ports",
        "help.secops.users",
        "help.secops.scan",
        "help.secops.audit",
        "help.secops.report",
        "help.secops.clear",
        "help.secops.exit",
        "help.secops.note",
        "help.secops.example1",
        "help.secops.example2",
        "help.secops.example3",
        "help.compact.secops",
    ];

    /// Every key the English master pack defines must exist in the other
    /// three packs, so a new string cannot ship in English only. Translation
    /// quality is checked per feature above; this is the completeness net.
    #[test]
    fn every_english_key_exists_in_all_packs() {
        let en = super::en::build_map();
        let packs = [
            ("chinese", super::zh::build_map()),
            ("thai", super::th::build_map()),
            ("lao", super::lo::build_map()),
        ];
        for (lang, map) in packs {
            let mut missing: Vec<&String> = en.keys().filter(|k| !map.contains_key(*k)).collect();
            missing.sort();
            assert!(
                missing.is_empty(),
                "{} pack is missing {} key(s): {:?}",
                lang,
                missing.len(),
                missing
            );
        }
    }

    #[test]
    fn secops_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SECOPS_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SECOPS_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SECOPS_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SECOPS_KEYS);
    }

    #[test]
    fn secops_prose_is_translated_outside_english() {
        let en = super::en::build_map();
        let prose: Vec<&str> = SECOPS_KEYS
            .iter()
            .copied()
            .filter(|k| {
                !matches!(
                    *k,
                    "help.secops.example1" | "help.secops.example2" | "help.secops.example3"
                )
            })
            .collect();
        assert_translated(super::zh::build_map(), &en, "chinese", &prose);
        assert_translated(super::th::build_map(), &en, "thai", &prose);
        assert_translated(super::lo::build_map(), &en, "lao", &prose);
    }

    fn assert_all_present(map: HashMap<String, String>, lang: &str) {
        assert_keys_present(map, lang, REQUIRED_KEYS);
    }

    fn assert_keys_present(map: HashMap<String, String>, lang: &str, keys: &[&str]) {
        let missing: Vec<&str> = keys
            .iter()
            .copied()
            .filter(|k| !map.contains_key(*k))
            .collect();
        assert!(
            missing.is_empty(),
            "{lang} pack is missing keys: {:?}",
            missing
        );
    }

    /// Assert these keys are really translated — present *and* different from
    /// the English master pack — so an empty stub cannot hide behind the
    /// fallback.
    fn assert_translated(
        map: HashMap<String, String>,
        en: &HashMap<String, String>,
        lang: &str,
        keys: &[&str],
    ) {
        let untranslated: Vec<&str> = keys
            .iter()
            .copied()
            .filter(|k| map.get(*k).map(|v| en.get(*k) == Some(v)).unwrap_or(true))
            .collect();
        assert!(
            untranslated.is_empty(),
            "{lang} pack still shows English for: {untranslated:?}"
        );
    }

    #[test]
    fn termux_and_cloudflared_keys_exist_in_all_languages() {
        assert_all_present(super::en::build_map(), "english");
        assert_all_present(super::zh::build_map(), "chinese");
        assert_all_present(super::th::build_map(), "thai");
        assert_all_present(super::lo::build_map(), "lao");
    }

    /// Every `scr` script-runner key must exist in all four bundled language packs.
    const SCR_KEYS: &[&str] = &[
        "help.scr.continue",
        "help.scr.direct",
        "help.scr.example1",
        "help.scr.example2",
        "help.scr.example3",
        "help.scr.help",
        "help.scr.init",
        "help.scr.ls",
        "help.scr.run",
        "help.scr.title",
        "scr.calling_not_allowed",
        "scr.cmd_failed",
        "scr.completed",
        "scr.continue_warn",
        "scr.desc_args",
        "scr.desc_break",
        "scr.desc_call",
        "scr.desc_exit",
        "scr.desc_expr",
        "scr.desc_fn_env",
        "scr.desc_fn_math",
        "scr.desc_fn_nprintf",
        "scr.desc_fn_strings",
        "scr.desc_for",
        "scr.desc_force",
        "scr.desc_func",
        "scr.desc_functions_header",
        "scr.desc_if",
        "scr.desc_input",
        "scr.desc_interp",
        "scr.desc_loop",
        "scr.desc_pipe",
        "scr.desc_return",
        "scr.desc_set",
        "scr.desc_showexc",
        "scr.desc_while",
        "scr.done_errors",
        "scr.err_break_outside_loop",
        "scr.err_expr",
        "scr.err_func_args",
        "scr.err_func_missing",
        "scr.err_loop_limit",
        "scr.err_recursion",
        "scr.error_at",
        "scr.executing",
        "scr.failed_abort",
        "scr.help_continue",
        "scr.help_direct",
        "scr.help_help",
        "scr.help_init",
        "scr.help_ls",
        "scr.help_run",
        "scr.help_syntax_header",
        "scr.help_title",
        "scr.help_usage",
        "scr.init_created",
        "scr.init_exists",
        "scr.input_eof",
        "scr.input_prompt",
        "scr.ls_empty",
        "scr.ls_title",
        "scr.nested_too_deep",
        "scr.no_commands",
        "scr.not_found",
        "scr.parse_error",
        "scr.parse_failed",
        "scr.pipe_refused",
        "scr.start",
        "scr.syscmd",
        "scr.syscmd_exit",
        "scr.syscmd_terminated",
    ];

    #[test]
    fn scr_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SCR_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SCR_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SCR_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SCR_KEYS);
    }

    /// Every `git` integration key must exist in all four bundled language packs.
    const GIT_KEYS: &[&str] = &[
        "git.ahead",
        "git.behind",
        "git.branch_failed",
        "git.branch_header",
        "git.checking_status",
        "git.clean",
        "git.completed",
        "git.detached_header",
        "git.executing",
        "git.exit_code",
        "git.failed",
        "git.help_branch",
        "git.help_diff",
        "git.help_example1",
        "git.help_example2",
        "git.help_log",
        "git.help_passthrough",
        "git.help_status",
        "git.help_title",
        "git.examples_header",
        "git.log_empty",
        "git.log_failed",
        "git.no_git_binary",
        "git.not_repo",
        "git.section_conflicts",
        "git.section_staged",
        "git.section_unstaged",
        "git.section_untracked",
        "git.status_failed",
        "git.terminated",
        "git.upstream",
        "editor.git_disabled",
        "editor.git_no_blame",
        "editor.git_no_diff",
        "editor.git_quit_hint",
        "editor.mode_git_diff",
        "help.config.git",
        "help.git.branch",
        "help.git.diff",
        "help.git.example1",
        "help.git.example2",
        "help.git.example3",
        "help.git.log",
        "help.git.passthrough",
        "help.git.status",
        "help.git.title",
        "msg.setGit.error",
        "msg.setGit.off",
        "msg.setGit.on",
        "msg.setGit.status",
    ];

    #[test]
    fn git_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", GIT_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", GIT_KEYS);
        assert_keys_present(super::th::build_map(), "thai", GIT_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", GIT_KEYS);
    }

    /// Every `integration_shell` key must exist in all four bundled packs.
    const ISHELL_KEYS: &[&str] = &[
        "help.config.integration_shell",
        "msg.setIS.bash_completion_install",
        "msg.setIS.bash_completion_missing",
        "msg.setIS.bash_completion_ok",
        "msg.setIS.bash_exited",
        "msg.setIS.bash_linux_only",
        "msg.setIS.bash_missing",
        "msg.setIS.bash_start_failed",
        "msg.setIS.bash_stopped",
        "msg.setIS.error",
        "msg.setIS.off",
        "msg.setIS.on",
        "msg.setIS.platform",
        "msg.setIS.ps_windows_only",
        "msg.setIS.status",
        "msg.setIS.zsh_exited",
        "msg.setIS.zsh_macos_only",
        "msg.setIS.zsh_missing",
        "msg.setIS.zsh_start_failed",
        "msg.setIS.zsh_stopped",
        "msg.showcg.label_integration_shell",
    ];

    #[test]
    fn ishell_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", ISHELL_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", ISHELL_KEYS);
        assert_keys_present(super::th::build_map(), "thai", ISHELL_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", ISHELL_KEYS);
    }

    /// Every `code_tools` config key must exist in all four bundled packs.
    const CTOOLS_KEYS: &[&str] = &[
        "help.config.code_tools",
        "msg.setCT.error",
        "msg.setCT.off",
        "msg.setCT.on",
        "msg.setCT.status",
        "msg.showcg.label_code_tools",
    ];

    #[test]
    fn ctools_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", CTOOLS_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", CTOOLS_KEYS);
        assert_keys_present(super::th::build_map(), "thai", CTOOLS_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", CTOOLS_KEYS);
    }

    /// `http` help and QUERY warnings must exist in all four bundled packs.
    const HTTP_KEYS: &[&str] = &[
        "cmd.http.help_example7",
        "cmd.http.help_methods",
        "cmd.http.query_no_body",
        "cmd.http.query_no_content_type",
    ];

    #[test]
    fn http_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", HTTP_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", HTTP_KEYS);
        assert_keys_present(super::th::build_map(), "thai", HTTP_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", HTTP_KEYS);
    }

    /// Every `dir_view` config key must exist in all four bundled language packs.
    const DIR_VIEW_KEYS: &[&str] = &[
        "help.config.dir_view",
        "msg.setDV.status",
        "msg.setDV.on",
        "msg.setDV.off",
        "msg.setDV.error",
        "msg.showcg.label_dir_view",
    ];

    /// Every `views` / `count` key must exist in all four bundled packs.
    const VIEWS_COUNT_KEYS: &[&str] = &[
        "help.views.title",
        "help.views.usage",
        "help.views.size",
        "help.views.sort",
        "help.views.newline",
        "help.views.note",
        "help.views.example1",
        "help.views.example2",
        "cmd.views.usage",
        "cmd.views.invalid_size",
        "cmd.views.invalid_sort",
        "cmd.views.invalid_sort_value",
        "cmd.views.empty",
        "help.count.usage",
        "help.count.example2",
        "misc.count.usage",
        "misc.count.line_usage",
        "misc.count.line_no_input",
        "misc.count.line_bad_flag",
    ];

    #[test]
    fn views_and_count_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", VIEWS_COUNT_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", VIEWS_COUNT_KEYS);
        assert_keys_present(super::th::build_map(), "thai", VIEWS_COUNT_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", VIEWS_COUNT_KEYS);
    }

    /// `views` help/error text must be genuinely translated in every
    /// non-English pack (the modules used to be empty stubs).
    const VIEWS_KEYS: &[&str] = &[
        "help.views.title",
        "help.views.usage",
        "help.views.size",
        "help.views.sort",
        "help.views.newline",
        "help.views.note",
        "help.views.example1",
        "help.views.example2",
        "cmd.views.usage",
        "cmd.views.invalid_size",
        "cmd.views.invalid_sort",
        "cmd.views.invalid_sort_value",
        "cmd.views.empty",
    ];

    #[test]
    fn views_keys_are_translated_outside_english() {
        let en = super::en::build_map();
        assert_translated(super::zh::build_map(), &en, "chinese", VIEWS_KEYS);
        assert_translated(super::th::build_map(), &en, "thai", VIEWS_KEYS);
        assert_translated(super::lo::build_map(), &en, "lao", VIEWS_KEYS);
    }

    /// `trim` help/usage keys.
    const TRIM_KEYS: &[&str] = &[
        "help.trim.usage",
        "help.pipe.example6",
        "misc.trim.usage",
        "misc.trim.empty_pattern",
    ];

    #[test]
    fn trim_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", TRIM_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", TRIM_KEYS);
        assert_keys_present(super::th::build_map(), "thai", TRIM_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", TRIM_KEYS);
    }

    #[test]
    fn trim_keys_are_translated_outside_english() {
        let en = super::en::build_map();
        assert_translated(super::zh::build_map(), &en, "chinese", TRIM_KEYS);
        assert_translated(super::th::build_map(), &en, "thai", TRIM_KEYS);
        assert_translated(super::lo::build_map(), &en, "lao", TRIM_KEYS);
    }

    /// Every `intro_view` config key must exist in all four bundled packs.
    const INTRO_VIEW_KEYS: &[&str] = &[
        "help.config.intro_view",
        "msg.setIV.status",
        "msg.setIV.on",
        "msg.setIV.off",
        "msg.setIV.error",
        "msg.showcg.label_intro_view",
    ];

    #[test]
    fn intro_view_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", INTRO_VIEW_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", INTRO_VIEW_KEYS);
        assert_keys_present(super::th::build_map(), "thai", INTRO_VIEW_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", INTRO_VIEW_KEYS);
    }

    #[test]
    fn dir_view_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", DIR_VIEW_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", DIR_VIEW_KEYS);
        assert_keys_present(super::th::build_map(), "thai", DIR_VIEW_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", DIR_VIEW_KEYS);
    }

    /// Screenshot prefix config keys must exist in all four packs.
    const SNIP_NAME_KEYS: &[&str] = &[
        "help.config.snip_name",
        "msg.setSN.status",
        "msg.setSN.set",
        "msg.setSN.error",
        "msg.showcg.label_snip_name",
    ];

    #[test]
    fn snip_name_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SNIP_NAME_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SNIP_NAME_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SNIP_NAME_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SNIP_NAME_KEYS);
    }

    /// Every `file_view` / `size` config key must exist in all four packs.
    const FILE_VIEW_SIZE_KEYS: &[&str] = &[
        "help.config.file_view",
        "help.config.size",
        "msg.setFV.status",
        "msg.setFV.on",
        "msg.setFV.off",
        "msg.setFV.error",
        "msg.setSZ.status",
        "msg.setSZ.target_status",
        "msg.setSZ.on",
        "msg.setSZ.off",
        "msg.setSZ.error",
        "msg.setSZ.slow_warn",
        "msg.setSZ.usage",
        "msg.showcg.label_file_view",
        "msg.showcg.label_auto_size",
        "msg.showcg.auto_size_value",
    ];

    #[test]
    fn file_view_size_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", FILE_VIEW_SIZE_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", FILE_VIEW_SIZE_KEYS);
        assert_keys_present(super::th::build_map(), "thai", FILE_VIEW_SIZE_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", FILE_VIEW_SIZE_KEYS);
    }

    /// Every `auto_clear_screen` (`cfg acs`) key must exist in all four packs.
    const AUTO_CLEAR_KEYS: &[&str] = &[
        "help.config.auto_clear_screen",
        "msg.setACS.status",
        "msg.setACS.on",
        "msg.setACS.off",
        "msg.setACS.error",
        "msg.showcg.label_auto_clear_screen",
    ];

    #[test]
    fn auto_clear_screen_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", AUTO_CLEAR_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", AUTO_CLEAR_KEYS);
        assert_keys_present(super::th::build_map(), "thai", AUTO_CLEAR_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", AUTO_CLEAR_KEYS);
    }

    /// Every `info` (`cfg info`) key must exist in all four packs.
    const EXEC_INFO_KEYS: &[&str] = &[
        "help.config.info",
        "msg.setInfo.status",
        "msg.setInfo.on",
        "msg.setInfo.off",
        "msg.setInfo.error",
        "msg.showcg.label_exec_info",
    ];

    #[test]
    fn exec_info_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", EXEC_INFO_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", EXEC_INFO_KEYS);
        assert_keys_present(super::th::build_map(), "thai", EXEC_INFO_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", EXEC_INFO_KEYS);
    }

    /// Every `ndb` (database shell) key must exist in all four bundled packs.
    const NDB_KEYS: &[&str] = &[
        "ndb.banner",
        "ndb.bye",
        "ndb.closed_db",
        "ndb.col_columns",
        "ndb.col_constraints",
        "ndb.col_from",
        "ndb.col_kind",
        "ndb.col_property",
        "ndb.col_name",
        "ndb.col_rows",
        "ndb.col_sql",
        "ndb.col_table",
        "ndb.col_to",
        "ndb.col_type",
        "ndb.col_unique",
        "ndb.col_value",
        "ndb.dbal_add",
        "ndb.dbal_add_usage",
        "ndb.dbal_added",
        "ndb.dbal_bad_hint",
        "ndb.dbal_blocked",
        "ndb.dbal_cls",
        "ndb.dbal_cls_usage",
        "ndb.dbal_cleared",
        "ndb.dbal_edit",
        "ndb.dbal_edit_usage",
        "ndb.dbal_exec",
        "ndb.dbal_hint_note",
        "ndb.dbal_hints",
        "ndb.dbal_info",
        "ndb.dbal_info_usage",
        "ndb.dbal_invalid_name",
        "ndb.dbal_list",
        "ndb.dbal_name_rules",
        "ndb.dbal_no_aliases",
        "ndb.dbal_note",
        "ndb.dbal_not_found",
        "ndb.dbal_params",
        "ndb.dbal_single_only",
        "ndb.dbal_removed",
        "ndb.dbal_renamed",
        "ndb.dbal_rm",
        "ndb.dbal_rm_usage",
        "ndb.dbal_rnm",
        "ndb.dbal_rnm_usage",
        "ndb.dbal_run",
        "ndb.dbal_run_usage",
        "ndb.dbal_scope_global",
        "ndb.dbal_scope_local",
        "ndb.dbal_title",
        "ndb.dbal_unknown_sub",
        "ndb.dbal_updated",
        "ndb.columns_count",
        "ndb.cwd_line",
        "ndb.db_files_header",
        "ndb.editor_fail",
        "ndb.er_saved",
        "ndb.er_failed",
        "ndb.er_needs_db",
        "ndb.help_db_clear",
        "ndb.help_db_er",
        "ndb.help_db_exit",
        "ndb.help_db_help",
        "ndb.help_db_indexes",
        "ndb.help_db_info",
        "ndb.help_db_interface",
        "ndb.help_db_more",
        "ndb.help_db_schema",
        "ndb.help_db_sql",
        "ndb.help_db_tablef",
        "ndb.help_db_tables",
        "ndb.help_db_title",
        "ndb.help_db_write",
        "ndb.help_db_edit",
        "ndb.help_db_backup",
        "ndb.help_db_viewf",
        "ndb.help_dbal",
        "ndb.help_limit",
        "ndb.help_note",
        "ndb.help_readonly",
        "ndb.help_root_clear",
        "ndb.help_root_er",
        "ndb.help_connect",
        "ndb.help_root_exit",
        "ndb.help_root_help",
        "ndb.help_root_interface",
        "ndb.help_root_sql",
        "ndb.help_root_title",
        "ndb.help_root_view",
        "ndb.fkeys_title",
        "ndb.hint_help",
        "ndb.hint_next",
        "ndb.indexes_title",
        "ndb.info_file",
        "ndb.info_indexes",
        "ndb.info_pages",
        "ndb.info_page",
        "ndb.info_size",
        "ndb.info_sqlite",
        "ndb.info_tables",
        "ndb.info_title",
        "ndb.info_triggers",
        "ndb.info_views",
        "ndb.interface_usage",
        "ndb.kind_table",
        "ndb.kind_view",
        "ndb.more_empty",
        "ndb.multiline_hint",
        "ndb.no",
        "ndb.no_args",
        "ndb.no_columns",
        "ndb.no_db_files",
        "ndb.no_db_files_hint",
        "ndb.no_indexes",
        "ndb.no_query_yet",
        "ndb.no_tables",
        "ndb.not_a_db",
        "ndb.null",
        "ndb.open_failed",
        "ndb.opened",
        "ndb.pick_db",
        "ndb.pick_prompt",
        "ndb.pick_table",
        "ndb.query_failed",
        "ndb.query_time",
        "ndb.rows_count",
        "ndb.rows_empty",
        "ndb.rows_shown",
        "ndb.rows_truncated",
        "ndb.schema_header",
        "ndb.schema_usage",
        "ndb.showing_table",
        "ndb.sql_blocked",
        "ndb.sql_error",
        "ndb.sql_needs_db",
        "ndb.sql_usage",
        "ndb.start_hint",
        "ndb.table_not_found",
        "ndb.tables_count",
        "ndb.triggers_title",
        "ndb.unknown_cmd",
        "ndb.edit_on",
        "ndb.edit_warn",
        "ndb.edit_failed",
        "ndb.edit_off",
        "ndb.edit_status",
        "ndb.edit_state_on",
        "ndb.edit_state_off",
        "ndb.edit_usage",
        "ndb.write_needs_edit",
        "ndb.write_usage",
        "ndb.write_blocked",
        "ndb.write_confirm",
        "ndb.write_confirm_hint",
        "ndb.write_done",
        "ndb.write_failed",
        "ndb.backup_done",
        "ndb.backup_failed",
        "ndb.yes",
        "help.ndb.db_exit",
        "help.ndb.db_schema",
        "help.ndb.db_write",
        "help.ndb.db_edit",
        "help.ndb.db_er",
        "help.ndb.db_backup",
        "help.ndb.db_tablef",
        "help.ndb.db_tables",
        "help.ndb.db_viewf",
        "help.ndb.dbal",
        "help.ndb.connect",
        "help.ndb.example1",
        "help.ndb.example2",
        "help.ndb.example3",
        "help.ndb.example4",
        "help.ndb.indexes",
        "help.ndb.info",
        "help.ndb.launch",
        "help.ndb.more",
        "help.ndb.readonly",
        "help.ndb.root_exit",
        "help.ndb.root_help",
        "help.ndb.root_interface",
        "help.ndb.root_sql",
        "help.ndb.root_view",
        "help.ndb.title",
    ];

    #[test]
    fn ndb_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", NDB_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", NDB_KEYS);
        assert_keys_present(super::th::build_map(), "thai", NDB_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", NDB_KEYS);
    }

    /// Every `deadlock` key must exist in all four bundled language packs.
    const DEADLOCK_KEYS: &[&str] = &[
        "deadlock.no_args",
        "deadlock.created",
        "deadlock.default_master_hint",
        "deadlock.master_prompt",
        "deadlock.wrong_master",
        "deadlock.too_many_attempts",
        "deadlock.force_change_notice",
        "deadlock.new_master_prompt",
        "deadlock.confirm_master_prompt",
        "deadlock.empty_master",
        "deadlock.default_master_rejected",
        "deadlock.master_mismatch",
        "deadlock.master_changed",
        "deadlock.old_master_prompt",
        "deadlock.wrong_master_once",
        "deadlock.unlocked",
        "deadlock.add_usage",
        "deadlock.invalid_name",
        "deadlock.value_prompt",
        "deadlock.empty_password",
        "deadlock.added",
        "deadlock.updated",
        "deadlock.ls_title",
        "deadlock.ls_empty",
        "deadlock.rmpw_usage",
        "deadlock.removed",
        "deadlock.not_found",
        "deadlock.unknown_cmd",
        "deadlock.hint_help",
        "deadlock.bye",
        "deadlock.editor_fail",
        "deadlock.keychain_registered",
        "deadlock.keychain_unavailable",
        "deadlock.forget_done",
        "deadlock.forget_failed",
        "deadlock.destroy_confirm",
        "deadlock.destroy_cancelled",
        "deadlock.destroyed",
        "deadlock.destroy_failed",
        "deadlock.os_protected",
        "deadlock.os_unprotected",
        "help.deadlock.title",
        "help.deadlock.launch",
        "help.deadlock.ls",
        "help.deadlock.clear",
        "help.deadlock.add",
        "help.deadlock.rmpw",
        "help.deadlock.master",
        "help.deadlock.forget",
        "help.deadlock.destroy",
        "help.deadlock.exit",
        "help.deadlock.note",
        "help.deadlock.example1",
        "help.deadlock.example2",
        "deadlock.vault_missing",
        "deadlock.corrupt_notice",
        "deadlock.corrupt_restore_prompt",
        "deadlock.corrupt_restore_failed",
        "deadlock.corrupt_restored",
        "deadlock.corrupt_recreate_prompt",
        "deadlock.corrupt_cancelled",
        "deadlock.corrupt_aborted",
        "deadlock.corrupt_kept",
        "deadlock.corrupt_recreate_failed",
        "deadlock.corrupt_recreated",
    ];

    #[test]
    fn deadlock_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", DEADLOCK_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", DEADLOCK_KEYS);
        assert_keys_present(super::th::build_map(), "thai", DEADLOCK_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", DEADLOCK_KEYS);
    }

    /// Every `smtp --deadlock` key must exist in all four bundled language packs.
    const SMTP_DEADLOCK_KEYS: &[&str] =
        &["cmd.smtp.help_info_deadlock", "cmd.smtp.password_hidden"];

    #[test]
    fn smtp_deadlock_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SMTP_DEADLOCK_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SMTP_DEADLOCK_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SMTP_DEADLOCK_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SMTP_DEADLOCK_KEYS);
    }

    /// Every `serve --share` key must exist in all four bundled language packs.
    const SHARE_KEYS: &[&str] = &[
        "cmd.serve.help_share",
        "cmd.serve.help_qr",
        "cmd.serve.help_no_qr",
        "cmd.serve.example_share",
        "cmd.serve.share_checking",
        "cmd.serve.share_online",
        "cmd.serve.share_offline",
        "cmd.serve.share_lan_title",
        "cmd.serve.share_path_title",
        "cmd.serve.share_no_lan",
        "cmd.serve.share_bound_loopback",
        "cmd.serve.share_not_private",
        "cmd.serve.share_not_private_hint",
        "cmd.serve.share_qr_fail",
    ];

    #[test]
    fn share_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SHARE_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SHARE_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SHARE_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SHARE_KEYS);
    }

    /// Every `serve files --lock` key must exist in all four bundled language packs.
    const LOCK_KEYS: &[&str] = &["cmd.serve.help_lock", "cmd.serve.lock_on"];

    #[test]
    fn lock_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", LOCK_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", LOCK_KEYS);
        assert_keys_present(super::th::build_map(), "thai", LOCK_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", LOCK_KEYS);
    }

    /// Every `serve chess` key must exist in all four bundled language packs.
    const SERVE_CHESS_KEYS: &[&str] = &[
        "cmd.serve.chess_no_auth",
        "cmd.serve.chess_serving",
        "cmd.serve.chess_title",
        "cmd.serve.chess_usage",
        "cmd.serve.example_chess_default",
        "cmd.serve.example_chess_port",
    ];

    #[test]
    fn serve_chess_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_CHESS_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_CHESS_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_CHESS_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_CHESS_KEYS);
    }

    /// Every `serve git` / `serve arc` key must exist in all four bundled
    /// language packs, so their help screens never leak raw key names.
    const SERVE_GIT_ARC_KEYS: &[&str] = &[
        "cmd.serve.git_serving",
        "cmd.serve.git_title",
        "cmd.serve.git_usage",
        "cmd.serve.git_help_port",
        "cmd.serve.git_help_bind",
        "cmd.serve.git_example",
        "cmd.serve.git_no_repo",
        "cmd.serve.git_no_git",
        "cmd.serve.git_local_warning",
        "cmd.serve.arc_serving",
        "cmd.serve.arc_title",
        "cmd.serve.arc_usage",
        "cmd.serve.arc_help_port",
        "cmd.serve.arc_help_bind",
        "cmd.serve.arc_example",
        "cmd.serve.arc_no_dir",
        "cmd.serve.arc_local_warning",
    ];

    #[test]
    fn serve_git_arc_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_GIT_ARC_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_GIT_ARC_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_GIT_ARC_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_GIT_ARC_KEYS);
    }

    /// `serve mdview` help and its `serve` / `showcg` rows must exist in all
    /// four bundled language packs.
    const SERVE_MDVIEW_KEYS: &[&str] = &[
        "cmd.serve.services_row_mdview",
        "cmd.serve.mdview_title",
        "cmd.serve.mdview_usage",
        "cmd.serve.mdview_help_port",
        "cmd.serve.mdview_help_bind",
        "cmd.serve.mdview_example",
        "cmd.serve.mdview_serving",
        "cmd.serve.mdview_no_dir",
        "cmd.serve.mdview_local_warning",
        "msg.showcg.label_serve_mdview",
    ];

    #[test]
    fn serve_mdview_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_MDVIEW_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_MDVIEW_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_MDVIEW_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_MDVIEW_KEYS);
    }

    /// `serve ral` and `serve ran` rows, help and `showcg` labels must exist in
    /// every bundled language pack.
    const SERVE_RAL_RAN_KEYS: &[&str] = &[
        "cmd.serve.services_row_ral",
        "cmd.serve.services_row_ran",
        "cmd.serve.ral_title",
        "cmd.serve.ral_usage",
        "cmd.serve.ral_help_port",
        "cmd.serve.ral_help_bind",
        "cmd.serve.ral_example",
        "cmd.serve.ral_serving",
        "cmd.serve.ral_local_warning",
        "cmd.serve.ral_read_only_warning",
        "cmd.serve.ran_title",
        "cmd.serve.ran_usage",
        "cmd.serve.ran_help_port",
        "cmd.serve.ran_help_bind",
        "cmd.serve.ran_help_allow_run",
        "cmd.serve.ran_example",
        "cmd.serve.ran_example_run",
        "cmd.serve.ran_run_enabled",
        "cmd.serve.ran_run_loopback",
        "cmd.serve.ran_serving",
        "cmd.serve.ran_local_warning",
        "msg.showcg.label_serve_ral",
        "msg.showcg.label_serve_ran",
    ];

    #[test]
    fn serve_ral_ran_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_RAL_RAN_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_RAL_RAN_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_RAL_RAN_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_RAL_RAN_KEYS);
    }

    /// `serve mycom` help and its `serve` / `showcg` rows must exist in all
    /// four bundled language packs.
    const SERVE_MYCOM_KEYS: &[&str] = &[
        "cmd.serve.services_row_mycom",
        "cmd.serve.mycom_title",
        "cmd.serve.mycom_usage",
        "cmd.serve.mycom_help_port",
        "cmd.serve.mycom_help_bind",
        "cmd.serve.mycom_example",
        "cmd.serve.mycom_serving",
        "cmd.serve.mycom_local_warning",
        "cmd.serve.mycom_help_allow_edit",
        "cmd.serve.mycom_help_all",
        "cmd.serve.mycom_edit_disabled",
        "cmd.serve.mycom_edit_needs_admin",
        "cmd.serve.mycom_bad_level",
        "cmd.serve.mycom_unknown_action",
        "cmd.serve.mycom_path_entry_required",
        "cmd.serve.mycom_path_entry_invalid",
        "cmd.serve.mycom_path_index_required",
        "cmd.serve.mycom_startup_name_required",
        "cmd.serve.mycom_startup_command_invalid",
        "msg.showcg.label_serve_mycom",
    ];

    #[test]
    fn serve_mycom_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_MYCOM_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_MYCOM_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_MYCOM_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_MYCOM_KEYS);
    }

    /// `serve calmath` help, its error messages and its `serve` / `showcg`
    /// rows must exist in all four bundled language packs.
    const SERVE_CALMATH_KEYS: &[&str] = &[
        "cmd.serve.services_row_calmath",
        "cmd.serve.calmath_title",
        "cmd.serve.calmath_usage",
        "cmd.serve.calmath_help_port",
        "cmd.serve.calmath_help_bind",
        "cmd.serve.calmath_example",
        "cmd.serve.calmath_serving",
        "cmd.serve.calmath_empty_expression",
        "cmd.serve.calmath_expression_too_long",
        "cmd.serve.calmath_unknown_mode",
        "msg.showcg.label_serve_calmath",
    ];

    #[test]
    fn serve_calmath_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_CALMATH_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_CALMATH_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_CALMATH_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_CALMATH_KEYS);
    }

    /// `serve igcare` help, its error messages and its `serve` / `showcg`
    /// rows must exist in all four bundled language packs.
    const SERVE_IGCARE_KEYS: &[&str] = &[
        "cmd.serve.services_row_igcare",
        "cmd.serve.igcare_title",
        "cmd.serve.igcare_usage",
        "cmd.serve.igcare_help_port",
        "cmd.serve.igcare_help_bind",
        "cmd.serve.igcare_help_allow_edit",
        "cmd.serve.igcare_example",
        "cmd.serve.igcare_serving",
        "cmd.serve.igcare_loopback_warning",
        "cmd.serve.igcare_edit_disabled",
        "cmd.serve.igcare_unknown_store",
        "cmd.serve.igcare_unknown_list",
        "cmd.serve.igcare_unknown_action",
        "cmd.serve.igcare_value_required",
        "cmd.serve.igcare_value_invalid",
        "cmd.serve.igcare_no_local_config",
        "cmd.serve.igcare_import_empty",
        "cmd.serve.igcare_import_too_large",
        "cmd.serve.igcare_import_failed",
        "msg.showcg.label_serve_igcare",
    ];

    #[test]
    fn serve_igcare_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_IGCARE_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_IGCARE_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_IGCARE_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_IGCARE_KEYS);
    }

    /// `serve deadlock` help, its refusals and its `serve` / `showcg` rows
    /// must exist in all four bundled language packs.
    const SERVE_DEADLOCK_KEYS: &[&str] = &[
        "cmd.serve.services_row_deadlock",
        "cmd.serve.deadlock_title",
        "cmd.serve.deadlock_usage",
        "cmd.serve.deadlock_help_port",
        "cmd.serve.deadlock_help_bind",
        "cmd.serve.deadlock_example",
        "cmd.serve.deadlock_serving",
        "cmd.serve.deadlock_loopback_only",
        "cmd.serve.deadlock_master_required",
        "cmd.serve.deadlock_wrong_master",
        "cmd.serve.deadlock_no_vault",
        "cmd.serve.deadlock_vault_error",
        "cmd.serve.deadlock_name_required",
        "cmd.serve.deadlock_name_invalid",
        "cmd.serve.deadlock_password_required",
        "cmd.serve.deadlock_password_invalid",
        "cmd.serve.deadlock_secret_missing",
        "msg.showcg.label_serve_deadlock",
    ];

    #[test]
    fn serve_deadlock_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_DEADLOCK_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_DEADLOCK_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_DEADLOCK_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_DEADLOCK_KEYS);
    }

    /// `serve tutorial` help, its workspace warning and its `serve` / `showcg`
    /// rows must exist in all four bundled language packs.
    const SERVE_TUTORIAL_KEYS: &[&str] = &[
        "cmd.serve.services_row_tutorial",
        "cmd.serve.tutorial_title",
        "cmd.serve.tutorial_usage",
        "cmd.serve.tutorial_help_port",
        "cmd.serve.tutorial_help_bind",
        "cmd.serve.tutorial_help_full",
        "cmd.serve.tutorial_example",
        "cmd.serve.tutorial_example_full",
        "cmd.serve.tutorial_serving",
        "cmd.serve.tutorial_workspace_error",
        "cmd.serve.tutorial_full_on",
        "cmd.serve.tutorial_full_loopback",
        "cmd.serve.tutorial_full_off",
        "cmd.serve.tutorial_unknown_lesson",
        "cmd.serve.tutorial_line_required",
        "cmd.serve.tutorial_line_too_long",
        "cmd.serve.tutorial_no_lesson",
        "cmd.serve.tutorial_lesson_done",
        "cmd.serve.tutorial_blocked",
        "cmd.serve.tutorial_terminal_only",
        "cmd.serve.tutorial_timeout",
        "cmd.serve.tutorial_no_output",
        "cmd.serve.tutorial_reset_failed",
        "cmd.serve.tutorial_no_dir",
        "cmd.serve.tutorial_outside",
        "cmd.serve.tutorial_skipped",
        "cmd.serve.tutorial_shell_failed",
        "cmd.serve.tutorial_shell_gone",
        "cmd.serve.tutorial_shell_gone_err",
        "cmd.serve.tutorial_shell_confused",
        "cmd.serve.tutorial_shell_kept",
        "msg.showcg.label_serve_tutorial",
    ];

    #[test]
    fn serve_tutorial_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_TUTORIAL_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_TUTORIAL_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_TUTORIAL_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_TUTORIAL_KEYS);
    }

    /// `serve network` help, every refusal it can answer with and its
    /// `serve` / `showcg` rows must exist in all four bundled language packs.
    const SERVE_NETWORK_KEYS: &[&str] = &[
        "cmd.serve.services_row_network",
        "cmd.serve.network_title",
        "cmd.serve.network_usage",
        "cmd.serve.network_help_port",
        "cmd.serve.network_help_bind",
        "cmd.serve.network_example",
        "cmd.serve.network_serving",
        "cmd.serve.network_invalid_payload",
        "cmd.serve.network_bad_method",
        "cmd.serve.network_url_required",
        "cmd.serve.network_url_too_long",
        "cmd.serve.network_url_scheme",
        "cmd.serve.network_body_too_large",
        "cmd.serve.network_headers_invalid",
        "cmd.serve.network_token_required",
        "cmd.serve.network_user_required",
        "cmd.serve.network_request_failed",
        "cmd.serve.network_host_required",
        "cmd.serve.network_bad_record",
        "cmd.serve.network_bad_ports",
        "cmd.serve.network_too_many_ports",
        "cmd.serve.network_resolve_failed",
        "cmd.serve.network_local_only",
        "cmd.serve.network_local_off",
        "cmd.serve.network_target_required",
        "cmd.serve.network_bad_target",
        "cmd.serve.network_path_required",
        "cmd.serve.network_path_is_dir",
        "cmd.serve.network_file_required",
        "cmd.serve.network_file_missing",
        "cmd.serve.network_write_failed",
        "cmd.serve.network_transfer_failed",
        "cmd.serve.network_transfer_status",
        "cmd.serve.network_smtp_server",
        "cmd.serve.network_smtp_user",
        "cmd.serve.network_smtp_to",
        "cmd.serve.network_smtp_subject",
        "cmd.serve.network_smtp_failed",
        "cmd.serve.network_tool_unknown",
        "cmd.serve.network_tool_args",
        "cmd.serve.network_tool_target",
        "cmd.serve.network_tool_missing",
        "cmd.serve.network_tool_failed",
        "msg.showcg.label_serve_network",
    ];

    #[test]
    fn serve_network_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_NETWORK_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_NETWORK_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_NETWORK_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_NETWORK_KEYS);
    }

    /// Every `serve config` / `config serve` key must exist in all four
    /// bundled language packs.
    const SERVE_CONFIG_KEYS: &[&str] = &[
        "help.config.serve",
        "cmd.config.serve.title",
        "cmd.config.serve.status",
        "cmd.config.serve.usage",
        "cmd.config.serve.example_show",
        "cmd.config.serve.example_show_one",
        "cmd.config.serve.example_set",
        "cmd.config.serve.saved",
        "cmd.config.serve.invalid_service",
        "cmd.config.serve.invalid_port",
        "cmd.config.serve.empty_bind",
        "cmd.config.serve.unknown_option",
        "cmd.serve.current_defaults",
        "msg.showcg.label_serve_files",
        "msg.showcg.label_serve_http",
        "msg.showcg.label_serve_chess",
        "msg.showcg.label_serve_git",
        "msg.showcg.label_serve_arc",
        "msg.showcg.label_serve_theme",
        "msg.showcg.label_serve_ndb",
        "msg.showcg.label_serve_backup",
        "msg.showcg.label_serve_fake",
        "msg.showcg.label_serve_config",
        "cmd.serve.services_title",
        "cmd.serve.services_usage",
        "cmd.serve.services_header",
        "cmd.serve.services_row_files",
        "cmd.serve.services_row_http",
        "cmd.serve.services_row_chess",
        "cmd.serve.services_row_config",
        "cmd.serve.services_row_fake",
        "cmd.serve.services_example_fake",
        "cmd.serve.fake_title",
        "cmd.serve.fake_usage",
        "cmd.serve.fake_help_port",
        "cmd.serve.fake_help_bind",
        "cmd.serve.fake_example",
        "cmd.serve.fake_serving",
        "cmd.serve.fake_local_warning",
        "cmd.serve.config_title",
        "cmd.serve.config_usage",
        "cmd.serve.config_help_port",
        "cmd.serve.config_help_bind",
        "cmd.serve.config_example",
        "cmd.serve.config_serving",
        "cmd.serve.config_local_warning",
        "cmd.serve.services_row_backup",
        "cmd.serve.services_example_backup",
        "cmd.serve.backup_title",
        "cmd.serve.backup_usage",
        "cmd.serve.backup_help_port",
        "cmd.serve.backup_help_bind",
        "cmd.serve.backup_example",
        "cmd.serve.backup_serving",
        "cmd.serve.backup_local_warning",
        "cmd.serve.backup_no_dir",
        "cmd.serve.services_example_files",
        "cmd.serve.services_example_http",
        "cmd.serve.services_example_network",
        "cmd.serve.services_example_calmath",
        "cmd.serve.services_example_ndb",
    ];

    #[test]
    fn serve_config_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_CONFIG_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_CONFIG_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_CONFIG_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_CONFIG_KEYS);
    }

    /// Keys used by the `init all` removal and the optional `tl dir` path.
    const SHELL_UPDATE_KEYS: &[&str] = &[
        "cmd.config.init.all_removed",
        "cmd.config.deinit.flags_removed",
        "cmd.config.local.init_all_removed",
        "cmd.tl.dir_usage",
        "cmd.tl.help_dir",
        "cmd.tl.dir_not_found",
    ];

    #[test]
    fn shell_update_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SHELL_UPDATE_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SHELL_UPDATE_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SHELL_UPDATE_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SHELL_UPDATE_KEYS);
    }

    /// Every `nsheet` (sheet viewer) key must exist in all four bundled packs.
    const NSHEET_KEYS: &[&str] = &[
        "cmd.nsheet.usage_title",
        "cmd.nsheet.help_open",
        "cmd.nsheet.help_view",
        "cmd.nsheet.options_title",
        "cmd.nsheet.help_delimiter",
        "cmd.nsheet.help_header",
        "cmd.nsheet.help_limit",
        "cmd.nsheet.help_sort",
        "cmd.nsheet.help_filter",
        "cmd.nsheet.help_export",
        "cmd.nsheet.help_output",
        "cmd.nsheet.help_help",
        "cmd.nsheet.examples_title",
        "cmd.nsheet.example_open",
        "cmd.nsheet.example_view",
        "cmd.nsheet.example_filter",
        "cmd.nsheet.example_export",
        "cmd.nsheet.missing_file",
        "cmd.nsheet.file_not_found",
        "cmd.nsheet.load_fail",
        "cmd.nsheet.empty_sheet",
        "cmd.nsheet.no_rows",
        "cmd.nsheet.unknown_option",
        "cmd.nsheet.unknown_column",
        "cmd.nsheet.invalid_limit",
        "cmd.nsheet.invalid_delimiter",
        "cmd.nsheet.invalid_export",
        "cmd.nsheet.delimiter_usage",
        "cmd.nsheet.limit_usage",
        "cmd.nsheet.sort_usage",
        "cmd.nsheet.filter_usage",
        "cmd.nsheet.export_usage",
        "cmd.nsheet.output_usage",
        "cmd.nsheet.filter_fail",
        "cmd.nsheet.export_fail",
        "cmd.nsheet.exported",
        "cmd.nsheet.rows_shown",
        "cmd.nsheet.rows_truncated",
        "cmd.nsheet.tui_hint",
        "cmd.nsheet.tui_search_prompt",
        "cmd.nsheet.tui_sort_prompt",
        "cmd.nsheet.tui_filter_prompt",
        "cmd.nsheet.tui_export_prompt",
        "cmd.nsheet.tui_cell_title",
        "cmd.nsheet.tui_popup_hint",
        "cmd.nsheet.tui_no_matches",
        "cmd.nsheet.tui_large",
        "help.nsheet.title",
        "help.nsheet.open",
        "help.nsheet.view",
        "help.nsheet.sort",
        "help.nsheet.filter",
        "help.nsheet.export",
        "help.nsheet.tui",
        "help.nsheet.example1",
        "help.nsheet.example2",
        "help.nsheet.example3",
    ];

    #[test]
    fn nsheet_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", NSHEET_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", NSHEET_KEYS);
        assert_keys_present(super::th::build_map(), "thai", NSHEET_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", NSHEET_KEYS);
    }

    /// Every `nssh` (SSH profiles/shell/scan) key must exist in all four packs.
    const NSSH_KEYS: &[&str] = &[
        "cmd.nssh.usage_title",
        "cmd.nssh.help_add",
        "cmd.nssh.help_ssh",
        "cmd.nssh.help_cp",
        "cmd.nssh.help_scan",
        "cmd.nssh.help_manage",
        "cmd.nssh.help_keygen",
        "cmd.nssh.help_help",
        "cmd.nssh.options_title",
        "cmd.nssh.help_host",
        "cmd.nssh.help_user",
        "cmd.nssh.help_port",
        "cmd.nssh.help_key",
        "cmd.nssh.help_pass_env",
        "cmd.nssh.pass_env_not_in_vault",
        "cmd.nssh.help_cmd",
        "cmd.nssh.help_trust",
        "cmd.nssh.help_ask_pass",
        "cmd.nssh.help_timeout",
        "cmd.nssh.help_top",
        "cmd.nssh.help_scan_ports",
        "cmd.nssh.help_yes",
        "cmd.nssh.examples_title",
        "cmd.nssh.example_add",
        "cmd.nssh.example_ssh",
        "cmd.nssh.example_cp",
        "cmd.nssh.example_scan",
        "cmd.nssh.missing_host",
        "cmd.nssh.missing_user",
        "cmd.nssh.missing_port",
        "cmd.nssh.missing_key",
        "cmd.nssh.missing_pass_env",
        "cmd.nssh.missing_cmd",
        "cmd.nssh.missing_timeout",
        "cmd.nssh.missing_ports",
        "cmd.nssh.missing_top",
        "cmd.nssh.invalid_port",
        "cmd.nssh.invalid_timeout",
        "cmd.nssh.invalid_top",
        "cmd.nssh.invalid_name",
        "cmd.nssh.unknown_option",
        "cmd.nssh.add_usage",
        "cmd.nssh.profile_exists",
        "cmd.nssh.profile_saved",
        "cmd.nssh.profile_not_found",
        "cmd.nssh.key_not_found",
        "cmd.nssh.pass_env_missing",
        "cmd.nssh.pass_env_registered",
        "cmd.nssh.pass_env_pending",
        "cmd.nssh.pass_env_from_vault",
        "cmd.nssh.master_unlock_failed",
        "cmd.nssh.ls_empty",
        "cmd.nssh.ls_title",
        "cmd.nssh.info_title",
        "cmd.nssh.info_usage",
        "cmd.nssh.info_host",
        "cmd.nssh.info_user",
        "cmd.nssh.info_port",
        "cmd.nssh.info_key",
        "cmd.nssh.info_pass",
        "cmd.nssh.rm_usage",
        "cmd.nssh.rm_confirm",
        "cmd.nssh.rm_deleted",
        "cmd.nssh.rm_cancelled",
        "cmd.nssh.edit_usage",
        "cmd.nssh.edit_saved",
        "cmd.nssh.pick_profile",
        "cmd.nssh.ask_pass",
        "cmd.nssh.pass_env_unset",
        "cmd.nssh.ssh_connecting",
        "cmd.nssh.cmd_exit",
        "cmd.nssh.cp_usage",
        "cmd.nssh.cp_no_remote",
        "cmd.nssh.cp_two_sides",
        "cmd.nssh.cp_local_missing",
        "cmd.nssh.cp_read_fail",
        "cmd.nssh.cp_too_large",
        "cmd.nssh.cp_uploading",
        "cmd.nssh.cp_downloading",
        "cmd.nssh.cp_done",
        "cmd.nssh.scan_usage",
        "cmd.nssh.scan_start",
        "cmd.nssh.scan_title",
        "cmd.nssh.scan_none",
        "cmd.nssh.scan_done",
        "cmd.nssh.keygen_missing",
        "cmd.nssh.keygen_exit",
        "cmd.nssh.shell_hint",
        "cmd.nssh.shell_back",
        "cmd.nssh.shell_forced",
        "cmd.nssh.password_prompt",
        "cmd.nssh.password_incorrect",
        "cmd.nssh.auth_failed",
        "help.nssh.title",
        "help.nssh.add",
        "help.nssh.ssh",
        "help.nssh.cp",
        "help.nssh.scan",
        "help.nssh.manage",
        "help.nssh.keygen",
        "help.nssh.example1",
        "help.nssh.example2",
        "help.nssh.example3",
    ];

    #[test]
    fn nssh_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", NSSH_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", NSSH_KEYS);
        assert_keys_present(super::th::build_map(), "thai", NSSH_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", NSSH_KEYS);
    }

    /// Every `nms` (NTC Music media scan) key must exist in all four bundled
    /// packs.
    const NMS_KEYS: &[&str] = &[
        "cmd.nms.usage_title",
        "cmd.nms.help_scan",
        "cmd.nms.help_help",
        "cmd.nms.options_title",
        "cmd.nms.help_depth",
        "cmd.nms.help_size",
        "cmd.nms.help_long",
        "cmd.nms.help_care",
        "cmd.nms.examples_title",
        "cmd.nms.example_scan",
        "cmd.nms.example_long",
        "cmd.nms.unknown_sub",
        "cmd.nms.unknown_option",
        "cmd.nms.depth_usage",
        "cmd.nms.invalid_depth",
        "cmd.nms.long_usage",
        "cmd.nms.invalid_long",
        "cmd.nms.long_none",
        "cmd.nms.no_files",
        "cmd.nms.list_title",
        "cmd.nms.total_files",
        "cmd.nms.total_files_size",
        "help.nms.title",
        "help.nms.scan",
        "help.nms.long",
        "help.nms.example3",
        "help.nms.example4",
    ];

    #[test]
    fn nms_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", NMS_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", NMS_KEYS);
        assert_keys_present(super::th::build_map(), "thai", NMS_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", NMS_KEYS);
    }

    /// Every `ral hintn` / inline-values / named-list key must exist in all
    /// four bundled language packs.
    const RAL_HINTN_KEYS: &[&str] = &[
        "alias.ral.hintn_cmd",
        "alias.ral.usage_hintn",
        "alias.ral.usage_hintn_add",
        "alias.ral.usage_hintn_rm",
        "alias.ral.usage_hintn_rnm",
        "alias.ral.usage_hintn_info",
        "alias.ral.hintn_added",
        "alias.ral.hintn_removed",
        "alias.ral.hintn_not_found",
        "alias.ral.hintn_renamed",
        "alias.ral.hintn_empty",
        "alias.ral.hintn_referenced",
        "alias.ral.hintn_info_title",
        "alias.ral.hintn_info_name",
        "alias.ral.hintn_info_values",
        "alias.ral.hintn_info_used_by",
        "alias.ral.hintn_value_count",
        "alias.ral.unknown_hint_list",
        "alias.ral.hintn_create_hint",
        "alias.ral.example_hint_values",
        "alias.ral.example_hintn",
        "help.ral.hintn",
        "help.ral.example6",
    ];

    #[test]
    fn ral_hintn_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", RAL_HINTN_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", RAL_HINTN_KEYS);
        assert_keys_present(super::th::build_map(), "thai", RAL_HINTN_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", RAL_HINTN_KEYS);
    }

    /// Every local/global scope key (the `[global]` / `[local]` listings, the
    /// `-g/--global` hints and the local "cared" lists) must exist in all four
    /// bundled language packs.
    const LOCAL_SCOPE_KEYS: &[&str] = &[
        "alias.ral.section_global",
        "alias.ral.section_local",
        "alias.ral.none",
        "alias.ral.no_local",
        "alias.ral.shadowed",
        "alias.ral.shadowed_global",
        "alias.ral.global_active_again",
        "alias.ral.global_only_hint",
        "alias.ral.local_priority_note",
        "alias.ral.scope_local",
        "alias.ral.scope_global",
        "alias.ral.cls_target",
        "cmd.igcared.section_global",
        "cmd.igcared.section_local",
        "cmd.igcared.cared_dirs",
        "cmd.igcared.cared_exts",
        "cmd.igcared.cared_files",
        "cmd.igcared.none",
        "cmd.igcared.no_local",
        "cmd.igcared.scope_help",
        "cmd.ignore.scope_local",
        "cmd.ignore.scope_global",
        "cmd.ignore.scope_help",
        "cmd.ignore.scope_target",
        "cmd.care.scope_help",
        "cmd.config.local.init_all_removed",
        "cmd.config.local.precedence_hint",
        "igcare_export.cared_dirs",
        "igcare_export.cared_extensions",
        "igcare_export.cared_files",
    ];

    #[test]
    fn local_scope_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", LOCAL_SCOPE_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", LOCAL_SCOPE_KEYS);
        assert_keys_present(super::th::build_map(), "thai", LOCAL_SCOPE_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", LOCAL_SCOPE_KEYS);
    }

    /// Every `config env` / `config rmenv` / `showenv` key must exist in all
    /// four bundled language packs.
    const ENV_KEYS: &[&str] = &[
        "cmd.config.env.title",
        "cmd.config.env.store_local",
        "cmd.config.env.store_global",
        "cmd.config.env.store_session",
        "cmd.config.env.store_os",
        "cmd.config.env.store_process",
        "cmd.config.env.empty",
        "cmd.config.env.list_hint",
        "cmd.config.env.get",
        "cmd.config.env.not_set",
        "cmd.config.env.protected",
        "cmd.config.env.invalid_name",
        "cmd.config.env.os_fail",
        "cmd.config.env.set_os",
        "cmd.config.env.os_wiring",
        "cmd.config.env.set",
        "cmd.config.env.no_local",
        "cmd.config.env.remove_missing",
        "cmd.config.env.removed",
        "cmd.config.env.flag_conflict",
        "cmd.config.env.rm_usage",
        "help.config.env",
        "help.config.env_os",
        "help.config.rmenv",
        "misc.show_env.ntc_header",
        "misc.show_env.ntc_empty",
        "misc.show_env.ntc_local",
        "misc.show_env.ntc_global",
        "misc.show_env.ntc_session",
        "misc.show_env.os_header",
        "misc.show_env.os_more",
        "misc.show_env.os_masked",
    ];

    #[test]
    fn env_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", ENV_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", ENV_KEYS);
        assert_keys_present(super::th::build_map(), "thai", ENV_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", ENV_KEYS);
    }

    /// Every `scan files` / `scan dir` key must exist in all four bundled
    /// language packs.
    const SCAN_FILES_KEYS: &[&str] = &[
        "cmd.scan.files_usage",
        "cmd.scan.dir_usage",
        "cmd.scan.help_files",
        "cmd.scan.help_dir",
        "cmd.scan.no_dirs",
        "cmd.scan.total_dirs",
        "cmd.scan.total_dirs_size",
        "help.scan.files",
        "help.scan.dir",
        "help.scan.example6",
        "help.scan.example7",
    ];

    #[test]
    fn scan_files_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SCAN_FILES_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SCAN_FILES_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SCAN_FILES_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SCAN_FILES_KEYS);
    }

    /// Every top-level CLI help/error key must exist in all four bundled packs.
    const CLI_NEW_KEYS: &[&str] = &[
        "cli.new.usage_header",
        "cli.new.usage_shell",
        "cli.new.usage_cmd",
        "cli.new.usage_command",
        "cli.command.missing",
        "cli.command.unexpected",
        "cli.new.usage_new",
        "cli.new.usage_upgrade",
        "cli.new.usage_version",
        "cli.new.usage_help",
        "cli.new.examples_header",
        "cli.new.ex_help",
        "cli.new.ex_version",
        "cli.new.ex_alias",
        "cli.new.ex_new",
        "cli.new.ex_new_cmd",
        "cli.new.ex_command",
        "cli.new.opened",
        "cli.new.no_terminal",
        "cli.new.unsupported",
    ];

    #[test]
    fn cli_new_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", CLI_NEW_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", CLI_NEW_KEYS);
        assert_keys_present(super::th::build_map(), "thai", CLI_NEW_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", CLI_NEW_KEYS);
    }

    /// Every `fake` command / help key must exist in all four bundled packs.
    const FAKE_KEYS: &[&str] = &[
        "cmd.fake.usage_title",
        "cmd.fake.usage_gen",
        "cmd.fake.usage_types",
        "cmd.fake.usage_locales",
        "cmd.fake.usage_group",
        "cmd.fake.usage_help",
        "cmd.fake.options_title",
        "cmd.fake.opt_count",
        "cmd.fake.opt_format",
        "cmd.fake.opt_seed",
        "cmd.fake.opt_output",
        "cmd.fake.opt_group",
        "cmd.fake.opt_locale",
        "cmd.fake.opt_unique",
        "cmd.fake.examples_header",
        "cmd.fake.example1",
        "cmd.fake.example2",
        "cmd.fake.example3",
        "cmd.fake.example4",
        "cmd.fake.unknown_sub",
        "cmd.fake.gen.wrote",
        "cmd.fake.gen.unknown_ext",
        "cmd.fake.gen.xlsx_needs_output",
        "cmd.fake.gen.count_usage",
        "cmd.fake.gen.bad_count",
        "cmd.fake.gen.format_usage",
        "cmd.fake.gen.bad_format",
        "cmd.fake.gen.seed_usage",
        "cmd.fake.gen.bad_seed",
        "cmd.fake.gen.output_usage",
        "cmd.fake.gen.group_usage",
        "cmd.fake.gen.unknown_flag",
        "cmd.fake.gen.group_and_types",
        "cmd.fake.gen.need_input",
        "cmd.fake.gen.unknown_type",
        "cmd.fake.gen.unique_with_group",
        "cmd.fake.gen.unique_unknown_col",
        "cmd.fake.gen.unique_exhausted",
        "cmd.fake.gen.locale_usage",
        "cmd.fake.gen.bad_locale",
        "cmd.fake.gen.ref_cycle",
        "cmd.fake.gen.ref_unknown_col",
        "cmd.fake.types.title",
        "cmd.fake.types.none",
        "cmd.fake.types.matches",
        "cmd.fake.locales.title",
        "cmd.fake.locales.note",
        "cmd.fake.group.usage_title",
        "cmd.fake.group.help_add",
        "cmd.fake.group.help_edit",
        "cmd.fake.group.help_rm",
        "cmd.fake.group.help_rnm",
        "cmd.fake.group.help_ls",
        "cmd.fake.group.help_info",
        "cmd.fake.group.help_clear",
        "cmd.fake.group.help_export",
        "cmd.fake.group.help_import",
        "cmd.fake.group.example1",
        "cmd.fake.group.example2",
        "cmd.fake.group.unknown_sub",
        "cmd.fake.group.no_columns",
        "cmd.fake.group.bad_column",
        "cmd.fake.group.unknown_type",
        "cmd.fake.group.add_usage",
        "cmd.fake.group.bad_name",
        "cmd.fake.group.not_found",
        "cmd.fake.group.exists",
        "cmd.fake.group.scope_local",
        "cmd.fake.group.scope_global",
        "cmd.fake.group.added",
        "cmd.fake.group.updated",
        "cmd.fake.group.rm_usage",
        "cmd.fake.group.removed",
        "cmd.fake.group.rnm_usage",
        "cmd.fake.group.renamed",
        "cmd.fake.group.ls_empty",
        "cmd.fake.group.ls_none",
        "cmd.fake.group.info_usage",
        "cmd.fake.group.info_title",
        "cmd.fake.group.info_count",
        "cmd.fake.group.clear_empty",
        "cmd.fake.group.clear_prompt",
        "cmd.fake.group.clear_cancelled",
        "cmd.fake.group.cleared",
        "cmd.fake.group.bad_ref",
        "cmd.fake.group.ref_col_missing",
        "cmd.fake.group.export_usage",
        "cmd.fake.group.import_usage",
        "cmd.fake.group.exported",
        "cmd.fake.group.import_ok",
        "cmd.fake.group.import_exists",
        "cmd.fake.group.import_bad_file",
        "help.fake.title",
        "help.fake.gen",
        "help.fake.gen_options",
        "help.fake.gen_group",
        "help.fake.types",
        "help.fake.types_search",
        "help.fake.locales",
        "help.fake.group_add",
        "help.fake.group_edit",
        "help.fake.group_rm",
        "help.fake.group_rnm",
        "help.fake.group_ls",
        "help.fake.group_info",
        "help.fake.group_clear",
        "help.fake.group_export",
        "help.fake.group_import",
        "help.fake.group_ref",
        "help.fake.help",
        "help.fake.example1",
        "help.fake.example2",
        "help.fake.example3",
        "help.fake.example4",
    ];

    #[test]
    fn fake_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", FAKE_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", FAKE_KEYS);
        assert_keys_present(super::th::build_map(), "thai", FAKE_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", FAKE_KEYS);
    }

    /// Every `init`/`deinit` OpenCode scaffold key must exist in all four packs.
    const OPENCODE_INIT_KEYS: &[&str] = &[
        "cmd.config.init.usage",
        "cmd.config.init.opencode_ready",
        "cmd.config.deinit.usage",
        "cmd.config.deinit.opencode_not_found",
        "help.init.usage",
    ];

    #[test]
    fn opencode_init_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", OPENCODE_INIT_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", OPENCODE_INIT_KEYS);
        assert_keys_present(super::th::build_map(), "thai", OPENCODE_INIT_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", OPENCODE_INIT_KEYS);
    }

    /// `init project` scaffold messages and its usage/help rows.
    const INIT_PROJECT_KEYS: &[&str] = &[
        "cmd.config.init.project.usage",
        "cmd.config.init.project.creating",
        "cmd.config.init.project.invalid_name",
        "cmd.config.init.project.done",
        "cmd.config.init.project.git_created",
        "cmd.config.init.project.git_exists",
        "cmd.config.init.project.git_missing",
        "cmd.config.init.project.venv_prompt",
        "cmd.config.init.project.venv_created",
        "cmd.config.init.project.venv_failed",
        "cmd.config.init.project.lang_ready",
        "cmd.config.init.project.lang_unknown",
        "cmd.config.init.project.license_unknown",
        "cmd.config.init.project.no_unknown",
        "cmd.config.init.project.tool_missing",
        "help.init.example2",
    ];

    #[test]
    fn init_project_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", INIT_PROJECT_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", INIT_PROJECT_KEYS);
        assert_keys_present(super::th::build_map(), "thai", INIT_PROJECT_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", INIT_PROJECT_KEYS);
    }

    /// `where <binary>` PATH lookup output and its help rows.
    const WHERE_BINARY_KEYS: &[&str] = &[
        "cmd.nav.where.not_found",
        "cmd.nav.where.path_title",
        "help.where.usage",
        "help.where.example1",
        "help.where.example2",
    ];

    #[test]
    fn where_binary_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", WHERE_BINARY_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", WHERE_BINARY_KEYS);
        assert_keys_present(super::th::build_map(), "thai", WHERE_BINARY_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", WHERE_BINARY_KEYS);
    }

    /// `rmd <wildcard>` bulk-delete listing/prompt output.
    const RMD_WILDCARD_KEYS: &[&str] = &[
        "misc.rmd.no_match",
        "misc.rmd.pattern_matches",
        "misc.rmd.confirm_delete",
        "misc.rmd.cancelled",
        "misc.rmd.deadlock_vault_admin_only",
        "help.rmd.usage",
    ];

    #[test]
    fn rmd_wildcard_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", RMD_WILDCARD_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", RMD_WILDCARD_KEYS);
        assert_keys_present(super::th::build_map(), "thai", RMD_WILDCARD_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", RMD_WILDCARD_KEYS);
    }

    /// Clipboard keys used in clipboard.rs.
    const CLIPBOARD_KEYS: &[&str] = &[
        "cmd.clipboard.copied_piped",
        "cmd.clipboard.clear_error",
        "help.pipe.filters",
    ];

    #[test]
    fn clipboard_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", CLIPBOARD_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", CLIPBOARD_KEYS);
        assert_keys_present(super::th::build_map(), "thai", CLIPBOARD_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", CLIPBOARD_KEYS);
    }

    /// Report clip keys used in report.rs.
    const REPORT_CLIP_KEYS: &[&str] = &[
        "help.report.clip",
        "help.report.example2",
        "cmd.report.help_clip",
        "cmd.report.legacy_removed",
        "cmd.report.example_project",
        "cmd.report.example_clip",
        "cmd.report.clip_header",
        "cmd.report.clip_meta_date",
        "cmd.report.clip_meta_lines",
        "cmd.report.clip_meta_chars",
    ];

    #[test]
    fn report_clip_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", REPORT_CLIP_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", REPORT_CLIP_KEYS);
        assert_keys_present(super::th::build_map(), "thai", REPORT_CLIP_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", REPORT_CLIP_KEYS);
    }

    /// Todo format keys used in config_commands.rs.
    const TODO_FORMAT_KEYS: &[&str] = &[
        "msg.setTD.status",
        "msg.setTD.set",
        "msg.setTD.error",
        "help.config.todo",
        "cmd.todo.help_format",
        "cmd.todo.unknown_format",
        "cmd.todo.parse_failed",
    ];

    #[test]
    fn todo_format_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", TODO_FORMAT_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", TODO_FORMAT_KEYS);
        assert_keys_present(super::th::build_map(), "thai", TODO_FORMAT_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", TODO_FORMAT_KEYS);
    }

    /// NFE keys used in editor/nfe.rs and editor/types.rs.
    const NFE_KEYS: &[&str] = &[
        "editor.nfe_confirm",
        "editor.nfe_rm_root",
        "editor.hint_nfe",
        "editor.image_saved",
        "editor.image_paste_failed",
        "editor.nfe_image_empty",
    ];

    #[test]
    fn nfe_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", NFE_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", NFE_KEYS);
        assert_keys_present(super::th::build_map(), "thai", NFE_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", NFE_KEYS);
    }

    /// The `next.txt` key set must be genuinely translated (not just present
    /// through the English fallback) in the Lao pack.
    const NEXT_TXT_KEYS: &[&str] = &[
        "help.deadlock.title",
        "help.deadlock.launch",
        "help.deadlock.ls",
        "help.deadlock.clear",
        "help.deadlock.add",
        "help.deadlock.rmpw",
        "help.deadlock.master",
        "help.deadlock.forget",
        "help.deadlock.destroy",
        "help.deadlock.exit",
        "help.deadlock.note",
        "help.time.title",
        "help.time.run",
        "help.time.compare",
        "help.time.bench",
        "help.time.count",
        "help.time.help",
        "help.time.note",
        "cmd.report.clip_header",
        "cmd.report.clip_meta_date",
        "cmd.report.clip_meta_lines",
        "cmd.report.clip_meta_chars",
        "help.report.project",
        "help.report.example1",
        "help.report.clip",
        // help.deadlock.example1/2 and help.report.clip_example are literal
        // command examples and are identical in every language on purpose.
    ];

    #[test]
    fn next_txt_keys_are_translated_in_lao() {
        let en = super::en::build_map();
        let lo = super::lo::build_map();
        let untranslated: Vec<&str> = NEXT_TXT_KEYS
            .iter()
            .copied()
            .filter(|k| lo.get(*k).map(|v| en.get(*k) == Some(v)).unwrap_or(true))
            .collect();
        assert!(
            untranslated.is_empty(),
            "lao pack still shows English for: {untranslated:?}"
        );
    }

    /// Every idle ghost-typing suggestion must exist in all four bundled packs.
    const IDLE_KEYS: &[&str] = &[
        "idle.tp",
        "idle.explorer",
        "idle.ne",
        "idle.view",
        "idle.search",
        "idle.todo",
        "idle.git",
        "idle.serve",
        "idle.empty",
        "idle.help",
        "idle.tutorial",
        "idle.ral",
        "idle.ran",
        "idle.pipe",
        "idle.math",
        "idle.qr",
        "idle.theme",
        "idle.backup",
        "idle.tl",
        "idle.size",
        "idle.report",
        "idle.scr",
        "idle.time",
        "idle.encode",
        "idle.fmt",
        "idle.arc",
        "idle.scan",
        "idle.sys",
        "idle.showcg",
        "idle.ntpkg",
        "idle.ndb",
        "idle.nsheet",
        "idle.fgo",
        "idle.back",
        "idle.viewf",
        "idle.views",
        "idle.txtf",
        "idle.text",
        "idle.count",
        "idle.files",
        "idle.config",
        "idle.opencg",
        "idle.local",
        "idle.project",
        "idle.tpb",
        "idle.qur",
        "idle.fsc",
        "idle.ignore",
        "idle.igcare",
        "idle.http",
        "idle.dl",
        "idle.dns",
        "idle.up",
        "idle.ping",
        "idle.trace",
        "idle.smtp",
        "idle.ipcfg",
        "idle.wi",
        "idle.spec",
        "idle.tmprt",
        "idle.clip",
        "idle.qsc",
        "idle.pathman",
        "idle.autoup",
        "idle.mode",
        "idle.python",
        "idle.decode",
        "idle.image",
        "idle.nssh",
        "idle.nms",
        "idle.fake",
        "idle.deadlock",
        "idle.ntpx",
        "idle.pathcp",
        "idle.say",
        "idle.ui",
    ];

    #[test]
    fn idle_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", IDLE_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", IDLE_KEYS);
        assert_keys_present(super::th::build_map(), "thai", IDLE_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", IDLE_KEYS);
    }

    #[test]
    fn idle_keys_are_translated_outside_english() {
        let en = super::en::build_map();
        assert_translated(super::zh::build_map(), &en, "chinese", IDLE_KEYS);
        assert_translated(super::th::build_map(), &en, "thai", IDLE_KEYS);
        assert_translated(super::lo::build_map(), &en, "lao", IDLE_KEYS);
    }

    const QEL_KEYS: &[&str] = &[
        "help.qel.title",
        "help.qel.usage",
        "help.qel.section.syntax",
        "help.qel.section.fields",
        "help.qel.section.flags",
        "help.qel.section.functions",
        "help.qel.example1",
        "help.qel.example2",
        "help.qel.example3",
        "help.qel.example4",
        "help.context.qel.program",
        "help.context.qel.separator",
        "help.context.qel.variable",
        "help.context.qel.program_file",
        "help.context.qel.program_value",
        "help.context.qel.run",
        "help.compact.qel",
        "misc.qel.usage",
        "misc.qel.parse_error",
        "misc.qel.runtime_error",
        "misc.qel.input_error",
        "misc.qel.unknown_flag",
        "misc.qel.no_program",
        "misc.qel.program_file_error",
        "misc.qel.input_file_error",
    ];

    #[test]
    fn qel_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", QEL_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", QEL_KEYS);
        assert_keys_present(super::th::build_map(), "thai", QEL_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", QEL_KEYS);
    }

    // Windows 7 / 8 / 8.1 TUI-refusal messages for editor and explorer.
    const LEGACY_WINDOWS_KEYS: &[&str] = &[
        "misc.ne.legacy_windows_unsupported",
        "misc.nfe.legacy_windows_unsupported",
    ];

    #[test]
    fn legacy_windows_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", LEGACY_WINDOWS_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", LEGACY_WINDOWS_KEYS);
        assert_keys_present(super::th::build_map(), "thai", LEGACY_WINDOWS_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", LEGACY_WINDOWS_KEYS);
    }

    #[test]
    fn legacy_windows_keys_are_translated_outside_english() {
        let en = super::en::build_map();
        assert_translated(super::zh::build_map(), &en, "chinese", LEGACY_WINDOWS_KEYS);
        assert_translated(super::th::build_map(), &en, "thai", LEGACY_WINDOWS_KEYS);
        assert_translated(super::lo::build_map(), &en, "lao", LEGACY_WINDOWS_KEYS);
    }

    #[test]
    fn legacy_windows_messages_recommend_serve_alternatives() {
        let en = super::en::build_map();
        for key in LEGACY_WINDOWS_KEYS {
            let msg = en.get(*key).expect("english message");
            assert!(msg.contains("serve editor"), "{key}: {msg}");
            assert!(msg.contains("serve http-server"), "{key}: {msg}");
        }
    }

    #[test]
    fn qel_keys_are_translated_outside_english() {
        let en = super::en::build_map();
        let translated = &["help.qel.title", "help.qel.usage", "misc.qel.parse_error"];
        assert_translated(super::zh::build_map(), &en, "chinese", translated);
        assert_translated(super::th::build_map(), &en, "thai", translated);
        assert_translated(super::lo::build_map(), &en, "lao", translated);
    }

    // `serve editor`: command/help/registration strings.
    const SERVE_EDITOR_KEYS: &[&str] = &[
        "cmd.serve.services_row_editor",
        "cmd.serve.editor_title",
        "cmd.serve.editor_usage",
        "cmd.serve.editor_help_port",
        "cmd.serve.editor_help_bind",
        "cmd.serve.editor_help_auth",
        "cmd.serve.editor_example",
        "cmd.serve.editor_serving",
        "cmd.serve.editor_local_off",
        "cmd.serve.editor_local_only",
        "cmd.serve.editor_auth_invalid",
        "cmd.serve.editor_bad_origin",
        "cmd.serve.editor_not_found",
        "cmd.serve.editor_bad_request",
        "cmd.serve.editor_path_outside",
        "cmd.serve.editor_too_large",
        "cmd.serve.editor_write_failed",
        "help.serve.editor",
        "msg.showcg.label_serve_editor",
    ];

    #[test]
    fn serve_editor_keys_exist_in_all_languages() {
        assert_keys_present(super::en::build_map(), "english", SERVE_EDITOR_KEYS);
        assert_keys_present(super::zh::build_map(), "chinese", SERVE_EDITOR_KEYS);
        assert_keys_present(super::th::build_map(), "thai", SERVE_EDITOR_KEYS);
        assert_keys_present(super::lo::build_map(), "lao", SERVE_EDITOR_KEYS);
    }

    #[test]
    fn ndoc_messages_exist_and_are_translated_in_all_languages() {
        let en = super::en::build_map();
        let keys: Vec<String> = en
            .keys()
            .filter(|k| k.starts_with("cmd.serve.ndoc_"))
            .cloned()
            .collect();
        assert!(
            keys.iter().any(|k| k.starts_with("cmd.serve.ndoc_ui_")),
            "ndoc UI keys missing"
        );
        for (lang, pack) in [
            ("chinese", super::zh::build_map()),
            ("thai", super::th::build_map()),
            ("lao", super::lo::build_map()),
        ] {
            for key in &keys {
                let expected = en.get(key).expect("english key");
                let Some(actual) = pack.get(key) else {
                    panic!("{lang} pack is missing ndoc key: {key}");
                };
                assert_ne!(actual, expected, "{lang} still shows English for {key}");
                assert_eq!(
                    actual.matches("{}").count(),
                    expected.matches("{}").count(),
                    "{lang} placeholder mismatch for {key}"
                );
            }
        }
    }
}
