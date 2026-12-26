use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.views.title".into(),
        "ຄຳສັ່ງ VIEWS (ລາຍການແບນສັ້ນ):".into(),
    );

    m.insert(
        "help.views.usage".into(),
        "views [<dir|@tp|@tp/dir/>] ## ສະແດງໜຶ່ງລະດັບຂອງ directory ແບບແບນຄື ls".into(),
    );

    m.insert(
        "help.views.size".into(),
        "views -s, --size [ຂະໜາດຂັ້ນຕ່ຳ] ## ສະແດງຂະໜາດ; ໃສ່ຄ່າຈະເຊື່ອງລາຍການທີ່ນ້ອຍກວ່າ (1024, 10KB, 5MB)"
            .into(),
    );

    m.insert(
        "help.views.sort".into(),
        "views --sort <name|ext|size> ## ຈັດລຳດັບລາຍການ (ຄ່າເລີ່ມຕົ້ນ: name)".into(),
    );

    m.insert(
        "help.views.newline".into(),
        "views -n ## ໜຶ່ງລາຍການຕໍ່ແຖວ ແທນການຈັດກຸ່ມແບບໄຫຼຕໍ່ເນື່ອງ".into(),
    );

    m.insert(
        "help.views.trim".into(),
        "views --trim <ຂໍ້ຄວາມ> ## ລຶບຂໍ້ຄວາມອອກຈາກຊື່ ແລະ ຕົວຄັ່ນກຸ່ມ ... (ໃຊ້ຊ້ຳໄດ້, ຮັກສາສີ)".into(),
    );

    m.insert(
        "help.views.note".into(),
        "ບໍ່ມີແທັກ [Dir]/[i] - ສີບອກຊະນິດ ຄວາມເລິກຄົງທີ່ທີ່ 1 ແລະ ຄິດຂະໜາດດ້ວຍຄວາມໝາຍຂອງ --care ສະເໝີ ໃຊ້ --size ເພື່ອສະແດງຂະໜາດ".into(),
    );

    m.insert(
        "help.views.example1".into(),
        "views ## ສະແດງລາຍການແບນຂອງ directory ປັດຈຸບັນ".into(),
    );

    m.insert(
        "help.views.example2".into(),
        "views src --size 1KB --sort size ## ລາຍການ >= 1KB ໃຫຍ່ສຸດກ່ອນ ສະແດງຂະໜາດ".into(),
    );

    m.insert(
        "help.views.ignore".into(),
        "views -i, --ignore <file|dir/> ## ເຊື່ອງໄຟລ໌ຕາມຊື່/glob; / ທ້າຍຊີ້ວ່າເປັນໂຟນເດີ".into(),
    );

    m.insert(
        "help.views.ignore_dir".into(),
        "views -id, --ignore-dir <name|glob,...> ## ເຊື່ອງໂຟນເດີຕາມຊື່ ຫຼື glob (node_*, build/)".into(),
    );

    m.insert(
        "help.views.ignore_ext".into(),
        "views -ie, --ignore-ext <ext,...> ## ເຊື່ອງໄຟລ໌ຕາມນາມສະກຸນ (log, .tmp, *.bak)".into(),
    );

    m.insert(
        "help.views.ignore_file".into(),
        "views -if, --ignore-file <name|glob,...> ## ເຊື່ອງໄຟລ໌ຕາມຊື່ ຫຼື glob (*.log, Makefile)".into(),
    );
    m.insert("help.views.example3".into(), "views -n --trim src/ ## ຫນຶ່ງລາຍການຕໍ່ແຖວ, ເຊື່ອງຄໍານໍາຫນ້າ src/".into());
}
