use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.time.bench".into(),
        "time --bench <n> <ຄຳສັ່ງ> ## ເຮັດຊ້ຳ n ຄັ້ງ ແລະ ສະແດງ min/max/mean/median".into(),
    );

    m.insert(
        "help.time.compare".into(),
        "time <ຄຳສັ່ງ A> --compare <ຄຳສັ່ງ B> [-w] ## ເຮັດທັງສອງ ແລ້ວປຽບທຽບສະຖານະອອກ ແລະ ຜົນອອກ".into(),
    );

    m.insert(
        "help.time.count".into(),
        "time --count <ໄລຍະເວລາ> ## ນັບຖອຍຫຼັງ (30, 90s, 5m, 1h30m)".into(),
    );

    m.insert(
        "help.time.example1".into(),
        "time npm run build ## ຮັບໃຊ້ຄຳສັ່ງ ແລະ ສະແດງເວລາທີ່ໃຊ້".into(),
    );

    m.insert(
        "help.time.example2".into(),
        "time --bench 10 \"cargo build\" ## ເຮັດ 10 ຄັ້ງ ແລ້ວສະແດງ min/max/mean/median".into(),
    );

    m.insert(
        "help.time.example3".into(),
        "time \"npm test\" --compare \"npm t\" ## ປຽບທຽບສອງຄຳສັ່ງ".into(),
    );

    m.insert(
        "help.time.example4".into(),
        "time --count 25m ## ນັບຖອຍຫຼັງ 25 ນາທີ".into(),
    );

    m.insert(
        "help.time.help".into(),
        "time --help ## ສະແດງຄຳແນະນຳນີ້".into(),
    );

    m.insert(
        "help.time.note".into(),
        "ຄຳສັ່ງດຳເນີນໃນໄດເຣັກທໍຣີປັດຈຸບັນ ແລະ ສາມາດເປັນຄຳສັ່ງ NTC, alias ຫຼື ຄຳສັ່ງພາຍນອກ. --compare ຈະເກັບຜົນອອກ; --bench ຈະເຮັດຄຳສັ່ງຊ້ຳ ດັ່ງນັ້ນຜົນຂ້າງຂອງກໍຈະເກີດຊ້ຳ. ກົດ Ctrl+C ເພື່ອຍົກເລີກການນັບຖອຍຫຼັງ.".into(),
    );

    m.insert(
        "help.time.run".into(),
        "time <ຄຳສັ່ງ> ## ຮັບໃຊ້ຄຳສັ່ງ ແລະ ສະແດງເວລາທີ່ໃຊ້".into(),
    );

    m.insert(
        "help.time.title".into(),
        "ຄຳສັ່ງ TIME - ຈັບເວລາ, ປຽບທຽບ ແລະ ນັບຖອຍຫຼັງ:".into(),
    );
    m.insert("help.time.example5".into(), "time --bench 3 \"gs TODO | count -l\" ## Benchmark ຄໍາສັ່ງ ntc ທໍ່".into());
}
