use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.tutorial.title".into(), "TUTORIAL COMMAND:".into());

    m.insert(
        "help.tutorial.usage".into(),
        "tutorial [lesson] ## Guided hands-on lessons in a sandbox (tutorial list shows them all)"
            .into(),
    );

    m.insert(
        "help.tutorial.example1".into(),
        "tutorial ## Start interactive tutorial".into(),
    );
    m.insert("help.tutorial.example2".into(), "tutorial list ## List every lesson and its token".into());
    m.insert("help.tutorial.example3".into(), "tutorial <lesson> ## Start one lesson by token".into());
}
