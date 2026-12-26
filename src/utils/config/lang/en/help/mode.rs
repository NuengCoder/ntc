use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.mode.admin".into(),
        "mode admin ## Exit and re-launch ntc as Administrator".into(),
    );

    m.insert(
        "help.mode.example1".into(),
        "mode hp ## Enable high-performance mode".into(),
    );

    m.insert(
        "help.mode.example2".into(),
        "mode admin ## Relaunch as Administrator".into(),
    );

    m.insert(
        "help.mode.hp".into(),
        "mode hp ## Enable high-performance mode (no welcome, compact labels, no idle hints)"
            .into(),
    );

    m.insert(
        "help.mode.normal".into(),
        "mode normal ## Disable high-performance mode (Windows: re-launch without elevation)"
            .into(),
    );

    m.insert("help.mode.title".into(), "MODE:".into());
    m.insert("help.mode.note".into(), "hp is runtime-only; stored git/datetime settings return on normal. admin re-launches ntc elevated on Windows.".into());
    m.insert("help.mode.example3".into(), "mode normal ## Return to normal mode".into());
}
