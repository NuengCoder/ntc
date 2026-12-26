use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.nssh.add".into(),
        "nssh add <ຊື່> --host <ໂຮສ> ## ບັນທຶກໂປຣໄຟລ໌ SSH".into(),
    );

    m.insert(
        "help.nssh.cp".into(),
        "nssh cp <ໂລຄອລ> <ຊື່>:<ຣີໂໝດ> ## ອັບໂຫຼດ/ດາວໂຫຼດ SFTP".into(),
    );

    m.insert(
        "help.nssh.example1".into(),
        "nssh add prod --host 203.0.113.10 --user root ## ບັນທຶກໂປຣໄຟລ໌".into(),
    );

    m.insert(
        "help.nssh.example2".into(),
        "nssh ssh prod --cmd \"uptime\" ## ຣັນຄຳສັ່ງຣີໂໝດ".into(),
    );

    m.insert(
        "help.nssh.example3".into(),
        "nssh cp ./app.tar.gz prod:/tmp/ ## ອັບໂຫຼດໄຟລ໌".into(),
    );

    m.insert(
        "help.nssh.keygen".into(),
        "nssh keygen ## ສ້າງຄີຜ່ານ ssh-keygen".into(),
    );

    m.insert(
        "help.nssh.manage".into(),
        "nssh ls|info|rm|edit ## ຈັດການໂປຣໄຟລ໌".into(),
    );

    m.insert(
        "help.nssh.scan".into(),
        "nssh scan <ໂຮສ> [--top N] ## ສະແກນພອດ TCP".into(),
    );

    m.insert(
        "help.nssh.ssh".into(),
        "nssh ssh [ຊື່] [--cmd \"ຄຳສັ່ງ\"] ## ເຊວຫຼືຄຳສັ່ງດຽວ".into(),
    );

    m.insert("help.nssh.title".into(), "ຄຳສັ່ງ NSSH:".into());
    m.insert("help.nssh.example4".into(), "nssh ssh prod ## ເປີດ shell ແບບໂຕ້ຕອບ".into());
    m.insert("help.nssh.example5".into(), "nssh cp prod:/var/log/app.log ./app.log ## ດາວໂຫລດໄຟລ໌".into());
    m.insert("help.nssh.example6".into(), "nssh ls ## ລາຍຊື່ໂປຣໄຟລ໌".into());
    m.insert("help.nssh.example7".into(), "nssh info prod ## ສະແດງໂປຣໄຟລ໌ດຽວ".into());
    m.insert("help.nssh.example8".into(), "nssh edit prod --port 2222 ## ປ່ຽນໂປຣໄຟລ໌".into());
    m.insert("help.nssh.example9".into(), "nssh rm prod -y ## ລົບໂດຍບໍ່ມີການກະຕຸ້ນເຕືອນ".into());
    m.insert("help.nssh.example10".into(), "nssh scan prod --top 50 --json ## ສະແກນ 50 ພອດສູງສຸດ".into());
}
