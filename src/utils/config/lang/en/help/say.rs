use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.say.title".into(), "SAY COMMAND:".into());

    m.insert(
        "help.say.usage".into(),
        "say <text> [--loop N] [-n|-t] ## Print text (no file redirect)".into(),
    );

    m.insert(
        "help.say.example1".into(),
        "say \"hello\" ## Print text".into(),
    );
    m.insert("help.say.note".into(), "Default repeats go on separate lines; -t puts repeats on one line; --loop maximum is 10000.".into());
    m.insert("help.say.example2".into(), "say warning --loop 3 ## Print the line three times".into());
    m.insert("help.say.example3".into(), "say ready --loop 3 -t ## Repeat on one line: ready ready ready".into());
    m.insert("help.say.example4".into(), "gs TODO | say ## Echo piped input".into());
}
