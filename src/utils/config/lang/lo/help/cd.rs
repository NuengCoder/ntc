use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cd.title".into(), "CD ຄຳສັ່ງ:".into());

    m.insert(
        "help.cd.usage".into(),
        "cd <path|file> ## ນຳທາງໄປໄດເຣັກທໍຣີ (ໄຟລ໌ຈະໄປ parent ຂອງມັນ)".into(),
    );

    m.insert(
        "help.cd.cd_tp".into(),
        "cd to <tp_name> ## Teleport ໄປຈຸດທີ່ບັນທຶກໄວ້".into(),
    );

    m.insert(
        "help.cd.example1".into(),
        "cd src ## ນຳທາງໄປທີ່ໄດເຣັກທໍຣີ src".into(),
    );

    m.insert(
        "help.cd.example2".into(),
        "cd to web ## Teleport ໄປຈຸດບັນທຶກ 'web'".into(),
    );
    m.insert("help.cd.usage_home".into(), "cd ## ໄປທີ່ໄດເຣັກທໍຣີເຮືອນ".into());
    m.insert("help.cd.usage_prev".into(), "cd - ## ສະຫຼັບກັບໄປຫາໄດເຣັກທໍຣີທີ່ຜ່ານມາ".into());
    m.insert("help.cd.note".into(), "cd ຈື່ຈຳໄດເຣັກທໍຣີກ່ອນໜ້າສຳລັບ cd - ແລະເພີ່ມໄດເຣັກທໍຣີເກົ່າເຂົ້າໃນປະຫວັດ teleport.".into());
    m.insert("help.cd.example3".into(), "cd ## ໄປທີ່ໄດເຣັກທໍຣີເຮືອນ".into());
    m.insert("help.cd.example4".into(), "cd src/main.rs ## ໄປທີ່ src, ພໍ່ແມ່ຂອງໄຟລ໌".into());
    m.insert("help.cd.example5".into(), "cd - ## ກັບໄປທີ່ໄດເຣັກທໍຣີທີ່ຜ່ານມາ".into());
    m.insert("help.cd.example6".into(), "cd src ; cd - ## ໄປທີ່ src, ຈາກນັ້ນກັບຄືນ".into());
}
