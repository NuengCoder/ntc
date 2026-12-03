use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.ran.check".into(),
        "ran check ## ກວດສອບ NTCRANFILE.toml ແລະ ບອກບ່ອນທີ່ມີບັນຫາ".into(),
    );

    m.insert(
        "help.ran.deinit".into(),
        "ran deinit ## ລຶບ NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.example1".into(),
        "ran ## ເຮັດວຽກ standalone target ເລີ່ມຕົ້ນ".into(),
    );

    m.insert(
        "help.ran.example2".into(),
        "ran build ## ເຮັດວຽກ target 'build'".into(),
    );

    m.insert(
        "help.ran.example3".into(),
        "ran list ## ລາຍຊື່ targets ທັງໝົດ".into(),
    );

    m.insert(
        "help.ran.dry_run".into(),
        "ran --dry-run [target] ## ສະແດງຄຳສັ່ງທີ່ຈະແລ່ນ ໂດຍບໍ່ຮັນຈິງ".into(),
    );

    m.insert(
        "help.ran.fmt".into(),
        "ran fmt <toml|json|yaml> ## ແປງ ranfile ເປັນຮູບແບບອື່ນ (-o <ໄຟລ໌>, -y)".into(),
    );

    m.insert(
        "help.ran.help".into(),
        "ran help ## ສະແດງການໃຊ້ງານ ran".into(),
    );

    m.insert(
        "help.ran.init".into(),
        "ran init ## ສ້າງ NTCRANFILE.toml template".into(),
    );

    m.insert(
        "help.ran.info".into(),
        "ran info <target> ## ສະແດງ deps, ຄຳສັ່ງ ແລະ ລຳດັບການແລ່ນຂອງ target".into(),
    );

    m.insert(
        "help.ran.list".into(),
        "ran list ## ລາຍຊື່ targets ທັງໝົດໃນ NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.run".into(),
        "ran ## ເຮັດວຽກ target 'standalone' (default)".into(),
    );

    m.insert(
        "help.ran.target".into(),
        "ran <target> ## ເຮັດວຽກ target ສະເພາະຈາກ NTCRANFILE.toml".into(),
    );

    m.insert("help.ran.title".into(), "ຄຳສັ່ງ RAN / TASK RUNNER:".into());
}
