use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("ranfile.available_title".into(), "可用目标：".into());

    m.insert("ranfile.depends_on".into(), " ─> 依赖：".into());

    m.insert("ranfile.on_good".into(), "    成功时：{}".into());

    m.insert("ranfile.on_bad".into(), "    失败时：{}".into());

    m.insert("ranfile.env_title".into(), "环境变量：".into());

    m.insert(
        "ranfile.runner.hint".into(),
        "运行 {} 查看可用目标。".into(),
    );

    m.insert(
        "ranfile.hidden_targets".into(),
        "  不用于 {}：{}".into(),
    );
}
