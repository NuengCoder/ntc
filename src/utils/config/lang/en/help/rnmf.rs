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
}
