use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmd.title".into(), "RNMD ຄຳສັ່ງ:".into());

    m.insert(
        "help.rnmd.usage".into(),
        "rnmd <old|pattern> <new|pattern> [-f] ## ປ່ຽນຊື່ໄດເຣັກທໍຣີ (ຖ້າເກົ່າເປັນຮູບແບບ ໃໝ່ຕ້ອງເປັນຮູບແບບດ້ວຍ)"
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
