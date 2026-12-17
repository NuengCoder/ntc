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
}
