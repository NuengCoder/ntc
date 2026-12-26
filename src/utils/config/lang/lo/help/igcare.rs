use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.igcare.title".into(), "ຄຳສັ່ງ IGCARE:".into());

    m.insert(
        "help.igcare.export_all".into(),
        "igcare export --all <n> ## ສົ່ງອອກການຕັ້ງຄ່າທັງໝົດໄປຍັງ <name>.ntc.igcare".into(),
    );

    m.insert(
        "help.igcare.export_select".into(),
        "igcare export --select <n> ## ເລືອກປະເພດເພື່ອສົ່ງອອກ".into(),
    );

    m.insert(
        "help.igcare.import".into(),
        "igcare import <file> ## ນຳເຂົ້າການຕັ້ງຄ່າຈາກໄຟລ໌ .ntc.igcare / .ntc_igcare".into(),
    );

    m.insert(
        "help.igcare.make".into(),
        "igcare make [name] ## ສ້າງ igcare template ໃນ CWD".into(),
    );

    m.insert(
        "help.igcare.example1".into(),
        "igcare make ## ສ້າງ template igcare".into(),
    );
    m.insert("help.igcare.example2".into(), "igcare export --all rules ## ສົ່ງອອກການຕັ້ງຄ່າທັງໝົດໄປຍັງ rules.ntc.igcare".into());
    m.insert("help.igcare.example3".into(), "igcare export --select rules ## ເລືອກໝວດໝູ່ເພື່ອສົ່ງອອກ".into());
    m.insert("help.igcare.example4".into(), "igcare import rules.ntc.igcare ## ນໍາເຂົ້າການຕັ້ງຄ່າ".into());
    m.insert("help.igcare.example5".into(), "igcare make rules ## ສ້າງແມ່ແບບຢູ່ບ່ອນນີ້".into());
}
