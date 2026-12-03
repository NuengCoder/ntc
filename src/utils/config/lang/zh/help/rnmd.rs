use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmd.title".into(), "RNMD 命令：".into());

    m.insert(
        "help.rnmd.usage".into(),
        "rnmd <旧名称|模式> <新名称|模式> [-f] ## 重命名目录（旧名是模式时新名也须是模式）".into(),
    );

    m.insert(
        "help.rnmd.example1".into(),
        "rnmd src lib ## 重命名目录".into(),
    );

    m.insert(
        "help.rnmd.example2".into(),
        "rnmd *.old *.new ## 用模式批量重命名目录".into(),
    );
}
