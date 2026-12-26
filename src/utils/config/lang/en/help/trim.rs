use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.trim.title".into(), "TRIM COMMAND:".into());

    m.insert(
        "help.trim.usage".into(),
        "trim <pattern> [text] ## Remove every occurrence of <pattern> (text or piped input)"
            .into(),
    );

    m.insert(
        "help.trim.example1".into(),
        "echo nice ... bro ... | trim \" ...\" ## Strip a pattern from piped text (inline: trim \" ...\" \"nice ... bro ...\")".into(),
    );
    m.insert("help.trim.note".into(), "Inline form: trim <pattern> <text>. Piped form: every argument is a pattern. Matching is plain substring and case-sensitive; ANSI escapes are stripped first.".into());
    m.insert("help.trim.example2".into(), "trim \" (copy)\" \"report (copy).pdf\" ## Remove text inline".into());
    m.insert("help.trim.example3".into(), "gs TODO | trim \"- \" \"[ ]\" ## Piped mode: all arguments are patterns".into());
    m.insert("help.trim.example4".into(), "echo \"[info] ready\" | trim \"[info] \" ## Strip a prefix from piped text".into());
}
