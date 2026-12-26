use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cp.title".into(), "CP ຄຳສັ່ງ:".into());

    m.insert(
        "help.cp.usage".into(),
        "cp <src|@tp> <dst|@tp> [-f] ## ສຳເນົາໄຟລ໌ຫຼືໄດເຣັກທໍຣີ".into(),
    );

    m.insert(
        "help.cp.example1".into(),
        "cp file.txt backup.txt ## ສຳເນົາໄຟລ໌".into(),
    );
    m.insert("help.cp.usage_dir".into(), "cp <src> <existing_dir>/ [-f] ## ຄັດລອກໃສ່ໂຟນເດີແລະຮັກສາຊື່ແຫຼ່ງ".into());
    m.insert("help.cp.usage_pattern".into(), "cp <pattern> <dir> [-f] ## ສຳເນົາໄຟລ໌ທີ່ກົງກັນ (ໄຟລ໌ເທົ່ານັ້ນ; ໂຟນເດີທີ່ສ້າງຂຶ້ນຖ້າຂາດຫາຍໄປ)".into());
    m.insert("help.cp.note".into(), "ທັງສອງຕົວປະຕິບັດການຍອມຮັບເສັ້ນທາງ @tp. -f ຂຽນທັບເປົ້າໝາຍທີ່ມີຢູ່ແລ້ວ. ແຫຼ່ງທີ່ມາຂອງ wildcard ກົງກັບໄຟລ໌ເທົ່ານັ້ນ ແລະຕ້ອງການຈຸດຫມາຍປາຍທາງຂອງໄດເຣັກທໍຣີ.".into());
    m.insert("help.cp.example2".into(), "cp report.pdf docs/ ## ສຳເນົາໄຟລ໌ໜຶ່ງໃສ່ໂຟນເດີທີ່ມີຢູ່ແລ້ວ".into());
    m.insert("help.cp.example3".into(), "cp src/ src-backup ## ສຳເນົາໂຟນເດີ ແລະເນື້ອຫາຂອງມັນ".into());
    m.insert("help.cp.example4".into(), "cp *.py out/ ## ສຳເນົາທຸກໄຟລ໌ .py ເຂົ້າໄປໃນ out/".into());
    m.insert("help.cp.example5".into(), "cp @web/index.html @docs -f ## ສຳເນົາຈາກຈຸດບັນທຶກ ແລະຂຽນທັບ".into());
}
