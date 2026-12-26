use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.count.title".into(), "COUNT ຄຳສັ່ງ:".into());

    m.insert(
        "help.count.usage".into(),
        "count <needle> [text] [-l|--line] ## ນັບຈຳນວນຄັ້ງທີ່ <needle> ປາກົດ; -l|--line ນັບຈຳນວນແຖວທີ່ pipe ເຂົ້າມາ".into(),
    );

    m.insert(
        "help.count.example1".into(),
        "gs TODO | count TODO ## ນັບຈຳນວນທີ່ກົງໃນຂໍ້ຄວາມທີ່ pipe ເຂົ້າມາ".into(),
    );

    m.insert(
        "help.count.example2".into(),
        "gs TODO | count -l ## ນັບຈຳນວນແຖວທັງໝົດຂອງຜົນລັບທີ່ pipe ເຂົ້າມາ".into(),
    );
    m.insert("help.count.note".into(), "-l ຕ້ອງການທໍ່ຫຼືປ່ຽນເສັ້ນທາງ; ການໂຕ້ຖຽງທີສອງແມ່ນຕົວຫນັງສື, ບໍ່ແມ່ນຊື່ໄຟລ໌.".into());
    m.insert("help.count.example3".into(), "count target \"the target is nice and the target is good\" ## ພິມ 2".into());
    m.insert("help.count.example4".into(), "count -l < app.log ## ນັບສາຍຈາກການປ້ອນຂໍ້ມູນທີ່ປ່ຽນເສັ້ນທາງ".into());
}
