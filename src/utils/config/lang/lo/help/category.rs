use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.category.title".into(), "ກຸ່ມຄຳສັ່ງ".into());
    m.insert(
        "help.category.footer".into(),
        "ພິມ 'help <ຄຳສັ່ງ>' ເພື່ອເບິ່ງລາຍລະອຽດ, 'help --all' ເພື່ອເບິ່ງທັງໝົດ.".into(),
    );
    m.insert("help.category.network".into(), "ເຄືອຂ່າຍ ແລະ ເວັບ:".into());
    m.insert("help.category.navigation".into(), "ນຳທາງ ແລະ ເສັ້ນທາງ:".into());
    m.insert("help.category.files".into(), "ໄຟລ໌ ແລະ ໄດເຣັກທໍຣີ:".into());
    m.insert("help.category.search".into(), "ຄົ້ນຫາ ແລະ ສອບຖາມ:".into());
    m.insert("help.category.text".into(), "ຂໍ້ຄວາມ ແລະ ຂໍ້ມູນ:".into());
    m.insert("help.category.project".into(), "ໂຄງການ ແລະ ເຄື່ອງມືພັດທະນາ:".into());
    m.insert("help.category.system".into(), "ລະບົບ ແລະ ການຕັ້ງຄ່າ:".into());
    m.insert("help.category.security".into(), "ຄວາມປອດໄພ ແລະ ຕູ້ເກັບລະຫັດ:".into());
    m.insert("help.category.shell".into(), "ເຊລ ແລະ ການຊ່ວຍເຫຼືອ:".into());
}
