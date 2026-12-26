use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.open.title".into(), "ຄຳສັ່ງ OPEN:".into());

    m.insert(
        "help.open.usage".into(),
        "open [-e|--edit] <path> ## ເປີດໄຟລ໌ໃນຕົວແກ້ໄຂ ຫຼື ໂປຣແກຣມທີ່ເໝາະ".into(),
    );

    m.insert(
        "help.open.folder".into(),
        "ໂຟນເດີເປີດໃນ nfe ຕົວເບິ່ງໄຟລ໌ຂອງ ntc (ໃຊ້ຕົວຈັດການໄຟລ໌ຂອງລະບົບເມື່ອບໍ່ມີເທີມິນັລ)".into(),
    );

    m.insert(
        "help.open.text".into(),
        "ຂໍ້ຄວາມ ຊອຣ໌ສໂຄ້ດ ແລະ ໄຟລ໌ທີ່ບໍ່ຮູ້ນາມສະກຸນເປີດໃນຕົວແກ້ໄຂ ntc (ne)".into(),
    );

    m.insert(
        "help.open.other".into(),
        "ໜ້າເວັບ ຮູບ ສຽງ ວິດີໂອ PDF ໄຟລ໌ສຳນັກງານ ໄຟລ໌ບີບອັດ ແລະ ໂປຣແກຣມເປີດດ້ວຍໂປຣແກຣມເລີ່ມຕົ້ນຂອງລະບົບ".into(),
    );

    m.insert(
        "help.open.plain".into(),
        "ໄຟລ໌ທີ່ໄບຕ໌ທຳອິດເປັນໄບນາຣີ (ໄບຕ໌ NUL) ເປີດດ້ວຍໂປຣແກຣມເລີ່ມຕົ້ນ ບໍ່ແມ່ນຕົວແກ້ໄຂ".into(),
    );

    m.insert(
        "help.open.edit".into(),
        "-e / --edit ເປີດໄຟລ໌ໃດກໍໄດ້ໃນຕົວແກ້ໄຂ ntc ລວມທັງໜ້າເວັບ ຫຼື ໄຟລ໌ສື່".into(),
    );

    m.insert(
        "help.open.bare".into(),
        "ໃສ່ເສັ້ນທາງໄດ້ໂດຍບໍ່ຕ້ອງມີຄຳສັ່ງ: `index.html` ແລະ `src/` ຈະເປີດທັນທີ".into(),
    );

    m.insert(
        "help.open.example1".into(),
        "open index.html ## ເປີດໜ້າໃນເບຣົາເຊີ".into(),
    );

    m.insert(
        "help.open.example2".into(),
        "open src/ ## ເບິ່ງໂຟນເດີໃນ nfe".into(),
    );

    m.insert(
        "help.open.example3".into(),
        "open notes.md ## ແກ້ໄຂ notes.md ໃນຕົວແກ້ໄຂ ntc".into(),
    );

    m.insert(
        "help.open.example4".into(),
        "open -e index.html ## ແກ້ໄຂໜ້າໃນຕົວແກ້ໄຂ ntc".into(),
    );
    m.insert("help.open.example5".into(), "open report.pdf ## ເປີດດ້ວຍໂປຣແກຣມເລີ່ມຕົ້ນ OS".into());
    m.insert("help.open.example6".into(), "open data.bin ## ໄຟລ໌ຖານສອງເປີດດ້ວຍໂປຣແກຣມ OS".into());
    m.insert("help.open.example7".into(), "index.html ## ເສັ້ນທາງເປົ່າເຮັດວຽກໂດຍບໍ່ມີການ 'ເປີດ'".into());
}
