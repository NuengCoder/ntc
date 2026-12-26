use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ui.title".into(), "UI COMMAND:".into());

    m.insert(
        "help.ui.usage".into(),
        "ui [normal|modern] ## Show or set UI mode (normal uses simple ASCII; modern uses box-drawing characters)"
            .into(),
    );

    m.insert(
        "help.ui.example1".into(),
        "ui normal ## Switch to the simple ASCII UI".into(),
    );

    m.insert(
        "help.ui.example2".into(),
        "ui modern ## Switch to the full box-drawing UI".into(),
    );
    m.insert("help.ui.example3".into(), "ui ## Show the current UI mode".into());
}
