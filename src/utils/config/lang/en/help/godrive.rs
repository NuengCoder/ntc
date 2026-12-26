use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.godrive.title".into(), "GODRIVE COMMAND:".into());

    m.insert(
        "help.godrive.usage".into(),
        "godrive ## List and select drives (Windows) or /mnt mounts (Linux)".into(),
    );

    m.insert(
        "help.godrive.example1".into(),
        "godrive ## Pick a drive or mount".into(),
    );

    m.insert(
        "help.godrive.example2".into(),
        "godrive c ## Jump to drive C: on Windows or /mnt/c on Linux".into(),
    );
    m.insert("help.godrive.note".into(), "Accepts c, C: or /mnt/c; with no argument it shows a numbered picker.".into());
    m.insert("help.godrive.example3".into(), "godrive 2 ## Pick drive number 2 from the list".into());
}
