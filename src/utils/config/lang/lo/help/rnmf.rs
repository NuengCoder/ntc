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
    m.insert("help.rnmf.usage_flags".into(), "rnmf -s <text> -rp <text> [-e|--ext mp3,mp4] [-f] ## ແທນທີ່ຂໍ້ຄວາມໃນຊື່ໄຟລ໌ທີ່ກົງກັນ".into());
    m.insert("help.rnmf.note".into(), "-s ແມ່ນຂໍ້ຄວາມຄົ້ນຫາ, -rp ທົດແທນ, -e ຈໍາກັດການຂະຫຍາຍ, -f overwrites. ການປ່ຽນຊື່ຮູບແບບຕ້ອງການ '*' ໃນຊື່ໃໝ່.".into());
    m.insert("help.rnmf.example3".into(), "rnmf a.txt b.txt -f ## ຂຽນທັບໄຟລ໌ທີ່ມີຢູ່ແລ້ວ".into());
    m.insert("help.rnmf.example4".into(), "rnmf -s \" \" -rp \"_\" -e mp3,mp4 ## ແທນທີ່ຍະຫວ່າງໃນຊື່ສື່".into());
    m.insert("help.rnmf.example5".into(), "rnmf *.old *.new -f ## ປ່ຽນຊື່ເປັນຊຸດ ແລະຂຽນທັບເປົ້າໝາຍ".into());
}
