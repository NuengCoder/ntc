use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.category.title".into(), "Command groups".into());
    m.insert(
        "help.category.footer".into(),
        "Type 'help <command>' for details, 'help --all' for the full reference.".into(),
    );
    m.insert("help.category.network".into(), "NETWORK & WEB:".into());
    m.insert("help.category.navigation".into(), "NAVIGATION & PATHS:".into());
    m.insert("help.category.files".into(), "FILES & DIRECTORIES:".into());
    m.insert("help.category.search".into(), "SEARCH & QUERY:".into());
    m.insert("help.category.text".into(), "TEXT & DATA:".into());
    m.insert("help.category.project".into(), "PROJECT & DEVTOOLS:".into());
    m.insert("help.category.system".into(), "SYSTEM & CONFIG:".into());
    m.insert("help.category.security".into(), "SECURITY & VAULT:".into());
    m.insert("help.category.shell".into(), "SHELL & HELP:".into());
}
