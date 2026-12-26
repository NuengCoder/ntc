use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.plugin.title".into(), "ຄຳສັ່ງ PLUGIN:".into());

    m.insert(
        "help.plugin.usage1".into(),
        "plugin list ## ສະແດງປລັກອິນທີ່ຕິດຕັ້ງ ເວີຊັນ ແລະ ສະຖານະ".into(),
    );
    m.insert(
        "help.plugin.usage2".into(),
        "plugin info <id> ## ສະແດງໄຟລ໌ແມນິເຟສ ເສັ້ນທາງ ແລະ ສະຖານະຄວາມໄວ້ໃຈ".into(),
    );
    m.insert(
        "help.plugin.usage3".into(),
        "plugin install <dir|git-url> [--sha256 <hash>] ## ຕິດຕັ້ງ ແລະ ກວດສອບແຮັດຂອງແມນິເຟສໄດ້".into(),
    );
    m.insert(
        "help.plugin.usage4".into(),
        "plugin trust <id> ## ບັນທຶກແຮັດຂອງແມນິເຟສ ແລະ ເປີດໃຊ້ປລັກອິນ".into(),
    );
    m.insert(
        "help.plugin.usage5".into(),
        "plugin untrust <id> ## ລຶບຂໍ້ມູນຄວາມໄວ້ໃຈ ແລະ ປິດໃຊ້ປລັກອິນ".into(),
    );
    m.insert(
        "help.plugin.usage6".into(),
        "plugin enable|disable <id> ## ເປີດ ຫຼື ປິດປລັກອິນທີ່ໄວ້ໃຈແລ້ວ ໂດຍບໍ່ລຶບຂໍ້ມູນ".into(),
    );
    m.insert(
        "help.plugin.usage7".into(),
        "plugin remove <id> ## ລຶບໂຟນເດີປລັກອິນ ແລະ ຂໍ້ມູນຄວາມໄວ້ໃຈ".into(),
    );
    m.insert(
        "help.plugin.usage8".into(),
        "plugin run <id> <command> [args...] ## ລັນຄຳສັ່ງຂອງປລັກອິນ".into(),
    );
    m.insert(
        "help.plugin.usage9".into(),
        "plugin <id> <command> [args...] ## ຮູບແບບສັ້ນຂອງ plugin run".into(),
    );

    m.insert(
        "help.plugin.note1".into(),
        "ປລັກອິນເປັນໂປຣເຊສແຍກ ລົມ JSON-RPC 2.0 ຜ່ານ stdio ແລະ ລັນດ້ວຍສິດຂອງລະບົບທ່ານ; .ntc/plugins ຂອງໂປຣເຈັກຈະໂຫຼດຫຼັງໄວ້ໃຈຢ່າງຊັດເຈນເທົ່ານັ້ນ".into(),
    );
    m.insert(
        "help.plugin.note2".into(),
        "ປລັກອິນຈະໂຫຼດເມື່ອແຮັດຂອງແມນິເຟສກົງກັບແຮັດທີ່ໄວ້ໃຈ; ຖ້າແກ້ໄຂຈະຖືກໝາຍວ່າແກ້ໄຂແລ້ວ".into(),
    );

    m.insert(
        "help.plugin.example1".into(),
        "plugin install ./hello-plugin ## ສຳເນົາເຂົ້າສາງ".into(),
    );
    m.insert(
        "help.plugin.example2".into(),
        "plugin trust com.example.hello ## ກວດສອບແລ້ວໄວ້ໃຈ ແລະ ເປີດໃຊ້".into(),
    );
    m.insert(
        "help.plugin.example3".into(),
        "plugin com.example.hello greet World ## ລັນຄຳສັ່ງ".into(),
    );
    m.insert(
        "help.plugin.example4".into(),
        "gs TODO | plugin com.example.hello filter ## ຄຳສັ່ງປລັກອິນອ່ານຂໍ້ຄວາມຈາກທໍ່ໄດ້".into(),
    );
    m.insert("help.plugin.example5".into(), "plugin list ## ສະແດງປລັກອິນທີ່ຕິດຕັ້ງ ແລະສະຖານະ".into());
    m.insert("help.plugin.example6".into(), "plugin info com.example.hello ## ສະແດງ manifest, ເສັ້ນທາງ ແລະສະຖານະຄວາມໄວ້ວາງໃຈ".into());
    m.insert("help.plugin.example7".into(), "plugin install https://example.com/plugin.git --sha256 <hash> ## ຢືນຢັນ hash".into());
    m.insert("help.plugin.example8".into(), "plugin enable com.example.hello ## ເປີດໃຊ້ປລັກອິນທີ່ເຊື່ອຖືໄດ້".into());
    m.insert("help.plugin.example9".into(), "plugin disable com.example.hello ## ປິດການໃຊ້ງານໂດຍບໍ່ລືມຄວາມໄວ້ວາງໃຈ".into());
    m.insert("help.plugin.example10".into(), "plugin untrust com.example.hello ## ລືມຄວາມໄວ້ວາງໃຈແລະປິດການໃຊ້ງານ".into());
    m.insert("help.plugin.example11".into(), "plugin remove com.example.hello ## ລຶບ plugin ແລະບັນທຶກຄວາມໄວ້ວາງໃຈ".into());
}
