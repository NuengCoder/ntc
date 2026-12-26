use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.locate.title".into(), "LOCATE COMMAND:".into());

    m.insert(
        "help.locate.usage".into(),
        "locate <pattern> [-d <n>] [--no-fuzzy] ## Search both files and directories".into(),
    );

    m.insert(
        "help.locate.example1".into(),
        "locate README ## Search files & dirs for 'README'".into(),
    );
    m.insert("help.locate.example2".into(), "locate main -d 5 ## Search up to 5 levels deep".into());
    m.insert("help.locate.example3".into(), "locate main --no-fuzzy ## Exact/partial only".into());
}
