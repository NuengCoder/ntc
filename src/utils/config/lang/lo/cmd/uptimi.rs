use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.uptimi.line".into(),
        " {} ເຮັດວຽກມາ {} ແລ້ວ, ຄ່າໂຫຼດສະເລ່ຍ: {}, {}, {}".into(),
    );

    m.insert("cmd.uptimi.line_no_load".into(), " {} ເຮັດວຽກມາ {}".into());
}
