use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    

    m.insert(
        "help.arc.example1".into(),
        "arc create backup.zip src Cargo.toml ## Create zip".into(),
    );

    m.insert(
        "help.arc.example2".into(),
        "arc list backup.zip ## List contents".into(),
    );

    m.insert(
        "help.arc.example3".into(),
        "arc extract backup.zip restored ## Extract".into(),
    );

    

    m.insert(
        "help.arc.list".into(),
        "arc list <file> ## List archive contents".into(),
    );

    m.insert("help.arc.title".into(), "ARCHIVE COMMANDS:".into());
    m.insert("help.arc.create".into(), "arc create|zip <out.zip|tar.gz|tgz|tar> <files...> ## Create an archive (alias: zip)".into());
    m.insert("help.arc.extract".into(), "arc extract|unzip <archive> [dest] ## Extract an archive (alias: unzip)".into());
    m.insert("help.arc.note".into(), "Format comes from the output extension (.zip, .tar.gz/.tgz, .tar).".into());
    m.insert("help.arc.example4".into(), "arc create release.tar.gz dist/ README.md ## Create tar.gz".into());
    m.insert("help.arc.example5".into(), "arc list release.tar.gz ## List contents".into());
    m.insert("help.arc.example6".into(), "arc extract release.tar.gz out/ ## Extract into out/".into());
    m.insert("help.arc.example7".into(), "arc zip backup.zip src ## Alias of create".into());
    m.insert("help.arc.example8".into(), "arc unzip backup.zip ## Alias of extract".into());
}
