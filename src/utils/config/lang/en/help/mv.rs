use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mv.title".into(), "MV COMMAND:".into());

    m.insert(
        "help.mv.usage".into(),
        "mv <src|@tp|pattern> <dst|@tp> [-f] ## Move/rename file or dir (pattern src needs a dir dst)".into(),
    );

    m.insert(
        "help.mv.example1".into(),
        "mv old.txt new.txt ## Rename a file".into(),
    );
    m.insert("help.mv.usage_dir".into(), "mv <src> <existing_dir>/ [-f] ## Move into a folder and keep the source name".into());
    m.insert("help.mv.usage_pattern".into(), "mv <pattern> <dir> [-f] ## Move matching files (files only; folder created if missing)".into());
    m.insert("help.mv.note".into(), "Both operands accept @tp paths. -f overwrites existing targets. Cross-device moves copy then delete.".into());
    m.insert("help.mv.example2".into(), "mv report.pdf docs/ ## Move a file into a folder".into());
    m.insert("help.mv.example3".into(), "mv src/ archive/ ## Move a folder".into());
    m.insert("help.mv.example4".into(), "mv *.log logs/ ## Move every .log file into logs/".into());
    m.insert("help.mv.example5".into(), "mv @web/index.html @docs -f ## Move from a savepoint and overwrite".into());
}
