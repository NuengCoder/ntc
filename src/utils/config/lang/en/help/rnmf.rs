use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmf.title".into(), "RNMF COMMAND:".into());

    m.insert(
        "help.rnmf.usage".into(),
        "rnmf <old|pattern> <new|pattern> [-f] | rnmf -s \" \" -rp \"_\" [-e|--ext mp3,mp4] ## Rename one or many files ('*' keeps the text it captured; the flags replace text in names)"
            .into(),
    );

    m.insert(
        "help.rnmf.example1".into(),
        "rnmf a.txt b.txt ## Rename a file".into(),
    );

    m.insert(
        "help.rnmf.example2".into(),
        "rnmf *.ntc.ral *.ntc_ral ## Bulk rename: '*' keeps the same text".into(),
    );
    m.insert("help.rnmf.usage_flags".into(), "rnmf -s <text> -rp <text> [-e|--ext mp3,mp4] [-f] ## Replace text in matched file names".into());
    m.insert("help.rnmf.note".into(), "-s is the search text, -rp the replacement, -e limits extensions, -f overwrites. A pattern rename needs '*' in the new name.".into());
    m.insert("help.rnmf.example3".into(), "rnmf a.txt b.txt -f ## Overwrite an existing file".into());
    m.insert("help.rnmf.example4".into(), "rnmf -s \" \" -rp \"_\" -e mp3,mp4 ## Replace spaces in media names".into());
    m.insert("help.rnmf.example5".into(), "rnmf *.old *.new -f ## Bulk rename and overwrite targets".into());
}
