use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.py_devenv.title".into(),
        "PY_DEACTIVATE 命令：".into(),
    );

    m.insert(
        "help.py_devenv.usage".into(),
        "py_devenv ## 停用当前虚拟环境".into(),
    );

    m.insert(
        "help.py_devenv.example1".into(),
        "py_devenv ## 停用虚拟环境".into(),
    );
}
