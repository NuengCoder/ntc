use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("ranfile.hidden_targets".into(), "  not for {}: {}".into());

    m.insert(
        "ranfile.available_title".into(),
        "Available targets:".into(),
    );

    m.insert("ranfile.depends_on".into(), " ─> depends on: ".into());

    m.insert("ranfile.on_good".into(), "    on success: {}".into());

    m.insert("ranfile.on_bad".into(), "    on failure: {}".into());

    m.insert("ranfile.env_title".into(), "Environment variables:".into());

    m.insert(
        "ranfile.runner.hint".into(),
        "Run {} to see available targets.".into(),
    );
}
