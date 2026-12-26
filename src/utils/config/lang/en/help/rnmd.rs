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
    m.insert("help.rnmd.usage_flags".into(), "rnmd -s <text> -rp <text> [-f] ## Replace text in matched folder names".into());
    m.insert("help.rnmd.note".into(), "-s is the search text, -rp the replacement, -f overwrites. A pattern rename needs '*' in the new name.".into());
    m.insert("help.rnmd.example3".into(), "rnmd *.old *.new -f ## Bulk rename and overwrite targets".into());
    m.insert("help.rnmd.example4".into(), "rnmd -s \" \" -rp \"_\" ## Replace spaces in folder names".into());
    m.insert("help.rnmd.example5".into(), "rnmd @web/build @web/dist ## Rename a folder in a savepoint".into());
}
