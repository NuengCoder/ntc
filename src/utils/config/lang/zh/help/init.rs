use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.init.title".into(), "INIT 命令：".into());

    m.insert(
        "help.init.usage".into(),
        "init [ran|local|opencode|project] [-f|--force] ## 初始化项目文件（NTCRANFILE、ntconfig.toml、.opencode/、项目骨架）".into(),
    );

    m.insert(
        "help.init.example1".into(),
        "init ran ## 初始化 NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.init.example2".into(),
        "init project my-app --no lc,oc,docker ## 不生成 LICENSE、OpenCode、Docker 的项目脚手架"
            .into(),
    );
    m.insert("help.init.example3".into(), "init local ## 创建ntconfig.toml".into());
    m.insert("help.init.example4".into(), "init opencode ## 生成 .opencode/ 骨架".into());
    m.insert("help.init.example5".into(), "init project my-app --lang rust --license MIT --no docker,oc ## 完整的项目选项".into());
}
