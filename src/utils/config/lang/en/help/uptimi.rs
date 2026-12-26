use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.uptimi.title".into(), "UPTIMI COMMAND:".into());

    m.insert(
        "help.uptimi.usage".into(),
        "uptimi ## Show current time, system uptime and load average".into(),
    );

    m.insert(
        "help.uptimi.example1".into(),
        "uptimi ## Show how long the system has been running".into(),
    );
    m.insert("help.uptimi.note".into(), "Named uptimi so it does not clash with the system uptime command.".into());
}
