use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.godrive.unknown".into(),
        "No drive or mount named '{}'.".into(),
    );

    m.insert(
        "cmd.nav.back.invalid_number".into(),
        "Invalid number: {}. Usage: back [n]".into(),
    );

    m.insert(
        "cmd.nav.back.invalid_step".into(),
        "Null parent at step {} - nowhere to go back".into(),
    );

    m.insert("cmd.nav.cd.example1".into(), "Example: cd C:\\Users".into());

    m.insert("cmd.nav.cd.example2".into(), " cd subdir".into());

    m.insert(
        "cmd.nav.cd.example3".into(),
        " cd to work # Teleport to 'work' savepoint".into(),
    );

    m.insert("cmd.nav.cd.navigated".into(), "Navigated to: {}".into());

    m.insert(
        "cmd.nav.cd.file_parent".into(),
        "'{}' is a file; navigating to its directory: {}".into(),
    );

    m.insert(
        "cmd.nav.cd.home_unavailable".into(),
        "Cannot determine your home directory (HOME / USERPROFILE is not set).".into(),
    );

    m.insert(
        "cmd.nav.cd.tp_list".into(),
        "Use 'tp list' to see all savepoints.".into(),
    );

    m.insert(
        "cmd.nav.cd.tp_not_found".into(),
        "Teleport point not found: '{}'".into(),
    );

    m.insert(
        "cmd.nav.cd.usage1".into(),
        "Usage: cd <directory_path|file_path>".into(),
    );

    m.insert(
        "cmd.nav.cd.usage2".into(),
        " cd to <tp_name> Teleport to savepoint".into(),
    );

    m.insert(
        "cmd.nav.drive_windows_only".into(),
        "Drive navigation is only supported on Windows.".into(),
    );

    m.insert("cmd.nav.fgo.cancel".into(), "0. Cancel".into());

    m.insert("cmd.nav.fgo.cancelled".into(), "Cancelled.".into());

    m.insert(
        "cmd.nav.fgo.example1".into(),
        " fgo main.rs # search then pick file to navigate to its parent".into(),
    );

    m.insert(
        "cmd.nav.fgo.example2".into(),
        " fgo main.rs -c # search ignored files/directories too".into(),
    );

    m.insert(
        "cmd.nav.fgo.found".into(),
        "Found {} file(s) for \"{}\":".into(),
    );

    m.insert(
        "cmd.nav.fgo.select".into(),
        "Select file to navigate to its parent directory: ".into(),
    );

    m.insert(
        "cmd.nav.fgo_usage".into(),
        "Usage: fgo <pattern> [-d <depth>] [-c|--care] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("cmd.nav.gos.empty".into(), "(no subdirectories)".into());

    m.insert("cmd.nav.gos.exit".into(), "exit".into());

    m.insert("cmd.nav.gos.staying".into(), "Staying here.".into());

    m.insert(
        "cmd.nav.invalid_drive".into(),
        "Invalid drive number.".into(),
    );

    m.insert("cmd.nav.invalid_input".into(), "Invalid input.".into());

    m.insert("cmd.nav.invalid_number".into(), "Invalid number.".into());

    m.insert(
        "cmd.nav.invalid_selection".into(),
        "Invalid selection.".into(),
    );

    m.insert("cmd.nav.where.config_file".into(), "Config file:".into());

    m.insert(
        "cmd.nav.where.config_missing".into(),
        "Config file not found (will be created on first save)".into(),
    );

    m.insert("cmd.nav.where.config_size".into(), "Config size:".into());

    m.insert("cmd.nav.where.current_dir".into(), "Current dir:".into());

    m.insert("cmd.nav.where.executable".into(), "Executable:".into());

    m.insert(
        "cmd.nav.where.not_found".into(),
        "'{}' not found in PATH".into(),
    );

    m.insert(
        "cmd.nav.where.path_title".into(),
        "PATH matches for '{}':".into(),
    );

    m.insert("cmd.nav.where.deadlock".into(), "Deadlock vault:".into());

    m.insert("cmd.nav.where.disabled".into(), "disabled".into());

    m.insert(
        "cmd.nav.where.editor_config".into(),
        "Editor config:".into(),
    );

    m.insert("cmd.nav.where.history".into(), "History:".into());

    m.insert("cmd.nav.where.home".into(), "NTC home:".into());

    m.insert("cmd.nav.where.nssh".into(), "SSH profiles:".into());

    m.insert("cmd.nav.where.packages".into(), "Packages:".into());

    m.insert("cmd.nav.where.recovery".into(), "Crash recovery:".into());

    m.insert("cmd.nav.where.sessions".into(), "Session:".into());

    m.insert("cmd.nav.where.skills".into(), "Skills:".into());

    m.insert("cmd.nav.where.themes".into(), "Themes:".into());

    m.insert("cmd.nav.where.title".into(), "ntc Location Info".into());

    m.insert("cmd.nav.where.tutorial".into(), "Tutorial:".into());
}
