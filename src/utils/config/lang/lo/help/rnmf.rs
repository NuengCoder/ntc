use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.rnmf.title".into(), "RNMF ຄຳສັ່ງ:".into());

    m.insert(
        "help.rnmf.usage".into(),
        "rnmf <old|pattern> <new|pattern> [-f] | rnmf -s \" \" -rp \"_\" [-e|--ext mp3,mp4] ## ປ່ຽນຊື່ໄຟລ໌ໜຶ່ງ ຫຼື ຫຼາຍໄຟລ໌ ('*' ຮັກສາຂໍ້ຄວາມທີ່ຈັບໄດ້; flags ປ່ຽນຂໍ້ຄວາມໃນຊື່)".into(),
    );

    m.insert(
        "help.rnmf.example1".into(),
        "rnmf a.txt b.txt ## ປ່ຽນຊື່ໄຟລ໌".into(),
    );

    m.insert(
        "help.rnmf.example2".into(),
        "rnmf *.ntc.ral *.ntc_ral ## ປ່ຽນຊື່ຫຼາຍໄຟລ໌ພ້ອມກັນ".into(),
    );
}
