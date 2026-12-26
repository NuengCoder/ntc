use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cd.title".into(), "CD COMMAND:".into());

    m.insert(
        "help.cd.usage".into(),
        "cd <path|file> ## Navigate to a directory (a file opens its parent)".into(),
    );

    m.insert(
        "help.cd.cd_tp".into(),
        "cd to <tp_name> ## Teleport to a saved teleport point".into(),
    );

    m.insert(
        "help.cd.example1".into(),
        "cd src ## Navigate to the src directory".into(),
    );

    m.insert(
        "help.cd.example2".into(),
        "cd to web ## Teleport to 'web' savepoint".into(),
    );
    m.insert("help.cd.usage_home".into(), "cd ## Go to the home directory".into());
    m.insert("help.cd.usage_prev".into(), "cd - ## Toggle back to the previous directory".into());
    m.insert("help.cd.note".into(), "cd remembers the previous directory for cd - and adds the old directory to teleport history".into());
    m.insert("help.cd.example3".into(), "cd ## Go to the home directory".into());
    m.insert("help.cd.example4".into(), "cd src/main.rs ## Go to src, the parent of the file".into());
    m.insert("help.cd.example5".into(), "cd - ## Return to the previous directory".into());
    m.insert("help.cd.example6".into(), "cd src ; cd - ## Go to src, then back".into());
}
