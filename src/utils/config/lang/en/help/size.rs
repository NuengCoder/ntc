use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.size.care".into(),
        "size --care ## Calculate size including everything (care mode)".into(),
    );

    m.insert(
        "help.size.example1".into(),
        "size ## Show current directory size".into(),
    );

    m.insert(
        "help.size.example2".into(),
        "size ../src ## Show size of another directory".into(),
    );

    m.insert(
        "help.size.example3".into(),
        "size Cargo.toml ## Show size of a file".into(),
    );

    m.insert(
        "help.size.example4".into(),
        "size @web --care -t ## Care mode with elapsed time for a savepoint".into(),
    );

    m.insert(
        "help.size.path".into(),
        "size -p, --path <path|@tp> ## Show size of a specific file, path or teleport savepoint"
            .into(),
    );

    m.insert(
        "help.size.size".into(),
        "size ## Show current directory size".into(),
    );

    m.insert(
        "help.size.time".into(),
        "size -t, --time ## Show elapsed time".into(),
    );

    m.insert(
        "help.size.ignore_file".into(),
        "size -if, --ignore-file <name|glob,...> ## Hide files by name or glob (*.log, Makefile)"
            .into(),
    );

    m.insert(
        "help.size.ignore_ext".into(),
        "size -ie, --ignore-ext <ext,...> ## Hide files by extension (log, .tmp, *.bak)".into(),
    );

    m.insert(
        "help.size.ignore_dir".into(),
        "size -id, --ignore-dir <name|glob,...> ## Hide directories by name or glob (node_*, build/)"
            .into(),
    );

    m.insert(
        "help.size.ignore".into(),
        "size -i, --ignore <file|dir/> ## Hide files by name/glob; a trailing / marks a directory"
            .into(),
    );

    m.insert("help.size.title".into(), "SIZE COMMAND:".into());
    m.insert("help.size.example5".into(), "size -ie log,tmp -id node_modules,build/ ## Hide extensions and folders".into());
}
