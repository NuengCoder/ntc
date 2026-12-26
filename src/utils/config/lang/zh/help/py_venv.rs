use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.py_venv.title".into(), "Python命令：".into());

    m.insert(
        "help.py_venv.activate".into(),
        "py_venv ## 激活Python虚拟环境（自动检测）".into(),
    );

    m.insert(
        "help.py_venv.activate_path".into(),
        "py_venv <路径> ## 激活指定venv路径".into(),
    );

    m.insert(
        "help.py_venv.example1".into(),
        "py_venv ## 自动激活 Python 虚拟环境".into(),
    );

    m.insert(
        "help.py_venv.example2".into(),
        "py_venv .venv ## 激活指定虚拟环境".into(),
    );
    m.insert("help.py_venv.note".into(), "自动检测在当前文件夹中查找虚拟环境； <path> 选择特定的一个。".into());
}
