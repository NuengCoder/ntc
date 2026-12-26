use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fsc.title".into(), "FSC ຄຳສັ່ງ:".into());

    m.insert(
        "help.fsc.usage".into(),
        "fsc <pattern> [-d <n>] [-c|--care] [--no-fuzzy] ## ຄົ້ນຫາໄຟລ໌, ເລືອກເພື່ອສະແດງ ແລະ ສຳເນົາໄດ້"
            .into(),
    );

    m.insert(
        "help.fsc.example1".into(),
        "fsc config ## ຄົ້ນຫາໄຟລ໌ທີ່ກົງແລ້ວສະແດງ".into(),
    );
    m.insert("help.fsc.example2".into(), "fsc main.rs -d 3 ## ຄົ້ນຫາແລະສະແດງຜົນການແຂ່ງຂັນ".into());
    m.insert("help.fsc.example3".into(), "fsc main --no-fuzzy ## ສະເພາະ/ບາງສ່ວນເທົ່ານັ້ນ".into());
}
