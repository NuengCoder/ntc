use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.back.title".into(), "BACK COMMAND:".into());

    m.insert(
        "help.back.usage".into(),
        "back [n] ## Go back to parent directory (or n levels)".into(),
    );

    m.insert(
        "help.back.example1".into(),
        "back ## Go back to parent directory".into(),
    );
    m.insert("help.back.usage_n".into(), "back <n> ## Go up n directory levels".into());
    m.insert("help.back.note".into(), "back moves to filesystem parent directories; tpb returns to the previous teleport location".into());
    m.insert("help.back.example2".into(), "back 2 ## Go up two directory levels".into());
}
