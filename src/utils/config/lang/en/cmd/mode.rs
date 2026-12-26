use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.mode.admin_relaunch".into(),
        "Re-launching ntc as Administrator...".into(),
    );

    m.insert(
        "cmd.mode.elevate_fail".into(),
        "Failed to launch elevated process: {}".into(),
    );

    m.insert(
        "cmd.mode.exe_fail".into(),
        "Failed to get executable path: {}".into(),
    );

    m.insert(
        "cmd.mode.launch_fail".into(),
        "Failed to launch process: {}".into(),
    );

    m.insert(
        "cmd.mode.normal_relaunch".into(),
        "Re-launching ntc in normal mode...".into(),
    );

    m.insert(
        "cmd.mode.hp_enabled".into(),
        "High-performance mode enabled. Startup welcome suppressed; idle hints off.".into(),
    );

    m.insert(
        "cmd.mode.hp_already".into(),
        "High-performance mode is already enabled.".into(),
    );

    m.insert(
        "cmd.mode.hp_disabled".into(),
        "High-performance mode disabled.".into(),
    );

    m.insert(
        "cmd.mode.hp_already_disabled".into(),
        "High-performance mode is already disabled.".into(),
    );

    m.insert(
        "cmd.mode.windows_only".into(),
        "mode is a Windows-only feature.".into(),
    );
    m.insert("cmd.mode.hp_enabled".into(), "High-performance mode enabled (git integration and prompt datetime are suppressed at runtime; config.toml is unchanged).".into());
}
