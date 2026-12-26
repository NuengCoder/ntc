use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rmf.title".into(), "RMF COMMAND:".into());

    m.insert(
        "help.rmf.usage".into(),
        "rmf <file|pattern>[, ...] ## Delete files ('*' asks twice)".into(),
    );

    m.insert(
        "help.rmf.example1".into(),
        "rmf old.log ## Delete a file".into(),
    );
    m.insert("help.rmf.note".into(), "Only files match; use rmd for directories. A wildcard asks twice before deleting.".into());
    m.insert("help.rmf.example2".into(), "rmf temp.csv notes.md ## Delete several files".into());
    m.insert("help.rmf.example3".into(), "rmf *.log ## List matches, then ask twice before deleting".into());
    m.insert("help.rmf.example4".into(), "rmf \"my notes.txt\" ## Delete a file with spaces in its name".into());
    m.insert("help.rmf.example5".into(), "rmf @web/tmp.txt ## Delete a file inside a savepoint".into());
}
