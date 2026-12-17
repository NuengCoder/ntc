use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("ran.info_os".into(), "  os: {}".into());

    m.insert(
        "ran.info_os_other".into(),
        "  os: {} (this platform: {})".into(),
    );

    m.insert(
        "ran.refuse_os".into(),
        "Target '{}' is for {}; this platform is {}".into(),
    );

    m.insert(
        "ran.refuse_os_unknown".into(),
        "Target '{}' names an unknown os '{}' \u{2014} use {}, or \"any\"".into(),
    );

    m.insert(
        "ran.skip_os".into(),
        "Skipping {} (not this platform)".into(),
    );

    m.insert("ran.section_platforms".into(), "Platforms:".into());

    m.insert(
        "ran.desc_platforms".into(),
        " os = [\"windows\"] limits a target to those platforms (windows, linux, mac, android, termux, wsl), and os = [\"linux@arch\"] to one distro (linux@<ID or ID_LIKE>); omit it, or use \"any\", for every platform. A target or dependency for another platform is skipped, not failed.".into(),
    );

    m.insert(
        "ran.already_exists".into(),
        "{} already exists in {}".into(),
    );

    m.insert(
        "ran.calling_not_allowed".into(),
        "Calling 'ran' from within a NTCRANFILE target is not allowed".into(),
    );

    m.insert(
        "ran.completed".into(),
        "Command completed successfully.".into(),
    );

    m.insert("ran.created".into(), "Created {}".into());

    m.insert(
        "ran.desc_aliases".into(),
        " Commands are expanded through ntc's run-alias system, so aliases work too.".into(),
    );

    m.insert(
        "ran.desc_aliases2".into(),
        " Prefix with 'run ' to bypass alias expansion and run directly as a system command."
            .into(),
    );

    m.insert(
        "ran.desc_deps".into(),
        " Targets can depend on other targets. Dependencies run first, in order.".into(),
    );

    m.insert(
        "ran.desc_env".into(),
        " [env] entries become environment variables for every command, and commands may use them as $(NAME).".into(),
    );

    m.insert(
        "ran.desc_note".into(),
        " Calling 'ran' from within a NTCRANFILE target command is not allowed.".into(),
    );

    m.insert(
        "ran.desc_reserved".into(),
        " {} \u{2014} these cannot be used as target names.".into(),
    );

    m.insert(
        "ran.desc_vars".into(),
        " Define variables under [vars] and reference them with $(VAR_NAME) in commands.".into(),
    );

    m.insert(
        "ran.desc_vars2".into(),
        " They work like Make variables but use $(...) syntax.".into(),
    );

    m.insert("ran.error_prefix".into(), "ran: {}".into());

    m.insert(
        "ran.dry_run.title".into(),
        "Dry run \u{2014} nothing will be executed.".into(),
    );

    m.insert("ran.dry_run.header".into(), "{} in {}".into());

    m.insert("ran.dry_run.env".into(), "environment: {}".into());

    m.insert("ran.dry_run.good".into(), "  on success: {}".into());

    m.insert("ran.dry_run.bad".into(), "  on failure or abort: {}".into());

    m.insert(
        "ran.dry_run.summary".into(),
        "{} target(s), in order: {}".into(),
    );

    m.insert(
        "ran.exec_failed".into(),
        "Failed to execute command: {}".into(),
    );

    m.insert("ran.executing".into(), "Executing: {}".into());

    m.insert(
        "ran.exit_code".into(),
        "Command exited with code: {}".into(),
    );

    m.insert(
        "ran.get_cwd_failed".into(),
        "Failed to get current directory: {}".into(),
    );

    m.insert(
        "ran.help_deinit_fmt".into(),
        " ntc ran deinit Remove {} from the current directory".into(),
    );

    m.insert(
        "ran.help_dry_run".into(),
        " ntc ran --dry-run [target] Show what would run without executing it".into(),
    );

    m.insert(
        "ran.help_help".into(),
        " ntc ran help Show this help".into(),
    );

    m.insert(
        "ran.help_init_fmt".into(),
        " ntc ran init Create a {} in the current directory".into(),
    );

    m.insert(
        "ran.help_info".into(),
        " ntc ran info <target> Show a target's file, dependencies, command and run order".into(),
    );

    m.insert(
        "ran.help_list".into(),
        " ntc ran list List all available targets".into(),
    );

    m.insert(
        "ran.info_usage".into(),
        "Usage: ntc ran info <target>".into(),
    );
    m.insert("ran.info_title".into(), "Target: {}".into());
    m.insert("ran.info_file".into(), "  file: {}".into());
    m.insert("ran.info_deps".into(), "  deps: {}".into());
    m.insert("ran.info_order".into(), "  order: {}".into());
    m.insert("ran.info_command".into(), "  command:".into());
    m.insert("ran.info_env".into(), "  env: {}".into());
    m.insert("ran.info_good".into(), "  on success: {}".into());
    m.insert("ran.info_comment".into(), "  note: {}".into());

    m.insert("ran.info_bad".into(), "  on failure: {}".into());
    m.insert("ran.info_none".into(), "(none)".into());

    m.insert(
        "ran.help_standalone".into(),
        " ntc ran Run the 'standalone' target (default)".into(),
    );

    m.insert(
        "ran.help_target".into(),
        " ntc ran <target> Run a specific target".into(),
    );

    m.insert(
        "ran.help_title".into(),
        "ntc ran \u{2014} ntc task runner (like Make but ntc-native)".into(),
    );

    m.insert("ran.help_usage".into(), "Usage:".into());

    m.insert(
        "ran.help_shell_note".into(),
        "In the ntc shell, `ntc` is optional: `ran ...` works too.".into(),
    );

    m.insert("ran.not_found".into(), "No {} found in {}".into());

    m.insert("ran.remove_failed".into(), "Failed to remove {}: {}".into());

    m.insert("ran.removed".into(), "Removed {}".into());

    m.insert("ran.section_aliases".into(), "Run aliases:".into());

    m.insert("ran.section_deps".into(), "Dependencies:".into());

    m.insert("ran.section_env".into(), "Environment:".into());

    m.insert("ran.section_hooks".into(), "Hooks:".into());

    m.insert(
        "ran.desc_hooks".into(),
        " good runs after the target succeeds; bad runs when it fails or is aborted. Only the target you run carries its hooks \u{2014} dependencies never do.".into(),
    );

    m.insert("ran.hook_good".into(), "on success".into());
    m.insert("ran.hook_bad".into(), "on failure".into());
    m.insert("ran.good_failed".into(), "[{}] good hook failed".into());
    m.insert("ran.bad_failed".into(), "[{}] bad hook failed".into());

    m.insert("ran.section_note".into(), "Note:".into());

    m.insert(
        "ran.section_reserved".into(),
        "Reserved target names:".into(),
    );

    m.insert("ran.section_vars".into(), "Variables:".into());

    m.insert(
        "ran.terminated".into(),
        "Command terminated (Ctrl+C)".into(),
    );

    m.insert("ran.check_title".into(), "ran check interpreting {}".into());

    m.insert("ran.check_ok".into(), "{} no problem".into());

    m.insert(
        "ran.check_problems".into(),
        "{} problem(s) found in {}".into(),
    );

    m.insert("ran.check_error".into(), "error".into());

    m.insert("ran.check_hint".into(), "hint".into());

    m.insert(
        "ran.help_check_fmt".into(),
        " ntc ran check Interpret {} and report every problem with its line".into(),
    );

    m.insert(
        "ran.help_fmt".into(),
        " ntc ran fmt <toml|json|yaml> Convert the ranfile (-o <file>, -y to skip the prompt)"
            .into(),
    );

    m.insert(
        "ran.fmt.usage".into(),
        "Usage: ntc ran fmt <toml|json|yaml> [-o <file>] [-y]".into(),
    );

    m.insert(
        "ran.fmt.unknown".into(),
        "Unknown format '{}'. Use toml, json or yaml.".into(),
    );

    m.insert(
        "ran.fmt.current".into(),
        "Ranfile format preference: {} (ran init creates {})".into(),
    );

    m.insert(
        "ran.fmt.no_file".into(),
        "No ranfile here. Preference is now {}; run `ran init` to create {}.".into(),
    );

    m.insert("ran.fmt.already".into(), "{} is already {}.".into());

    m.insert(
        "ran.fmt.confirm".into(),
        "Convert {} to {} \u{2192} {}? [y|n] ".into(),
    );

    m.insert(
        "ran.fmt.skipped".into(),
        "Nothing written. `ran init` will create {}.".into(),
    );

    m.insert(
        "ran.fmt.exists".into(),
        "{} already exists \u{2014} remove it or pass -o <file>.".into(),
    );

    m.insert("ran.fmt.written".into(), "Wrote {}".into());

    m.insert(
        "ran.fmt.old_kept".into(),
        "{} is still there; `ran` now prefers {} (delete the old file to avoid two ranfiles)."
            .into(),
    );

    m.insert(
        "ran.fmt.no_terminal".into(),
        "Not a terminal: pass -y to confirm the conversion.".into(),
    );

    m.insert(
        "ran.add_usage".into(),
        "Usage: ntc ran add <target> [-c <cmd>] [-d <deps>] [-os <platforms>] [-g <cmd>] [-b <cmd>] [-m <comment>]"
            .into(),
    );

    m.insert(
        "ran.help_add".into(),
        " ntc ran add <target> [-c <cmd>] [-m <note>] Create or update a target from the command line".into(),
    );

    m.insert(
        "ran.edit_usage".into(),
        "Usage: ntc ran edit <target> [-c <cmd>] [-d <deps>] [-os <platforms>] [-g <cmd>] [-b <cmd>] [-m <comment>]"
            .into(),
    );

    m.insert(
        "ran.help_edit".into(),
        " ntc ran edit <target> [-c <cmd>] [-m <note>] Change an existing target; fields you do not pass stay as they are"
            .into(),
    );

    m.insert(
        "ran.edit_no_target".into(),
        "No target '{}' in the ranfile. Run `ntc ran add {} -c \"...\"` to create it.".into(),
    );

    m.insert(
        "ran.edit_no_flags".into(),
        "Nothing to change: pass at least one of -c, -d, -os, -g, -b or -m.".into(),
    );

    m.insert("ran.edited".into(), "Edited target '{}'.".into());

    m.insert(
        "ran.add_no_file".into(),
        "No {} found in {}. Run `ntc ran init` first.".into(),
    );

    m.insert(
        "ran.add_cmd_required".into(),
        "Target '{}' needs a command: pass -c \"...\".".into(),
    );

    m.insert(
        "ran.add_unknown_os".into(),
        "Unknown os '{}' \u{2014} use {}, or \"any\".".into(),
    );

    m.insert("ran.add_unknown_flag".into(), "Unknown option '{}'.".into());

    m.insert(
        "ran.add_unexpected".into(),
        "Unexpected argument '{}'.".into(),
    );

    m.insert(
        "ran.add_reserved_name".into(),
        "'{}' is a reserved name and cannot be used as a target.".into(),
    );

    m.insert("ran.added".into(), "Added target '{}'.".into());

    m.insert("ran.updated".into(), "Updated target '{}'.".into());

    m.insert(
        "ran.add_invalid_toml".into(),
        "Ranfile is not valid TOML: {}".into(),
    );

    m.insert(
        "ran.add_targets_not_table".into(),
        "'targets' in the ranfile is not a table.".into(),
    );

    m.insert(
        "ran.add_target_not_table".into(),
        "Target '{}' in the ranfile is not a table.".into(),
    );
}
