use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.mkd.title".into(), "MKD ຄຳສັ່ງ:".into());

    m.insert(
        "help.mkd.usage".into(),
        "mkd <dir>[, ...] ## ສ້າງໄດເຣັກທໍຣີໃໝ່".into(),
    );

    m.insert(
        "help.mkd.example1".into(),
        "mkd src/components ## ສ້າງໄດເຣັກທໍຣີ".into(),
    );
    m.insert("help.mkd.note".into(), "ໂຟນເດີພໍ່ແມ່ຫຼາຍຊັ້ນຖືກສ້າງຂຶ້ນໂດຍອັດຕະໂນມັດ; ໄດເຣັກທໍຣີທີ່ມີຢູ່ແລ້ວຖືກຍອມຮັບ.".into());
    m.insert("help.mkd.example2".into(), "mkd assets/images assets/icons ## ສ້າງໂຟນເດີຫຼາຍ".into());
    m.insert("help.mkd.example3".into(), "mkd @web/build ## ສ້າງໂຟນເດີໃນຈຸດບັນທຶກ".into());
    m.insert("help.mkd.example4".into(), "mkd \"my project\" ## ສ້າງໂຟນເດີທີ່ມີຊ່ອງຫວ່າງໃນຊື່ຂອງມັນ".into());
}
