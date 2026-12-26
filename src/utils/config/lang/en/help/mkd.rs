use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mkd.title".into(), "MKD COMMAND:".into());

    m.insert(
        "help.mkd.usage".into(),
        "mkd <dir>[, ...] ## Create a new directory".into(),
    );

    m.insert(
        "help.mkd.example1".into(),
        "mkd src/components ## Create directories".into(),
    );
    m.insert("help.mkd.note".into(), "Nested parent folders are created automatically; an existing directory is accepted.".into());
    m.insert("help.mkd.example2".into(), "mkd assets/images assets/icons ## Create several folders".into());
    m.insert("help.mkd.example3".into(), "mkd @web/build ## Create a folder in a savepoint".into());
    m.insert("help.mkd.example4".into(), "mkd \"my project\" ## Create a folder with spaces in its name".into());
}
