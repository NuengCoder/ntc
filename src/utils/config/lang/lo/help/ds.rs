use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ds.title".into(), "DS ຄຳສັ່ງ:".into());

    m.insert(
        "help.ds.usage".into(),
        "ds <pattern> [-d <n>] [--no-fuzzy] ## ຄົ້ນຫາໄດເຣັກທໍຣີຕາມຊື່ (--no-fuzzy ປິດການຄົ້ນຫາແບບ fuzzy)"
            .into(),
    );

    m.insert(
        "help.ds.example1".into(),
        "ds src ## ຊອກຫາໄດເຣັກທໍຣີທີ່ຊື່ 'src'".into(),
    );
    m.insert("help.ds.example2".into(), "ds src -d 3 ## ຄົ້ນຫາເຖິງ 3 ລະດັບເລິກ".into());
    m.insert("help.ds.example3".into(), "ds test ## ການຈັບຄູ່ບາງສ່ວນ: test_utils ແລະອື່ນໆ.".into());
    m.insert("help.ds.example4".into(), "ds test --no-fuzzy ## ສະເພາະ/ບາງສ່ວນເທົ່ານັ້ນ".into());
}
