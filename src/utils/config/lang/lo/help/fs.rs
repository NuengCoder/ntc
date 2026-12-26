use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.fs.title".into(), "FS ຄຳສັ່ງ:".into());

    m.insert(
        "help.fs.usage".into(),
        "fs <pattern> [-d <n>] [--no-fuzzy] ## ຄົ້ນຫາໄຟລ໌ຕາມຊື່ (fuzzy fallback ເວັ້ນເສຍແຕ່ໃສ່ --no-fuzzy)"
            .into(),
    );

    m.insert("help.fs.example1".into(), "fs *.rs ## ຊອກຫາໄຟລ໌ .rs".into());
    m.insert("help.fs.example2".into(), "fs main.c -d 5 ## ຄົ້ນຫາໄດ້ເຖິງ 5 ລະດັບເລິກ".into());
    m.insert("help.fs.example3".into(), "fs main ## ການແຂ່ງຂັນບາງສ່ວນ: main_helper.c ແລະອື່ນໆ.".into());
    m.insert("help.fs.example4".into(), "fs main --no-fuzzy ## ສະເພາະ/ບາງສ່ວນເທົ່ານັ້ນ".into());
}
