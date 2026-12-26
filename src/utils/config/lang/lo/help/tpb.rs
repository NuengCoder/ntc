use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.tpb.title".into(), "TPB ຄຳສັ່ງ:".into());

    m.insert(
        "help.tpb.usage".into(),
        "tpb ## Teleport ກັບໄປຕຳແໜ່ງກ່ອນໜ້າ (undo tp)".into(),
    );

    m.insert(
        "help.tpb.history".into(),
        "tpb history ## ສະແດງ teleport navigation history".into(),
    );

    m.insert(
        "help.tpb.clear".into(),
        "tpb clear ## ລຶບ teleport history".into(),
    );

    m.insert("help.tpb.example1".into(), "tpb ## ກັບໄປຕຳແໜ່ງກ່ອນໜ້າ".into());
    m.insert("help.tpb.note".into(), "tp jump, cd to ແລະການກະໂດດດ້ວຍ @name ທັງໝົດຈະຖືກເພີ່ມໃສ່ປະຫວັດນີ້.".into());
    m.insert("help.tpb.example2".into(), "tpb history ## ສະແດງປະຫວັດການນໍາທາງ teleport".into());
    m.insert("help.tpb.example3".into(), "tpb clear ## ລ້າງປະຫວັດ teleport".into());
}
