use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.uptimi.line".into(),
        " {} up {},  load average: {}, {}, {}".into(),
    );

    m.insert("cmd.uptimi.line_no_load".into(), " {} up {}".into());
}
