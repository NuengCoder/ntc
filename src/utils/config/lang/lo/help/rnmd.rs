use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmd.title".into(), "RNMD ຄຳສັ່ງ:".into());

    m.insert(
        "help.rnmd.usage".into(),
        "rnmd <old|pattern> <new|pattern> [-f] | rnmd -s \" \" -rp \"_\" [-e|--ext mp3,mp4] ## ປ່ຽນຊື່ໄດເຣັກທໍຣີໜຶ່ງ ຫຼື ຫຼາຍອັນ ('*' ຮັກສາຂໍ້ຄວາມທີ່ຈັບໄດ້; flags ປ່ຽນຂໍ້ຄວາມໃນຊື່)"
            .into(),
    );

    m.insert(
        "help.rnmd.example1".into(),
        "rnmd src lib ## ປ່ຽນຊື່ໄດເຣັກທໍຣີ".into(),
    );

    m.insert(
        "help.rnmd.example2".into(),
        "rnmd *.old *.new ## ປ່ຽນຊື່ຫຼາຍໄດເຣັກທໍຣີດ້ວຍຮູບແບບ".into(),
    );
    m.insert("help.rnmd.usage_flags".into(), "rnmd -s <text> -rp <text> [-f] ## ແທນທີ່ຂໍ້ຄວາມໃນຊື່ໂຟນເດີທີ່ກົງກັນ".into());
    m.insert("help.rnmd.note".into(), "-s ແມ່ນຂໍ້ຄວາມຄົ້ນຫາ, -rp ແທນທີ່, -f overwrites. ການປ່ຽນຊື່ຮູບແບບຕ້ອງການ '*' ໃນຊື່ໃໝ່.".into());
    m.insert("help.rnmd.example3".into(), "rnmd *.old *.new -f ## ປ່ຽນຊື່ເປັນຊຸດ ແລະຂຽນທັບເປົ້າໝາຍ".into());
    m.insert("help.rnmd.example4".into(), "rnmd -s \" \" -rp \"_\" ## ແທນທີ່ຍະຫວ່າງໃນຊື່ໂຟນເດີ".into());
    m.insert("help.rnmd.example5".into(), "rnmd @web/build @web/dist ## ປ່ຽນຊື່ໂຟນເດີໃນຈຸດບັນທຶກ".into());
}
