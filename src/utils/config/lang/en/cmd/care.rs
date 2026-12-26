use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.care.dir_desc".into(),
        "care dir <name|pattern>[, ...] Stop ignoring directories".into(),
    );

    m.insert(
        "cmd.care.dir_usage".into(),
        "Usage: care dir <name|pattern>[, ...]  (* and ? are wildcards)".into(),
    );

    m.insert(
        "cmd.care.ext_desc".into(),
        "care ext <ext|pattern>[, ...] Add extra supported extensions".into(),
    );

    m.insert(
        "cmd.care.ext_usage".into(),
        "Usage: care ext <ext|pattern>[, ...]  (* and ? are wildcards)".into(),
    );

    m.insert(
        "cmd.care.file_desc".into(),
        "care file <name|pattern>[, ...] Add extra supported files".into(),
    );

    m.insert(
        "cmd.care.file_usage".into(),
        "Usage: care file <name|pattern>[, ...]  (* and ? are wildcards)".into(),
    );

    m.insert(
        "cmd.care.title".into(),
        "care \u{2014} Manage cared (un-ignored) items".into(),
    );

    m.insert(
        "cmd.care.scope_help".into(),
        "Use '-g' / '--global' to target the global config (inside a folder with ntconfig.toml)."
            .into(),
    );
    m.insert("cmd.care.show_desc".into(), "show [dir|ext|file]    Show the care lists (global and local)".into());
}
