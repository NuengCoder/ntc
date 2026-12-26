use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.uptimi.title".into(), "ຄຳສັ່ງ UPTIMI:".into());

    m.insert(
        "help.uptimi.usage".into(),
        "uptimi ## ສະແດງເວລາປັດຈຸບັນ, ເວລາເຮັດວຽກຂອງລະບົບ ແລະ ຄ່າໂຫຼດສະເລ່ຍ".into(),
    );

    m.insert(
        "help.uptimi.example1".into(),
        "uptimi ## ສະແດງລະຍະເວລາທີ່ລະບົບເຮັດວຽກມາ".into(),
    );
    m.insert("help.uptimi.note".into(), "ຕັ້ງຊື່ວ່າ uptimi ເພື່ອບໍ່ໃຫ້ຊົນກັບຄຳສັ່ງ uptime ຂອງລະບົບ.".into());
}
