use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.godrive.unknown".into(),
        "ບໍ່ພົບ drive ຫຼື mount ຊື່ '{}'".into(),
    );

    m.insert(
        "cmd.nav.back.invalid_number".into(),
        "ເລກບໍ່ຖືກຕ້ອງ: {}. ວິທີໃຊ້: back [n]".into(),
    );

    m.insert(
        "cmd.nav.back.invalid_step".into(),
        "Null parent ທີ່ຂັ້ນຕອນ {} - ບໍ່ມີບ່ອນໃຫ້ back".into(),
    );

    m.insert("cmd.nav.cd.example1".into(), "ຕົວຢ່າງ: cd C:\\Users".into());

    m.insert("cmd.nav.cd.example2".into(), " cd subdir".into());

    m.insert(
        "cmd.nav.cd.example3".into(),
        " cd to work # Teleport ໄປທີ່ savepoint 'work'".into(),
    );

    m.insert("cmd.nav.cd.navigated".into(), "ນຳທາງໄປທີ່: {}".into());

    m.insert(
        "cmd.nav.cd.file_parent".into(),
        "'{}' ແມ່ນໄຟລ໌; ກຳລັງນຳທາງໄປໄດເຣັກທໍຣີ: {}".into(),
    );

    m.insert(
        "cmd.nav.cd.home_unavailable".into(),
        "ບໍ່ສາມາດກຳນົດໂຮມໄດເຣັກທໍລີໄດ້ (ບໍ່ໄດ້ຕັ້ງ HOME / USERPROFILE)".into(),
    );

    m.insert(
        "cmd.nav.cd.tp_list".into(),
        "ໃຊ້ 'tp list' ເພື່ອເບິ່ງ savepoints ທັງໝົດ.".into(),
    );

    m.insert(
        "cmd.nav.cd.tp_not_found".into(),
        "ບໍ່ພົບ teleport point: '{}'".into(),
    );

    m.insert(
        "cmd.nav.cd.usage1".into(),
        "ວິທີໃຊ້: cd <directory_path|file_path>".into(),
    );

    m.insert(
        "cmd.nav.cd.usage2".into(),
        " cd to <tp_name> Teleport ໄປທີ່ savepoint".into(),
    );

    m.insert(
        "cmd.nav.drive_windows_only".into(),
        "ການນຳທາງ drive ຮອງຮັບພຽງ Windows ເທົ່ານັ້ນ.".into(),
    );

    m.insert("cmd.nav.fgo.cancel".into(), "0. ຍົກເລີກ".into());

    m.insert("cmd.nav.fgo.cancelled".into(), "ຍົກເລີກ.".into());

    m.insert(
        "cmd.nav.fgo.example1".into(),
        " fgo main.rs # ຄົ້ນຫາ ແລະ ເລືອກໄຟລ໌ເພື່ອນຳທາງໄປທີ່ parent ຂອງມັນ".into(),
    );

    m.insert(
        "cmd.nav.fgo.example2".into(),
        " fgo main.rs -c # ຄົ້ນຫາ path ທີ່ຖືກ ignore ນຳ".into(),
    );

    m.insert("cmd.nav.fgo.found".into(), "ພົບ {} ໄຟລ໌ສຳລັບ \"{}\":".into());

    m.insert(
        "cmd.nav.fgo.select".into(),
        "ເລືອກໄຟລ໌ເພື່ອນຳທາງໄປຍັງໄດເຣັກທໍຣີ parent: ".into(),
    );

    m.insert(
        "cmd.nav.fgo_usage".into(),
        "ວິທີໃຊ້: fgo <pattern> [-d <depth>] [-c|--care] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("cmd.nav.gos.empty".into(), "(ບໍ່ມີ subdirectories)".into());

    m.insert("cmd.nav.gos.exit".into(), "exit".into());

    m.insert("cmd.nav.gos.staying".into(), "ຢູ່ບ່ອນເດີມ.".into());

    m.insert("cmd.nav.invalid_drive".into(), "ເລກ drive ບໍ່ຖືກຕ້ອງ.".into());

    m.insert("cmd.nav.invalid_input".into(), "ຂໍ້ມູນທີ່ໃສ່ບໍ່ຖືກຕ້ອງ.".into());

    m.insert("cmd.nav.invalid_number".into(), "ເລກບໍ່ຖືກຕ້ອງ.".into());

    m.insert("cmd.nav.invalid_selection".into(), "ການເລືອກບໍ່ຖືກຕ້ອງ.".into());

    m.insert("cmd.nav.where.config_file".into(), "ໄຟລ໌ Config:".into());

    m.insert(
        "cmd.nav.where.config_missing".into(),
        "ບໍ່ພົບໄຟລ໌ config (ຈະຖືກສ້າງເມື່ອບັນທຶກຄັ້ງທຳອິດ)".into(),
    );

    m.insert("cmd.nav.where.config_size".into(), "ຂະໜາດ config:".into());

    m.insert("cmd.nav.where.current_dir".into(), "ໄດເຣັກທໍຣີປັດຈຸບັນ:".into());

    m.insert("cmd.nav.where.executable".into(), "Executable:".into());

    m.insert("cmd.nav.where.not_found".into(), "ບໍ່ພົບ '{}' ໃນ PATH".into());

    m.insert(
        "cmd.nav.where.path_title".into(),
        "ຕຳແໜ່ງຂອງ '{}' ໃນ PATH:".into(),
    );

    m.insert("cmd.nav.where.deadlock".into(), "Deadlock vault:".into());

    m.insert("cmd.nav.where.disabled".into(), "ປິດໃຊ້ງານ".into());

    m.insert(
        "cmd.nav.where.editor_config".into(),
        "ໄຟລ໌ config editor:".into(),
    );

    m.insert("cmd.nav.where.history".into(), "ປະຫວັດ:".into());

    m.insert("cmd.nav.where.home".into(), "NTC home:".into());

    m.insert("cmd.nav.where.nssh".into(), "ໂປຣໄຟລ໌ SSH:".into());

    m.insert("cmd.nav.where.packages".into(), "ແພັກເກດ:".into());

    m.insert("cmd.nav.where.recovery".into(), "ການກູ້ຄືນຫຼັງ crash:".into());

    m.insert("cmd.nav.where.sessions".into(), "Session:".into());

    m.insert("cmd.nav.where.skills".into(), "ສະກິລ:".into());

    m.insert("cmd.nav.where.themes".into(), "ທີມ:".into());

    m.insert("cmd.nav.where.title".into(), "ຂໍ້ມູນບ່ອນຕັ້ງ ntc".into());

    m.insert("cmd.nav.where.tutorial".into(), "ບົດຮຽນ:".into());
}
