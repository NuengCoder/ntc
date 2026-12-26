use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fgo.title".into(), "FGO COMMAND:".into());

    m.insert(
        "help.fgo.usage".into(),
        "fgo <pattern> [-d <n>] [-c|--care] [--no-fuzzy] ## Find files, navigate to selected file's parent dir".into(),
    );

    m.insert(
        "help.fgo.example1".into(),
        "fgo *.rs ## Find Rust files and jump to one".into(),
    );
    m.insert("help.fgo.example2".into(), "fgo notes.md -c ## Include ignored entries".into());
    m.insert("help.fgo.example3".into(), "fgo notes --no-fuzzy ## Exact/partial only".into());
}
