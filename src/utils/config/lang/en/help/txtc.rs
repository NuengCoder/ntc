use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.txtc.title".into(), "TXTC COMMAND:".into());

    m.insert(
        "help.txtc.usage".into(),
        "txtc [--head N|--tail N|--betw A[:B]] [--line|--no-line] <file> ## Copy file content to clipboard (--betw accepts the same forms as betw; line numbers on/off)"
            .into(),
    );

    m.insert(
        "help.txtc.example1".into(),
        "txtc main.rs ## Copy main.rs to the clipboard".into(),
    );
    m.insert("help.txtc.example2".into(), "txtc main.rs --head 30 ## Copy the first 30 lines".into());
    m.insert("help.txtc.example3".into(), "txtc --betw 10:20 main.rs ## Copy lines 10-20".into());
    m.insert("help.txtc.example4".into(), "txtc main.rs --no-line ## Copy without line numbers".into());
}
