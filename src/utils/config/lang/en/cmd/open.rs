use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.open.usage".into(),
        "Usage: open [-e|--edit] <path>".into(),
    );

    m.insert(
        "cmd.open.not_found".into(),
        "No such file or directory: {}".into(),
    );

    m.insert(
        "cmd.open.opened_folder".into(),
        "Opened {} in the file manager".into(),
    );

    m.insert(
        "cmd.open.opened_external".into(),
        "Opened {} with the default program".into(),
    );

    m.insert(
        "cmd.open.launch_failed".into(),
        "Cannot start {} for this file: {}".into(),
    );
}
