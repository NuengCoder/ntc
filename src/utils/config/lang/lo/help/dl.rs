use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.dl.title".into(), "DL ຄຳສັ່ງ:".into());

    m.insert(
        "help.dl.usage".into(),
        "dl <url> [-o <file>] ## ດາວໂຫຼດໄຟລ໌ພ້ອມສະແດງຄວາມຄືບໜ້າ".into(),
    );

    m.insert(
        "help.dl.example1".into(),
        "dl https://example.com/file.zip ## ດາວໂຫຼດພ້ອມ progress".into(),
    );
    m.insert("help.dl.usage_resume".into(), "dl <url> --resume ## ເລີ່ມຕົ້ນແລະສືບຕໍ່ການດາວໂຫຼດຂັ້ນຕອນ".into());
    m.insert("help.dl.usage_resume_pick".into(), "dl --resume ## ເລືອກການດາວໂຫຼດທີ່ຍັງບໍ່ທັນສຳເລັດເພື່ອສືບຕໍ່".into());
    m.insert("help.dl.usage_stop".into(), "dl --stop ## ເລືອກການດາວໂຫຼດທີ່ແລ່ນແລ້ວຢຸດມັນ".into());
    m.insert("help.dl.usage_history".into(), "dl --history ## ສະແດງປະຫວັດການດາວໂຫຼດ".into());
    m.insert("help.dl.usage_cancel".into(), "dl --cancel <number|url> ## ລຶບບັນທຶກປະຫວັດ".into());
    m.insert("help.dl.example2".into(), "dl https://example.com/file.zip -o myfile.zip ## ດາວໂຫຼດດ້ວຍຊື່ແບບກຳນົດເອງ".into());
    m.insert("help.dl.example3".into(), "dl https://example.com/big.iso --resume ## ເລີ່ມການດາວໂຫຼດຄືນໃໝ່".into());
    m.insert("help.dl.example4".into(), "dl --resume ## ສືບຕໍ່ການດາວໂຫຼດທີ່ຍັງບໍ່ທັນສຳເລັດ".into());
    m.insert("help.dl.example5".into(), "dl --stop ## ຢຸດການດາວໂຫຼດທີ່ແລ່ນຢູ່".into());
    m.insert("help.dl.example6".into(), "dl --history ## ສະແດງການດາວໂຫຼດທີ່ຜ່ານມາ".into());
    m.insert("help.dl.example7".into(), "dl --cancel 2 ## ລົບເລກບັນທຶກ 2".into());
}
