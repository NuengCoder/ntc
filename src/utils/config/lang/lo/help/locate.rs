use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.locate.title".into(), "LOCATE ຄຳສັ່ງ:".into());

    m.insert(
        "help.locate.usage".into(),
        "locate <pattern> [-d <n>] [--no-fuzzy] ## ຄົ້ນຫາທັງໄຟລ໌ ແລະ ໄດເຣັກທໍຣີ".into(),
    );

    m.insert(
        "help.locate.example1".into(),
        "locate README ## ຄົ້ນຫາໄຟລ໌ & ໄດເຣັກທໍຣີທີ່ມີ 'README'".into(),
    );
    m.insert("help.locate.example2".into(), "locate main -d 5 ## ຄົ້ນຫາໄດ້ເຖິງ 5 ລະດັບເລິກ".into());
    m.insert("help.locate.example3".into(), "locate main --no-fuzzy ## ສະເພາະ/ບາງສ່ວນເທົ່ານັ້ນ".into());
}
