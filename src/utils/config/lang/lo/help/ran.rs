use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.ran.check".into(),
        "ntc ran check ## ກວດສອບ NTCRANFILE.toml ແລະ ບອກບ່ອນທີ່ມີບັນຫາ".into(),
    );

    m.insert(
        "help.ran.add".into(),
        "ntc ran add <target> -c \"…\" ## ສ້າງ ຫຼື ອັບເດດ target ຈາກ command line".into(),
    );

    m.insert(
        "help.ran.edit".into(),
        "ntc ran edit <target> -c \"…\" ## ແກ້ target ທີ່ມີຢູ່; ຊ່ອງທີ່ບໍ່ສົ່ງມາຈະຄົງໄວ້".into(),
    );

    m.insert(
        "help.ran.deinit".into(),
        "ntc ran deinit ## ລຶບ NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.example1".into(),
        "ntc ran ## ເຮັດວຽກ standalone target ເລີ່ມຕົ້ນ".into(),
    );

    m.insert(
        "help.ran.example2".into(),
        "ntc ran build ## ເຮັດວຽກ target 'build'".into(),
    );

    m.insert(
        "help.ran.example3".into(),
        "ntc ran list ## ລາຍຊື່ targets ທັງໝົດ".into(),
    );

    m.insert(
        "help.ran.dry_run".into(),
        "ntc ran --dry-run [target] ## ສະແດງຄຳສັ່ງທີ່ຈະແລ່ນ ໂດຍບໍ່ຮັນຈິງ".into(),
    );

    m.insert(
        "help.ran.fmt".into(),
        "ntc ran fmt <toml|json|yaml> ## ແປງ ranfile ເປັນຮູບແບບອື່ນ (-o <ໄຟລ໌>, -y)".into(),
    );

    m.insert(
        "help.ran.help".into(),
        "ntc ran help ## ສະແດງການໃຊ້ງານ ran".into(),
    );

    m.insert(
        "help.ran.init".into(),
        "ntc ran init ## ສ້າງ NTCRANFILE.toml template".into(),
    );

    m.insert(
        "help.ran.info".into(),
        "ntc ran info <target> ## ສະແດງ deps, ຄຳສັ່ງ ແລະ ລຳດັບການແລ່ນຂອງ target".into(),
    );

    m.insert(
        "help.ran.list".into(),
        "ntc ran list ## ລາຍຊື່ targets ທັງໝົດໃນ NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.run".into(),
        "ntc ran ## ເຮັດວຽກ target 'standalone' (default)".into(),
    );

    m.insert(
        "help.ran.target".into(),
        "ntc ran <target> ## ເຮັດວຽກ target ສະເພາະຈາກ NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.shell_note".into(),
        "ໃນ ntc shell ບໍ່ຕ້ອງພິມ `ntc`: `ran ...` ໃຊ້ໄດ້ເຊັ່ນກັນ".into(),
    );

    m.insert(
        "help.ran.hooks".into(),
        "Targets may set good = \"…\" (after success) and bad = \"…\" (after failure or abort); only the target you run carries its hooks, never its dependencies.".into(),
    );

    m.insert("help.ran.title".into(), "ຄຳສັ່ງ RAN / TASK RUNNER:".into());

    m.insert(
        "help.ran.platforms".into(),
        "target ສາມາດຕັ້ງ os = [\"windows\"] (windows, linux, mac, android, termux, wsl) ຫຼື os = [\"linux@arch\"] ສຳລັບດິສໂຕຣໜຶ່ງ; target ຫຼື dependency ຂອງແພລັດຟອມອື່ນຈະຖືກຂ້າມ".into(),
    );

    m.insert("help.ran.example4".into(), "ran build --dry-run ## ສະແດງຄໍາສັ່ງໂດຍບໍ່ມີການແລ່ນພວກມັນ".into());
    m.insert("help.ran.example5".into(), "ran add test -c \"cargo test\" -m \"Run unit tests\" ## ເພີ່ມເປົ້າໝາຍ".into());
    m.insert("help.ran.example6".into(), "ran edit test -c \"cargo test --all\" ## ປ່ຽນແປງພຽງແຕ່ຄໍາສັ່ງ".into());
    m.insert("help.ran.example7".into(), "ran init ## ສ້າງ NTCRANFILE.toml".into());
    m.insert("help.ran.example8".into(), "ran info build ## ສະແດງຄວາມເພິ່ງພາອາໄສ, ຄໍາສັ່ງແລະການດໍາເນີນການຄໍາສັ່ງ".into());
    m.insert("help.ran.example9".into(), "ran check ## ກວດສອບ NTCRANFILE.toml".into());
    m.insert("help.ran.example10".into(), "ran fmt json -o NTCRANFILE.json ## ປ່ຽນເປັນ JSON".into());
}
