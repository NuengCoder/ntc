use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fs.title".into(), "FS COMMAND:".into());

    m.insert(
        "help.fs.usage".into(),
        "fs <pattern> [-d <n>] [--no-fuzzy] ## Search files by name (fuzzy fallback unless --no-fuzzy)".into(),
    );

    m.insert(
        "help.fs.example1".into(),
        "fs *.rs ## Find .rs files".into(),
    );
    m.insert("help.fs.example2".into(), "fs main.c -d 5 ## Search up to 5 levels deep".into());
    m.insert("help.fs.example3".into(), "fs main ## Partial match: main_helper.c etc.".into());
    m.insert("help.fs.example4".into(), "fs main --no-fuzzy ## Exact/partial only".into());
}
