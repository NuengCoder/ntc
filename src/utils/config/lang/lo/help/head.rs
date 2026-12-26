use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.head.title".into(), "HEAD ຄຳສັ່ງ:".into());

    m.insert(
        "help.head.usage".into(),
        "head [N] [file] ## ສະແດງ N ແຖວທຳອິດ (ຄ່າເລີ່ມຕົ້ນ 10)".into(),
    );

    m.insert(
        "help.head.example1".into(),
        "head 20 app.log ## 20 ແຖວທຳອິດຂອງໄຟລ໌ (ຫຼື input ທີ່ pipe ເຂົ້າມາ)".into(),
    );
    m.insert("help.head.note".into(), "ອາກິວເມັນໄຟລ໌ທີ່ລະບຸຊັດເຈນມີສິດກວ່າຂໍ້ມູນຈາກທໍ່; ຄ່າເລີ່ມຕົ້ນແມ່ນ 10 ແຖວ.".into());
    m.insert("help.head.example2".into(), "head app.log ## 10 ແຖວທຳອິດຂອງໄຟລ໌".into());
    m.insert("help.head.example3".into(), "gs TODO | head 5 ## 5 ທໍາອິດທີ່ກົງກັນຈາກທໍ່".into());
    m.insert("help.head.example4".into(), "head 3 < app.log ## 3 ແຖວທຳອິດຈາກການປ້ອນຂໍ້ມູນທີ່ຖືກປ່ຽນເສັ້ນທາງ".into());
}
