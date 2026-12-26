use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.tail.title".into(), "TAIL COMMAND:".into());

    m.insert(
        "help.tail.usage".into(),
        "tail [N] [file] ## Print the last N lines (default 10)".into(),
    );

    m.insert(
        "help.tail.example1".into(),
        "tail 20 app.log ## Last 20 lines of app.log".into(),
    );
    m.insert("help.tail.note".into(), "An explicit file argument wins over piped input; default is 10 lines.".into());
    m.insert("help.tail.example2".into(), "tail app.log ## Last 10 lines of a file".into());
    m.insert("help.tail.example3".into(), "gs error | tail 10 ## Last 10 matches from a pipe".into());
    m.insert("help.tail.example4".into(), "tail 5 < app.log ## Last 5 lines from redirected input".into());
}
