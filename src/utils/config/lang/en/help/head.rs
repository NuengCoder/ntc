use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.head.title".into(), "HEAD COMMAND:".into());

    m.insert(
        "help.head.usage".into(),
        "head [N] [file] ## Print the first N lines (default 10)".into(),
    );

    m.insert(
        "help.head.example1".into(),
        "head 20 app.log ## First 20 lines of a file (or piped input)".into(),
    );
    m.insert("help.head.note".into(), "An explicit file argument wins over piped input; default is 10 lines.".into());
    m.insert("help.head.example2".into(), "head app.log ## First 10 lines of a file".into());
    m.insert("help.head.example3".into(), "gs TODO | head 5 ## First 5 matches from a pipe".into());
    m.insert("help.head.example4".into(), "head 3 < app.log ## First 3 lines from redirected input".into());
}
