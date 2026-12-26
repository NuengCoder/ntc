use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ignore.title".into(), "IGNORE COMMAND:".into());

    m.insert(
        "help.ignore.dir".into(),
        "ignore dir <name|pattern>[, ...] ## Ignore directories by name or glob".into(),
    );

    m.insert(
        "help.ignore.ext".into(),
        "ignore ext <ext|pattern>[, ...] ## Ignore file extensions".into(),
    );

    m.insert(
        "help.ignore.file".into(),
        "ignore file <name|pattern>[, ...] ## Ignore specific files".into(),
    );

    m.insert(
        "help.ignore.example1".into(),
        "ignore dir node_modules ## Ignore node_modules".into(),
    );

    m.insert(
        "help.ignore.example2".into(),
        "ignore ext .log ## Ignore .log files".into(),
    );

    m.insert(
        "help.ignore.example3".into(),
        "ignore dir .release* ## Keep ignoring new .release* dirs".into(),
    );
    m.insert("help.ignore.show".into(), "ignore show [dir|ext|file] ## Show only the ignore lists (global and local)".into());
    m.insert("help.ignore.example4".into(), "ignore show ## Show both ignore lists".into());
    m.insert("help.ignore.example5".into(), "ignore file Makefile,*.bak ## Ignore two file patterns".into());
}
