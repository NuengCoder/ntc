use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.init.title".into(), "INIT ຄຳສັ່ງ:".into());

    m.insert(
        "help.init.usage".into(),
        "init [ran|local|opencode|project] [-f|--force] ## ເລີ່ມຕົ້ນໄຟລ໌ໂປຣເຈັກ (NTCRANFILE, ntconfig.toml, .opencode/, ໂຄງຮ່າງໂປຣເຈັກ)".into(),
    );

    m.insert(
        "help.init.example1".into(),
        "init ran ## ສ້າງ NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.init.example2".into(),
        "init project my-app --no lc,oc,docker ## scaffold ໂຄງການໂດຍບໍ່ສ້າງ LICENSE, OpenCode, Docker"
            .into(),
    );
    m.insert("help.init.example3".into(), "init local ## ສ້າງ ntconfig.toml".into());
    m.insert("help.init.example4".into(), "init opencode ## ສ້າງໂຄງຮ່າງ .opencode/".into());
    m.insert("help.init.example5".into(), "init project my-app --lang rust --license MIT --no docker,oc ## ຕົວເລືອກໂຄງການເຕັມ".into());
}
