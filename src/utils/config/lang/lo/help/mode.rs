use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.mode.admin".into(),
        "mode admin ## ອອກ ແລະ ເລີ່ມ ntc ໃໝ່ເປັນ Administrator".into(),
    );

    m.insert(
        "help.mode.example1".into(),
        "mode hp ## ເປີດໂໝດປະສິດທິພາບສູງ".into(),
    );

    m.insert(
        "help.mode.example2".into(),
        "mode admin ## ເລີ່ມໃໝ່ເປັນ Administrator".into(),
    );

    m.insert(
        "help.mode.hp".into(),
        "mode hp ## ເປີດໂໝດປະສິດທິພາບສູງ (ບໍ່ມີຂໍ້ຄວາມຕ້ອນຮັບ, ປ້າຍສັ້ນ, ບໍ່ມີຄຳແນະນຳຕອນບໍ່ໄດ້ໃຊ້ງານ)".into(),
    );

    m.insert(
        "help.mode.normal".into(),
        "mode normal ## ປິດໂໝດປະສິດທິພາບສູງ (Windows: ເລີ່ມໃໝ່ໂດຍບໍ່ມີ elevation)".into(),
    );

    m.insert("help.mode.title".into(), "ໂໝດ:".into());
    m.insert("help.mode.note".into(), "hp ໃຊ້ໄດ້ສະເພາະຕອນລັນ; ການຕັ້ງຄ່າ git/datetime ທີ່ບັນທຶກໄວ້ຈະກັບຄືນມາເມື່ອໃຊ້ normal. admin ຈະເປີດ ntc ໃໝ່ດ້ວຍສິດຜູ້ດູແລລະບົບເທິງ Windows.".into());
    m.insert("help.mode.example3".into(), "mode normal ## ກັບຄືນສູ່ໂໝດປົກກະຕິ".into());
}
