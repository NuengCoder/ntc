use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.theme.add".into(),
        "theme add <name> ## ສ້າງ theme ໃໝ່ (ເປີດໃນ editor)".into(),
    );

    m.insert(
        "help.theme.current".into(),
        "theme current ## ສະແດງຊື່ ແລະ ລາຍລະອຽດ theme ປັດຈຸບັນ".into(),
    );

    m.insert(
        "help.theme.edit".into(),
        "theme edit [name] ## ແກ້ໄຂ theme (ຫຼື ເປີດໄດເຣັກທໍຣີ theme)".into(),
    );

    m.insert(
        "help.theme.example1".into(),
        "theme list ## ລາຍຊື່ themes ທີ່ມີທັງໝົດ".into(),
    );

    m.insert(
        "help.theme.example2".into(),
        "theme dark ## ສະຫຼັບໄປ theme 'dark'".into(),
    );

    m.insert(
        "help.theme.example3".into(),
        "theme current ## ສະແດງຂໍ້ມູນ theme ປັດຈຸບັນ".into(),
    );

    m.insert(
        "help.theme.example4".into(),
        "theme add mytheme ## ສ້າງ theme ໃໝ່".into(),
    );

    m.insert(
        "help.theme.export".into(),
        "theme export <name> ## ສົ່ງອອກ theme ເປັນໄຟລ໌ .ntc_theme".into(),
    );

    m.insert(
        "help.theme.import".into(),
        "theme import <file> ## ນຳເຂົ້າ theme ຈາກໄຟລ໌ .ntc_theme".into(),
    );

    m.insert(
        "help.theme.info".into(),
        "theme info <name> ## ສະແດງ metadata theme ແລະ ຈຳນວນສີ".into(),
    );

    m.insert(
        "help.theme.interactive".into(),
        "theme ## ຕົວຈັດການ theme interactive (ເມນູ)".into(),
    );

    m.insert(
        "help.theme.list".into(),
        "theme list ## ລາຍຊື່ themes ທີ່ມີທັງໝົດ".into(),
    );

    m.insert(
        "help.theme.make".into(),
        "theme make [name] ## ສ້າງ theme template ໃນ CWD".into(),
    );

    m.insert(
        "help.theme.reload".into(),
        "theme reload ## ໂຫຼດ themes ຄືນໃໝ່ຈາກ disk".into(),
    );

    m.insert(
        "help.theme.rm".into(),
        "theme rm <name...> [-f|--force] ## ລຶບ theme".into(),
    );

    m.insert(
        "help.theme.rnm".into(),
        "theme rnm <old> to <new> ## ປ່ຽນຊື່ theme".into(),
    );

    m.insert(
        "help.theme.switch".into(),
        "theme use <name> ## ສະຫຼັບໄປ theme ຕາມຊື່".into(),
    );

    m.insert("help.theme.title".into(), "ຄຳສັ່ງ THEME:".into());

    m.insert(
        "help.theme.update".into(),
        "theme update <name> ## ເພີ່ມຟິລດ໌ທີ່ຂາດໃຫ້ theme ທີ່ມີຢູ່".into(),
    );

    m.insert(
        "help.theme.where".into(),
        "theme where ## ສະແດງຕຳແໜ່ງໄດເຣັກທໍຣີ theme".into(),
    );

    m.insert(
        "help.theme.install".into(),
        "theme install ## ຕິດຕັ້ງທີມຈາກແຄັດຕາລັອກ GitHub ຂອງ ntc".into(),
    );
    m.insert("help.theme.check".into(), "theme check <file> ## ກວດສອບໄຟລ໌ .ntc_theme".into());
    m.insert("help.theme.example5".into(), "theme info aura ## ສະແດງ metadata ແລະນັບສີ".into());
    m.insert("help.theme.example6".into(), "theme where ## ສະແດງໂຟນເດີຮູບແບບ".into());
    m.insert("help.theme.example7".into(), "theme make mytheme ## ສ້າງແມ່ແບບຮູບແບບສີສັນຢູ່ທີ່ນີ້".into());
    m.insert("help.theme.example8".into(), "theme edit aura ## ແກ້ໄຂຮູບແບບສີສັນທີ່ມີຢູ່ແລ້ວ".into());
    m.insert("help.theme.example9".into(), "theme export aura ## ສົ່ງອອກເປັນ .ntc_theme".into());
    m.insert("help.theme.example10".into(), "theme import aura.ntc_theme ## ນໍາເຂົ້າໄຟລ໌ຫົວຂໍ້".into());
    m.insert("help.theme.example11".into(), "theme install ## ຕິດຕັ້ງຮູບແບບສີສັນຈາກລາຍການ".into());
    m.insert("help.theme.example12".into(), "theme rnm aura to aurora ## ປ່ຽນຊື່ຫົວຂໍ້".into());
    m.insert("help.theme.example13".into(), "theme rm oldtheme -f ## ເອົາອອກໂດຍບໍ່ມີການຢືນຢັນ".into());
    m.insert("help.theme.example14".into(), "theme reload ## ໂຫຼດຮູບແບບສີສັນຄືນໃໝ່ຈາກດິສກ໌".into());
    m.insert("help.theme.example15".into(), "theme update aura ## ເພີ່ມຊ່ອງຂໍ້ມູນທີ່ຂາດຫາຍໄປຈາກຮູບແບບສີສັນທີ່ມີຢູ່ແລ້ວ".into());
    m.insert("help.theme.example16".into(), "theme check mytheme.ntc_theme ## ກວດສອບໄຟລ໌ຮູບແບບສີສັນ".into());
}
