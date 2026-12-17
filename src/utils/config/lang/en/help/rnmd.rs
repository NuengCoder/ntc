use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmd.title".into(), "RNMD COMMAND:".into());

    m.insert(
        "help.rnmd.usage".into(),
        "rnmd <old|pattern> <new|pattern> [-f] | rnmd -s \" \" -rp \"_\" [-e|--ext mp3,mp4] ## Rename one or many directories ('*' keeps the text it captured; the flags replace text in names)".into(),
    );

    m.insert(
        "help.rnmd.example1".into(),
        "rnmd src lib ## Rename a directory".into(),
    );

    m.insert(
        "help.rnmd.example2".into(),
        "rnmd *.old *.new ## Bulk rename directories with a pattern".into(),
    );
}
