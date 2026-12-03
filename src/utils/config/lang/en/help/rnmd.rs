use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmd.title".into(), "RNMD COMMAND:".into());

    m.insert(
        "help.rnmd.usage".into(),
        "rnmd <old|pattern> <new|pattern> [-f] ## Rename a directory (pattern old needs a pattern new)".into(),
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
