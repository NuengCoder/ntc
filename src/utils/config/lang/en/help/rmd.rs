use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rmd.title".into(), "RMD COMMAND:".into());

    m.insert(
        "help.rmd.usage".into(),
        "rmd <dir>[, ...] ## Delete directories; wildcards delete every match after confirmation"
            .into(),
    );

    m.insert(
        "help.rmd.example1".into(),
        "rmd build ## Delete the build directory".into(),
    );
    m.insert("help.rmd.note".into(), "Only directories match; a wildcard asks before deleting anything.".into());
    m.insert("help.rmd.example2".into(), "rmd dist coverage ## Delete several folders".into());
    m.insert("help.rmd.example3".into(), "rmd old_* ## List matching folders, then ask for confirmation".into());
    m.insert("help.rmd.example4".into(), "rmd @web/cache ## Delete a folder in a savepoint".into());
}
