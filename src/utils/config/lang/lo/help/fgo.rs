use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fgo.title".into(), "FGO ຄຳສັ່ງ:".into());

    m.insert(
        "help.fgo.usage".into(),
        "fgo <pattern> [-d <n>] [-c|--care] [--no-fuzzy] ## ຊອກຫາໄຟລ໌, ນຳທາງໄປ parent dir ຂອງໄຟລ໌ທີ່ເລືອກ".into(),
    );

    m.insert(
        "help.fgo.example1".into(),
        "fgo *.rs ## ຄົ້ນຫາໄຟລ໌ Rust ແລ້ວໂດດໄປຫາ".into(),
    );
    m.insert("help.fgo.example2".into(), "fgo notes.md -c ## ລວມເອົາລາຍການທີ່ຖືກລະເລີຍ".into());
    m.insert("help.fgo.example3".into(), "fgo notes --no-fuzzy ## ສະເພາະ/ບາງສ່ວນເທົ່ານັ້ນ".into());
}
