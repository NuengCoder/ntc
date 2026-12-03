use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmf.title".into(), "RNMF 命令：".into());

    m.insert(
        "help.rnmf.usage".into(),
        "rnmf <旧名称|模式> <新名称|模式> [-f] ## 重命名文件（旧名是模式时新名也须是模式）".into(),
    );

    m.insert(
        "help.rnmf.example1".into(),
        "rnmf a.txt b.txt ## 重命名文件".into(),
    );

    m.insert(
        "help.rnmf.example2".into(),
        "rnmf *.ntc.ral *.ntc_ral ## 批量重命名：'*' 保留原文本".into(),
    );
}
