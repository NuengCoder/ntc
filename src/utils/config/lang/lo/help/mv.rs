use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mv.title".into(), "MV ຄຳສັ່ງ:".into());

    m.insert(
        "help.mv.usage".into(),
        "mv <src|@tp> <dst|@tp> [-f] ## ຍ້າຍ/ປ່ຽນຊື່ໄຟລ໌ຫຼືໄດເຣັກທໍຣີ".into(),
    );

    m.insert(
        "help.mv.example1".into(),
        "mv old.txt new.txt ## ປ່ຽນຊື່ໄຟລ໌".into(),
    );
    m.insert("help.mv.usage_dir".into(), "mv <src> <existing_dir>/ [-f] ## ຍ້າຍເຂົ້າໄປໃນໂຟນເດີແລະຮັກສາຊື່ແຫຼ່ງ".into());
    m.insert("help.mv.usage_pattern".into(), "mv <pattern> <dir> [-f] ## ຍ້າຍໄຟລ໌ທີ່ກົງກັນ (ໄຟລ໌ເທົ່ານັ້ນ; ໂຟນເດີທີ່ສ້າງຂຶ້ນຖ້າບໍ່ມີ)".into());
    m.insert("help.mv.note".into(), "ທັງສອງຕົວປະຕິບັດການຍອມຮັບເສັ້ນທາງ @tp. -f ຂຽນທັບເປົ້າໝາຍທີ່ມີຢູ່ແລ້ວ. ຂ້າມອຸປະກອນຍ້າຍສຳເນົາແລ້ວລຶບ.".into());
    m.insert("help.mv.example2".into(), "mv report.pdf docs/ ## ຍ້າຍໄຟລ໌ເຂົ້າໄປໃນໂຟນເດີ".into());
    m.insert("help.mv.example3".into(), "mv src/ archive/ ## ຍ້າຍໂຟນເດີ".into());
    m.insert("help.mv.example4".into(), "mv *.log logs/ ## ຍ້າຍທຸກໄຟລ໌ .log ເຂົ້າໄປໃນ logs/".into());
    m.insert("help.mv.example5".into(), "mv @web/index.html @docs -f ## ຍ້າຍຈາກຈຸດບັນທຶກ ແລະຂຽນທັບ".into());
}
