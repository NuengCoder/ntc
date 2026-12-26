use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.tail.title".into(), "TAIL ຄຳສັ່ງ:".into());

    m.insert(
        "help.tail.usage".into(),
        "tail [N] [file] ## ສະແດງ N ແຖວສຸດທ້າຍ (ຄ່າເລີ່ມຕົ້ນ 10)".into(),
    );

    m.insert(
        "help.tail.example1".into(),
        "tail 20 app.log ## 20 ແຖວສຸດທ້າຍຂອງ app.log".into(),
    );
    m.insert("help.tail.note".into(), "ອາກິວເມັນໄຟລ໌ທີ່ລະບຸຊັດເຈນມີສິດກວ່າຂໍ້ມູນຈາກທໍ່; ຄ່າເລີ່ມຕົ້ນແມ່ນ 10 ແຖວ.".into());
    m.insert("help.tail.example2".into(), "tail app.log ## 10 ແຖວສຸດທ້າຍຂອງໄຟລ໌".into());
    m.insert("help.tail.example3".into(), "gs error | tail 10 ## 10 ນັດສຸດທ້າຍຈາກທໍ່".into());
    m.insert("help.tail.example4".into(), "tail 5 < app.log ## ສຸດທ້າຍ 5 ແຖວຈາກການປ້ອນຂໍ້ມູນທີ່ຖືກປ່ຽນເສັ້ນທາງ".into());
}
