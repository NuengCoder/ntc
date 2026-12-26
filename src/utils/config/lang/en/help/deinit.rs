use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.deinit.title".into(), "DEINIT COMMAND:".into());

    m.insert(
        "help.deinit.usage".into(),
        "deinit [ran|local|opencode] ## Remove project files (asks before each removal)".into(),
    );

    m.insert(
        "help.deinit.example1".into(),
        "deinit ran ## Remove NTCRANFILE.toml".into(),
    );
    m.insert("help.deinit.note".into(), "Every removal asks for confirmation.".into());
    m.insert("help.deinit.example2".into(), "deinit local ## Remove ntconfig.toml".into());
    m.insert("help.deinit.example3".into(), "deinit opencode ## Remove .opencode/".into());
}
