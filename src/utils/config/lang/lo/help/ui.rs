use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ui.title".into(), "UI ຄຳສັ່ງ:".into());

    m.insert(
        "help.ui.usage".into(),
        "ui [normal|modern] ## ສະແດງ ຫຼື ຕັ້ງໂໝດ UI (normal ໃຊ້ ASCII ງ່າຍໆ; modern ໃຊ້ອັກສອນວາດກອບ)"
            .into(),
    );

    m.insert(
        "help.ui.example1".into(),
        "ui normal ## ປ່ຽນເປັນ UI ແບບ ASCII ງ່າຍໆ".into(),
    );

    m.insert(
        "help.ui.example2".into(),
        "ui modern ## ປ່ຽນເປັນ UI ແບບວາດກອບເຕັມຮູບແບບ".into(),
    );
    m.insert("help.ui.example3".into(), "ui ## ສະແດງຮູບແບບ UI ໃນປັດຈຸບັນ".into());
}
