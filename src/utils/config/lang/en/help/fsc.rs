use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fsc.title".into(), "FSC COMMAND:".into());

    m.insert(
        "help.fsc.usage".into(),
        "fsc <pattern> [-d <n>] [-c|--care] [--no-fuzzy] ## Search files, pick one to display & optionally copy".into(),
    );

    m.insert(
        "help.fsc.example1".into(),
        "fsc config ## Find a matching file and display it".into(),
    );
    m.insert("help.fsc.example2".into(), "fsc main.rs -d 3 ## Search and display a match".into());
    m.insert("help.fsc.example3".into(), "fsc main --no-fuzzy ## Exact/partial only".into());
}
