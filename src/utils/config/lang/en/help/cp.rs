use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cp.title".into(), "CP COMMAND:".into());

    m.insert(
        "help.cp.usage".into(),
        "cp <src|@tp|pattern> <dst|@tp> [-f] ## Copy file or dir (pattern src needs a dir dst)"
            .into(),
    );

    m.insert(
        "help.cp.example1".into(),
        "cp file.txt backup.txt ## Copy a file".into(),
    );
    m.insert("help.cp.usage_dir".into(), "cp <src> <existing_dir>/ [-f] ## Copy into a folder and keep the source name".into());
    m.insert("help.cp.usage_pattern".into(), "cp <pattern> <dir> [-f] ## Copy matching files (files only; folder created if missing)".into());
    m.insert("help.cp.note".into(), "Both operands accept @tp paths. -f overwrites existing targets. A wildcard source matches files only and needs a directory destination.".into());
    m.insert("help.cp.example2".into(), "cp report.pdf docs/ ## Copy one file into an existing folder".into());
    m.insert("help.cp.example3".into(), "cp src/ src-backup ## Copy a folder and its contents".into());
    m.insert("help.cp.example4".into(), "cp *.py out/ ## Copy every .py file into out/".into());
    m.insert("help.cp.example5".into(), "cp @web/index.html @docs -f ## Copy from a savepoint and overwrite".into());
}
