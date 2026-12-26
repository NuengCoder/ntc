use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mkf.title".into(), "MKF COMMAND:".into());

    m.insert(
        "help.mkf.usage".into(),
        "mkf <file>[, ...] ## Create a new file".into(),
    );

    m.insert(
        "help.mkf.example1".into(),
        "mkf index.html ## Create a new file".into(),
    );
    m.insert("help.mkf.note".into(), "Items can be separated by commas or spaces; an existing file only prints a warning.".into());
    m.insert("help.mkf.example2".into(), "mkf src/main.rs src/lib.rs ## Create several files".into());
    m.insert("help.mkf.example3".into(), "mkf docs/notes/todo.md ## Create missing parent folders too".into());
    m.insert("help.mkf.example4".into(), "mkf @web/todo.txt ## Create a file in a savepoint".into());
    m.insert("help.mkf.example5".into(), "mkf \"my notes.txt\" ## Create a file with spaces in its name".into());
}
