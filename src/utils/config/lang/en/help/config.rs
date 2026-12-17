use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.config.title".into(), "CONFIGURATION COMMANDS:".into());

    m.insert(
        "help.config.output".into(),
        "config output [path] ## Show/set output path".into(),
    );

    m.insert(
        "help.config.depth".into(),
        "config depth [n] ## Show/set max depth (1-20)".into(),
    );

    m.insert(
        "help.config.linenumbers".into(),
        "config linenumbers ON|OFF ## Show/set line numbers".into(),
    );

    m.insert(
        "help.config.color".into(),
        "config color ON|OFF ## Show/set color output".into(),
    );

    m.insert(
        "help.config.threads".into(),
        "config threads [n] ## Show/set thread count".into(),
    );

    m.insert(
        "help.config.history".into(),
        "config history [on|off|path] ## Show/set history".into(),
    );

    m.insert(
        "help.config.autosuggest".into(),
        "config autosuggest ON|OFF ## Show/set autosuggest (ghost text)".into(),
    );

    m.insert(
        "help.config.idle".into(),
        "config idle ON|OFF ## Show/set the ghost typing idle hint".into(),
    );

    m.insert(
        "help.config.git".into(),
        "config git ON|OFF ## Enable/disable git integration (prompt + symbols)".into(),
    );

    m.insert(
        "help.config.debug".into(),
        "config debug ON|OFF ## Print tree-render phase timings to stderr (also NTC_TREE_TIMING=1)"
            .into(),
    );

    m.insert(
        "help.config.info".into(),
        "config info ON|OFF ## Show/hide Executing, completed and exit notices around commands"
            .into(),
    );

    m.insert(
        "help.config.dir_view".into(),
        "config dir_view ON|OFF ## Show/hide directory tree in shell".into(),
    );

    m.insert(
        "help.config.intro_view".into(),
        "config intro_view ON|OFF ## Show/hide the startup logo, ntpkg and watcher notices (alias: iv)".into(),
    );

    m.insert(
        "help.config.file_view".into(),
        "config file_view ON|OFF ## Include files in automatic navigation tree (alias: fv)".into(),
    );

    m.insert(
        "help.config.auto_clear_screen".into(),
        "config auto_clear_screen ON|OFF ## Clear the screen on cd/tp/tpb/gos (alias: acs)".into(),
    );

    m.insert(
        "help.config.todo".into(),
        "config todo format <txt|md|json|toml|yaml|html> ## Set the todo file format".into(),
    );

    m.insert(
        "help.config.snip_name".into(),
        "config snip_name [prefix] ## Prefix for pasted screenshots (default: image; e.g. ntcpng -> ntcpng_1.png)".into(),
    );

    m.insert(
        "help.config.size".into(),
        "config size all|file|dir ON|OFF ## Auto-calculate sizes in navigation tree; uses --care (alias: s)".into(),
    );

    m.insert(
        "help.config.watch".into(),
        "config watch ON|OFF ## Enable/disable file watcher".into(),
    );

    m.insert(
        "help.config.watch_trigger".into(),
        "config watch trigger <a> ## Auto-run alias when watcher fires".into(),
    );

    m.insert(
        "help.config.watch_trigger_off".into(),
        "config watch trigger off ## Disable auto-run".into(),
    );

    m.insert(
        "help.config.watch_limit".into(),
        "config watch limit <n> ## Rows shown in watcher change box".into(),
    );

    m.insert(
        "help.config.qsc".into(),
        "config qsc \"#c 0\" ## Set QSC global hotkey".into(),
    );

    m.insert(
        "help.config.qsc_off".into(),
        "config qsc off ## Disable QSC hotkey".into(),
    );

    m.insert(
        "help.config.lang".into(),
        "config lang [language] ## Show/set interface language".into(),
    );

    m.insert(
        "help.config.env".into(),
        "config env NAME value [-g|-l|-os|-osg] ## Set an NTC env var (NAME=value also works; bare: list; NAME alone: show)".into(),
    );

    m.insert(
        "help.config.env_os".into(),
        "  -g global | -l local | -os this session | -osg persist to OS ## default: local if ntconfig.toml exists, else global".into(),
    );

    m.insert(
        "help.config.rmenv".into(),
        "config rmenv NAME [-g|-l|-os|-osg|-all] ## Remove an NTC env var (-all: every store + session)".into(),
    );

    m.insert(
        "help.config.serve".into(),
        "config serve [service] [--port-default N] [--bind-default ADDR] ## Per-service serve defaults (CLI; `serve config` is the browser GUI)".into(),
    );

    m.insert(
        "help.config.update_check".into(),
        "config update_check ON|OFF ## Show/hide daily new-release notice (alias: uc)".into(),
    );

    m.insert(
        "help.config.integration_shell".into(),
        "config integration_shell ON|OFF ## Complete installed shell names (powershell on Windows, bash on Linux desktop, cmd, …), their launcher flags, and enable interactive ntc ps on Windows / ntc <distro> on Linux (alias: is)".into(),
    );

    m.insert(
        "help.config.nfe".into(),
        "config nfe [layout half|wide|full] [thumb fill|16|24|32|48] [density auto|sextant|half] [hidden on|off] [sort name|size|date|type] ## nfe browser defaults (alias: nf)".into(),
    );

    m.insert(
        "help.config.code_tools".into(),
        "config code_tools ON|OFF ## Complete installed programming tools/compilers (g++, python, java, cargo, …) and their flags (alias: ct)".into(),
    );

    m.insert(
        "help.config.example1".into(),
        "config output ~/Desktop ## Set output path to Desktop".into(),
    );

    m.insert(
        "help.config.example2".into(),
        "config depth 3 ## Set max depth to 3".into(),
    );

    m.insert(
        "help.config.example3".into(),
        "config color ON ## Enable color output".into(),
    );

    m.insert(
        "help.config.example4".into(),
        "config threads 8 ## Set thread count to 8".into(),
    );
}
