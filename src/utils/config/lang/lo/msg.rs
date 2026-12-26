use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("msg.ignore.dir_added".into(), "ກຳລັງບໍ່ສົນໃຈໄດເຣັກທໍຣີ: {}".into());

    m.insert(
        "msg.ignore.dir_removed".into(),
        "ບໍ່ບໍ່ສົນໃຈໄດເຣັກທໍຣີ: {} ອີກແລ້ວ".into(),
    );

    m.insert("msg.ignore.ext_added".into(), "ກຳລັງບໍ່ສົນໃຈໄຟລ໌ .{}".into());

    m.insert("msg.ignore.ext_removed".into(), "ກຳລັງສົນໃຈໄຟລ໌ .{} ອີກ".into());

    m.insert("msg.ignore.file_added".into(), "ກຳລັງບໍ່ສົນໃຈໄຟລ໌: {}".into());

    m.insert(
        "msg.ignore.file_removed".into(),
        "ກຳລັງສົນໃຈໄຟລ໌: {} ອີກ".into(),
    );

    m.insert("msg.ignored.dirs".into(), "ໄດເຣັກທໍຣີທີ່ບໍ່ສົນໃຈ: {}".into());

    m.insert("msg.ignored.extensions".into(), "ນາມສະກຸນທີ່ບໍ່ສົນໃຈ: {}".into());

    m.insert(
        "msg.ignored.extra_extensions".into(),
        "ນາມສະກຸນທີ່ຮອງຮັບເພີ່ມເຕີມ: {}".into(),
    );

    m.insert(
        "msg.ignored.extra_files".into(),
        "ໄຟລ໌ທີ່ຮອງຮັບເພີ່ມເຕີມ: {}".into(),
    );

    m.insert("msg.ignored.files".into(), "ໄຟລ໌ທີ່ບໍ່ສົນໃຈ: {}".into());

    m.insert(
        "msg.image.converted".into(),
        "ແປງຮູບພາບ ແລະ ບັນທຶກໄປທີ່: {}".into(),
    );

    m.insert("msg.image.not_found".into(), "ບໍ່ພົບຮູບພາບ: {}".into());

    m.insert(
        "msg.init.template_created".into(),
        "ສ້າງ template: {}".into(),
    );

    m.insert("msg.list.entry_format".into(), " {}".into());

    m.insert("msg.list.title".into(), "ntc {} - ຟັງຊັນຄຳສັ່ງທີ່ມີ:\n".into());

    m.insert(
        "msg.report.binary_clipboard_warning".into(),
        "{} report ບໍ່ສາມາດສຳເນົາໃສ່ clipboard ໄດ້ (binary format)".into(),
    );

    m.insert(
        "msg.report.copied_to_clipboard".into(),
        "{} report ສຳເນົາໃສ່ clipboard ແລ້ວ!".into(),
    );

    m.insert("msg.report.file_saved".into(), "ບັນທຶກໄຟລ໌ໄປທີ່: {}".into());

    m.insert("msg.report.path_not_found".into(), "ບໍ່ພົບ path: {}".into());

    m.insert(
        "msg.report.skipped_unsupported".into(),
        "ຂ້າມ (ບໍ່ຮອງຮັບຮູບແບບ): {}".into(),
    );

    m.insert(
        "msg.setA.error".into(),
        "ຄ່າ setA ບໍ່ຖືກຕ້ອງ: {}. ໃຊ້ ON ຫຼື OFF.".into(),
    );

    m.insert("msg.setA.off".into(), "Autosuggest: OFF".into());

    m.insert("msg.setA.on".into(), "Autosuggest: ON".into());

    m.insert(
        "msg.setA.status".into(),
        "Autosuggest (ghost text): {}".into(),
    );

    m.insert(
        "msg.setIS.status".into(),
        "ການເຊື່ອມຕໍ່ shell (shell hints + ntc ps): {}".into(),
    );
    m.insert("msg.setIS.on".into(), "ການເຊື່ອມຕໍ່ shell: ON".into());
    m.insert("msg.setIS.off".into(), "ການເຊື່ອມຕໍ່ shell: OFF".into());
    m.insert(
        "msg.setIS.error".into(),
        "ຄ່າ integration_shell ບໍ່ຖືກຕ້ອງ: {}. ໃຊ້ ON ຫຼື OFF.".into(),
    );
    m.insert(
        "msg.setIS.platform".into(),
        "ແພລດຟອມ: {} (ຕົວຈັດການແພັກເກດ: {})".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_ok".into(),
        "bash-completion: ຕິດຕັ້ງແລ້ວ".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_missing".into(),
        "bash-completion: ຍັງບໍ່ໄດ້ຕິດຕັ້ງ — ການເຕີມອາກິວເມັນຂອງ bash ຕ້ອງໃຊ້".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_install".into(),
        "ຕິດຕັ້ງດ້ວຍ: {}".into(),
    );
    m.insert(
        "msg.setIS.ps_windows_only".into(),
        "ການເຊື່ອມຕໍ່ PowerShell ໃຊ້ໄດ້ສະເພາະ Windows".into(),
    );
    m.insert(
        "msg.setIS.bash_linux_only".into(),
        "ການເຊື່ອມຕໍ່ bash ໃຊ້ໄດ້ສະເພາະ Linux ເດສະທັອບ".into(),
    );
    m.insert("msg.setIS.bash_missing".into(), "ບໍ່ພົບ bash ໃນລະບົບນີ້".into());
    m.insert(
        "msg.setIS.bash_start_failed".into(),
        "ໂຮສ bash ເລີ່ມຕົ້ນບໍ່ສຳເລັດ".into(),
    );
    m.insert("msg.setIS.bash_exited".into(), "bash ອອກແລ້ວ".into());
    m.insert("msg.setIS.bash_stopped".into(), "ໂຮສ bash ບໍ່ຕອບສະໜອງ".into());
    m.insert(
        "msg.setIS.zsh_macos_only".into(),
        "ການເຊື່ອມຕໍ່ zsh ໃຊ້ໄດ້ສະເພາະ macOS".into(),
    );
    m.insert("msg.setIS.zsh_missing".into(), "ບໍ່ພົບ zsh ໃນລະບົບນີ້".into());
    m.insert(
        "msg.setIS.zsh_start_failed".into(),
        "ໂຮສ zsh ເລີ່ມຕົ້ນບໍ່ສຳເລັດ".into(),
    );
    m.insert("msg.setIS.zsh_exited".into(), "zsh ອອກແລ້ວ".into());
    m.insert("msg.setIS.zsh_stopped".into(), "ໂຮສ zsh ບໍ່ຕອບສະໜອງ".into());

    m.insert(
        "msg.setCT.status".into(),
        "Code tools (ຄອມໄພເລີ/ໂປຣແກຣມຂຽນໂຄດ): {}".into(),
    );
    m.insert("msg.setCT.on".into(), "Code tools: ON".into());

    m.insert("msg.setNfe.header".into(), "ຄ່າເລີ່ມຕົ້ນ nfe:".into());
    m.insert("msg.setNfe.layout".into(), "  ຮູບແບບ:      {}".into());
    m.insert("msg.setNfe.thumb".into(), "  ຂະໜາດນ້ອຍ: {}".into());
    m.insert("msg.setNfe.density".into(), "  ຄວາມລະອຽດ:  {}".into());
    m.insert("msg.setNfe.hidden".into(), "  ໄຟລ໌ຊ່ອນ:   {}".into());
    m.insert("msg.setNfe.sort".into(), "  ການຮຽງ:    {}".into());
    m.insert("msg.setNfe.set".into(), "nfe {}: {}".into());
    m.insert(
        "msg.setNfe.error".into(),
        "ການຕັ້ງຄ່າ ຫຼື ຄ່າ nfe ບໍ່ຖືກຕ້ອງ: {}. ໃຊ້ layout half|wide|full, thumb fill|16|24|32|48, density auto|sextant|half, hidden on|off, sort name|size|date|type".into(),
    );
    m.insert("msg.setCT.off".into(), "Code tools: OFF".into());
    m.insert(
        "msg.setCT.error".into(),
        "ຄ່າ code_tools ບໍ່ຖືກຕ້ອງ: {}. ໃຊ້ ON ຫຼື OFF.".into(),
    );

    m.insert(
        "msg.setC.error".into(),
        "ຄ່າ setC ບໍ່ຖືກຕ້ອງ: {}. ໃຊ້ ON ຫຼື OFF.".into(),
    );

    m.insert("msg.setC.status".into(), "Color output: {}".into());

    m.insert("msg.setC.success".into(), "Color: {}".into());

    m.insert(
        "msg.setD.error_out_of_range".into(),
        "ຄ່າ depth ບໍ່ຖືກຕ້ອງ: {}. ຕ້ອງຢູ່ລະຫວ່າງ 1 ແລະ 20.".into(),
    );

    m.insert(
        "msg.setD.error_parse".into(),
        "ຄ່າ depth ບໍ່ຖືກຕ້ອງ: {}. ຕ້ອງເປັນຈຳນວນບວກລະຫວ່າງ 1 ແລະ 20.".into(),
    );

    m.insert("msg.setD.status".into(), "ຄວາມເລິກສູງສຸດປັດຈຸບັນ: {}".into());

    m.insert("msg.setD.success".into(), "ຕັ້ງຄວາມເລິກສູງສຸດເປັນ: {}".into());

    m.insert("msg.setH.off".into(), "History: OFF".into());

    m.insert("msg.setH.on".into(), "History: ON".into());

    m.insert("msg.setH.path".into(), "History path: {}".into());

    m.insert(
        "msg.setH.path_default".into(),
        "History path: default".into(),
    );

    m.insert(
        "msg.setH.path_reset".into(),
        "History path ຣີເຊັດເປັນ default".into(),
    );

    m.insert("msg.setH.path_set".into(), "ຕັ້ງ History path ເປັນ: {}".into());

    m.insert("msg.setH.status".into(), "History: {}".into());

    m.insert(
        "msg.setL.error".into(),
        "ຄ່າ setL ບໍ່ຖືກຕ້ອງ: {}. ໃຊ້ ON ຫຼື OFF.".into(),
    );

    m.insert("msg.setL.status".into(), "Line numbers: {}".into());

    m.insert("msg.setL.success".into(), "Line numbers: {}".into());

    m.insert(
        "msg.setDebug.error".into(),
        "ຄ່າ debug ບໍ່ຖືກຕ້ອງ: {} ໃຊ້ ON ຫຼື OFF.".into(),
    );

    m.insert("msg.setDebug.status".into(), "Debug timing: {}".into());

    m.insert("msg.setDebug.success".into(), "Debug timing: {}".into());

    m.insert(
        "msg.setInfo.error".into(),
        "ການໃຊ້ງານ: config info ON|OFF".into(),
    );

    m.insert("msg.setInfo.status".into(), "ຂໍ້ມູນການເອີ້ນຄຳສັ່ງ: {}".into());

    m.insert(
        "msg.setInfo.on".into(),
        "ເປີດຂໍ້ມູນການເອີ້ນຄຳສັ່ງ (ສະແດງ Executing ແລະ exit)".into(),
    );

    m.insert(
        "msg.setInfo.off".into(),
        "ປິດຂໍ້ມູນການເອີ້ນຄຳສັ່ງ (ສະແດງພຽງຜົນຂອງຄຳສັ່ງ)".into(),
    );

    m.insert("msg.setO.status".into(), "Output path ປັດຈຸບັນ: {}".into());

    m.insert("msg.setO.success".into(), "ຕັ້ງ Output path ເປັນ: {}".into());

    m.insert(
        "msg.setT.error_out_of_range".into(),
        "ຈຳນວນ threads ບໍ່ຖືກຕ້ອງ: {}. ຕ້ອງຢູ່ລະຫວ່າງ 1 ແລະ 64.".into(),
    );

    m.insert(
        "msg.setT.error_parse".into(),
        "ຈຳນວນ threads ບໍ່ຖືກຕ້ອງ: {}. ຕ້ອງເປັນຈຳນວນບວກລະຫວ່າງ 1 ແລະ 64.".into(),
    );

    m.insert("msg.setT.status".into(), "Threads ປັດຈຸບັນ: {}".into());

    m.insert("msg.setT.success".into(), "ຕັ້ງ Threads ເປັນ: {}".into());

    m.insert("msg.showcg.box_bottom".into(), "\u{2514}{}\u{2518}".into());

    m.insert("msg.showcg.box_divider".into(), "\u{251C}{}\u{2524}".into());

    m.insert("msg.showcg.box_top".into(), "\u{250C}{}\u{2510}".into());

    m.insert("msg.showcg.label_color".into(), "Color:".into());

    m.insert("msg.showcg.label_history".into(), "History:".into());

    m.insert(
        "msg.showcg.label_line_numbers".into(),
        "Line Numbers:".into(),
    );

    m.insert("msg.showcg.label_max_depth".into(), "Max Depth:".into());

    m.insert("msg.showcg.label_output_path".into(), "Output Path:".into());

    m.insert("msg.showcg.label_threads".into(), "Threads:".into());

    m.insert("msg.showcg.label_watcher".into(), "Watcher:".into());

    m.insert("msg.showcg.label_watch_limit".into(), "Watch limit:".into());

    m.insert("msg.showcg.label_dir_view".into(), "Dir View:".into());

    m.insert(
        "msg.showcg.label_update_check".into(),
        "Update check:".into(),
    );

    m.insert("msg.showcg.label_serve_files".into(), "Serve files:".into());

    m.insert("msg.showcg.label_serve_http".into(), "Serve http:".into());

    m.insert("msg.showcg.label_serve_chess".into(), "Serve chess:".into());
    m.insert("msg.showcg.label_serve_xo".into(), "ເຊີບ xo:".into());
    m.insert("msg.showcg.label_serve_ndoc".into(), "ເຊີບ ndoc:".into());
    m.insert("msg.showcg.label_serve_nppt".into(), "ເຊີບ nppt:".into());

    m.insert("msg.showcg.label_serve_git".into(), "Serve git:".into());

    m.insert("msg.showcg.label_serve_arc".into(), "Serve arc:".into());

    m.insert("msg.showcg.label_serve_theme".into(), "Serve theme:".into());

    m.insert("msg.showcg.label_serve_ndb".into(), "Serve ndb:".into());

    m.insert(
        "msg.showcg.label_serve_backup".into(),
        "Serve backup:".into(),
    );

    m.insert("msg.showcg.label_serve_fake".into(), "Serve fake:".into());

    m.insert(
        "msg.showcg.label_serve_config".into(),
        "Serve config:".into(),
    );

    m.insert("msg.showcg.title".into(), "ການຕັ້ງຄ່າປັດຈຸບັນ".into());

    m.insert("msg.size.bytes_label".into(), "Bytes:".into());

    m.insert("msg.size.human_label".into(), "Human:".into());

    m.insert("msg.size.path_label".into(), "Path: {}".into());

    m.insert("msg.size.time_label".into(), "Time:".into());

    m.insert("msg.size.title".into(), "ຂະໜາດໄດເຣັກທໍຣີປັດຈຸບັນ".into());

    m.insert(
        "msg.teleport.error".into(),
        "Teleport ໄປ '{}' ບໍ່ສຳເລັດ: {}".into(),
    );

    m.insert(
        "msg.teleport.hint_list".into(),
        "ໃຊ້ 'ntc --tp-list' ເພື່ອເບິ່ງ savepoints ທັງໝົດ.".into(),
    );

    m.insert(
        "msg.teleport.not_found".into(),
        "ບໍ່ພົບຈຸດ teleport: '{}'".into(),
    );

    m.insert(
        "msg.teleport.success".into(),
        "Teleported ໄປ '{}' -> {}".into(),
    );

    m.insert("msg.version.format".into(), "ntc {}".into());

    m.insert(
        "msg.watch.invalid".into(),
        "ໃຊ້ --watch ON ຫຼື --watch OFF".into(),
    );

    m.insert(
        "msg.watch.off".into(),
        "File watcher: OFF (restart ntc ເພື່ອປິດໃຊ້ງານ)".into(),
    );

    m.insert(
        "msg.watch.on".into(),
        "File watcher: ON (restart ntc ເພື່ອເປີດໃຊ້ງານ)".into(),
    );

    m.insert("msg.watch.status".into(), "File watcher: {}".into());

    m.insert(
        "msg.watch.limit_status".into(),
        "Watch display limit: {}".into(),
    );

    m.insert(
        "msg.watch.limit_success".into(),
        "ຕັ້ງ watch display limit ເປັນ {}".into(),
    );

    m.insert(
        "msg.watch.limit_error".into(),
        "watch limit ບໍ່ຖືກຕ້ອງ: '{}'. ໃຊ້ຕົວເລກບວກ.".into(),
    );

    m.insert("msg.where.current_dir".into(), "ໄດເຣັກທໍຣີປັດຈຸບັນ: {}".into());

    m.insert("msg.where.executable".into(), "ntc executable: {}".into());

    m.insert("msg.showcg.label_file_view".into(), "ມຸມມອງໄຟລ໌:".into());
    m.insert(
        "msg.showcg.label_auto_clear_screen".into(),
        "ລຶບໜ້າຈໍອັດຕະໂນມັດ:".into(),
    );
    m.insert("msg.showcg.label_exec_info".into(), "ຂໍ້ມູນຄຳສັ່ງ:".into());

    m.insert("msg.showcg.label_auto_size".into(), "ຂະດັດອັດຕະພາບ:".into());
    m.insert(
        "msg.showcg.label_integration_shell".into(),
        "ການເຊື່ອມຕໍ່ Shell:".into(),
    );
    m.insert("msg.showcg.label_code_tools".into(), "Code Tools:".into());
    m.insert("msg.showcg.label_nfe_layout".into(), "NFE Layout:".into());
    m.insert("msg.showcg.label_nfe_thumb".into(), "NFE Thumbnail:".into());
    m.insert("msg.showcg.label_nfe_density".into(), "NFE Density:".into());
    m.insert("msg.showcg.label_nfe_hidden".into(), "NFE Hidden:".into());
    m.insert("msg.showcg.label_nfe_sort".into(), "NFE Sort:".into());

    m.insert(
        "msg.showcg.auto_size_value".into(),
        "ໄຟລ໌ {}, ໂຟລ້ອກ {}".into(),
    );

    m.insert("msg.setGit.status".into(), "Git integration: {}".into());

    m.insert("msg.setGit.on".into(), "ເປີດ Git integration ແລ້ວ".into());

    m.insert("msg.setGit.off".into(), "ປິດ Git integration ແລ້ວ".into());

    m.insert(
        "msg.setGit.error".into(),
        "ການໃຊ້ງານ: config git ON|OFF".into(),
    );

    m.insert("msg.setDV.status".into(), "Dir view: {}".into());

    m.insert("msg.setDV.on".into(), "ເປີດ Dir view ແລ້ວ".into());

    m.insert("msg.setDV.off".into(), "ປິດ Dir view ແລ້ວ".into());

    m.insert(
        "msg.setDV.error".into(),
        "ການໃຊ້ງານ: config dir_view ON|OFF".into(),
    );

    m.insert("msg.setFV.status".into(), "File view: {}".into());

    m.insert(
        "msg.setFV.on".into(),
        "ເປີດ File view ແລ້ວ ໄຟລ໌ຈະສະແດງຫຼັງຈາກເປລິນຕະພາບ".into(),
    );

    m.insert("msg.setFV.off".into(), "ປິດ File view ແລ້ວ".into());

    m.insert(
        "msg.setFV.error".into(),
        "ການໃຊ້ງານ: config file_view ON|OFF".into(),
    );
    m.insert(
        "msg.setACS.status".into(),
        "ລຶບໜ້າຈໍອັດຕະໂນມັດເມື່ອ cd/tp/tpb/gos: {}".into(),
    );
    m.insert("msg.setACS.on".into(), "ເປີດການລຶບໜ້າຈໍອັດຕະໂນມັດແລ້ວ".into());
    m.insert("msg.setACS.off".into(), "ປິດການລຶບໜ້າຈໍອັດຕະໂນມັດແລ້ວ".into());
    m.insert(
        "msg.setACS.error".into(),
        "ການໃຊ້ງານ: config auto_clear_screen ON|OFF".into(),
    );

    m.insert(
        "msg.setSZ.status".into(),
        "Auto size: files {}, dirs {}".into(),
    );

    m.insert(
        "msg.setSZ.target_status".into(),
        "Auto size ສຳລັບ {}: {}".into(),
    );

    m.insert("msg.setSZ.on".into(), "ເປີດ Auto size ສໍາລັບ {} ແລ້ວ".into());

    m.insert("msg.setSZ.off".into(), "ປິດ Auto size ສໍາລັບ {} ແລ້ວ".into());

    m.insert(
        "msg.setSZ.error".into(),
        "ການຕັ້ງຄ່າຂະດັດບໍ່ຖືກຕ້ອງ ການໃຊ້ງານ: config size all|file|dir ON|OFF".into(),
    );

    m.insert(
        "msg.setSZ.slow_warn".into(),
        "ຄ່າເຕືອນ: Auto size ໃຊ້ --care; ທຸກຄັ້ງ cd/teleport ອາດຊ້າລົ້ຽງ".into(),
    );

    m.insert(
        "msg.setSZ.usage".into(),
        "ການໃຊ້ງານ: config size all|file|dir ON|OFF".into(),
    );

    m.insert("msg.setUC.status".into(), "Update check: {}".into());

    m.insert("msg.setUC.on".into(), "ເປີດແຈ້ງເຕືອນເວີຊັນໃໝ່ລາຍວັນແລ້ວ".into());

    m.insert("msg.setUC.off".into(), "ປິດແຈ້ງເຕືອນເວີຊັນໃໝ່ແລ້ວ".into());

    m.insert(
        "msg.setUC.error".into(),
        "ການໃຊ້ງານ: config update_check ON|OFF".into(),
    );

    m.insert(
        "msg.update.available".into(),
        "ມີ NTC {} ໃໝ່ (ເຈົ້າໃຊ້ {}) — ລັນ 'ntc --upgrade' ໃນ {} ຫຼືເບິ່ງ {}".into(),
    );

    m.insert("msg.setIdle.status".into(), "ຄຳແນະນຳຕອນຫວ່າງ: {}".into());

    m.insert(
        "msg.setIdle.on".into(),
        "ເປີດຄຳແນະນຳຕອນຫວ່າງ: prompt ຫວ່າງຈະສອນຄຳສັ່ງເທື່ອລະອັນ".into(),
    );

    m.insert("msg.setIdle.off".into(), "ປິດຄຳແນະນຳຕອນຫວ່າງ".into());

    m.insert(
        "msg.setIdle.error".into(),
        "ຄ່າທີ່ບໍ່ຮູ້ຈັກ: {} (ໃຊ້ ON ຫຼື OFF)".into(),
    );

    m.insert(
        "msg.setIV.error".into(),
        "ວິທີໃຊ້: config intro_view ON|OFF".into(),
    );
    m.insert(
        "msg.setIV.off".into(),
        "ປິດມຸມມອງເລີ່ມຕົ້ນແລ້ວ (ບໍ່ມີໂລໂກ້, ບໍ່ມີແຈ້ງເຕືອນ ntpkg ຫຼື watcher).".into(),
    );
    m.insert(
        "msg.setIV.on".into(),
        "ເປີດມຸມມອງເລີ່ມຕົ້ນແລ້ວ (ໂລໂກ້, ແຈ້ງເຕືອນ ntpkg ແລະ watcher).".into(),
    );
    m.insert("msg.setIV.status".into(), "ມຸມມອງເລີ່ມຕົ້ນ: {}".into());
    m.insert(
        "msg.setTD.error".into(),
        "ວິທີໃຊ້: config todo format <txt|md|json|toml|yaml|html>".into(),
    );
    m.insert(
        "msg.setTD.set".into(),
        "ຕັ້ງຮູບແບບ todo ເປັນ {} ແລ້ວ (ໄຟລ໌: future_todo.{}).".into(),
    );
    m.insert("msg.setTD.status".into(), "ຮູບແບບ todo: {}".into());
    m.insert("msg.setSN.status".into(), "ຄຳນຳໜ້າຊື່ຮູບພາບ: {}".into());
    m.insert("msg.setSN.set".into(), "ຮູບພາບຈະຖືກບັນທຶກເປັນ {}_<n>.png".into());
    m.insert(
        "msg.setSN.error".into(),
        "ຄຳນຳໜ້າຊື່ຮູບ '{}' ບໍ່ຖືກຕ້ອງ ໃຊ້ຕົວອັກສອນ ຕົວເລກ '-' ຫຼື '_' 1-32 ໂຕ".into(),
    );
    m.insert("msg.showcg.label_snip_name".into(), "ຊື່ຮູບພາບ:".into());
    m.insert("msg.showcg.label_intro_view".into(), "ມຸມມອງເລີ່ມຕົ້ນ:".into());
    m.insert(
        "msg.showcg.label_serve_mdview".into(),
        "Serve mdview:".into(),
    );

    m.insert("msg.showcg.label_serve_ral".into(), "Serve ral:".into());
    m.insert("msg.showcg.label_serve_ran".into(), "Serve ran:".into());
    m.insert("msg.showcg.label_serve_mycom".into(), "Serve mycom:".into());
    m.insert(
        "msg.showcg.label_serve_calmath".into(),
        "Serve calmath:".into(),
    );
    m.insert(
        "msg.showcg.label_serve_igcare".into(),
        "Serve igcare:".into(),
    );
    m.insert(
        "msg.showcg.label_serve_deadlock".into(),
        "Serve deadlock:".into(),
    );

    m.insert(
        "msg.showcg.label_serve_tutorial".into(),
        "Serve tutorial:".into(),
    );

    m.insert(
        "msg.showcg.label_serve_network".into(),
        "ເຊີບ network:".into(),
    );

    m.insert(
        "msg.showcg.label_serve_editor".into(),
        "ເຊີບ editor:".into(),
    );

    m.insert("msg.setA.off".into(), "ແນະນຳອັດຕະໂນມັດ: ປິດ".into());
    m.insert("msg.setA.on".into(), "ແນະນຳອັດຕະໂນມັດ: ເປີດ".into());
    m.insert(
        "msg.setA.status".into(),
        "ແນະນຳອັດຕະໂນມັດ (ຂໍ້ຄວາມເງົາ): {}".into(),
    );
    m.insert("msg.setC.status".into(), "ຜົນລັບສີ: {}".into());
    m.insert("msg.setC.success".into(), "ສີ: {}".into());
    m.insert("msg.setCT.off".into(), "ເຄື່ອງມືຂຽນໂຄ້ດ: ປິດ".into());
    m.insert("msg.setCT.on".into(), "ເຄື່ອງມືຂຽນໂຄ້ດ: ເປີດ".into());
    m.insert("msg.setDebug.status".into(), "ເວລາດີບັກ: {}".into());
    m.insert("msg.setDebug.success".into(), "ເວລາດີບັກ: {}".into());
    m.insert("msg.setH.off".into(), "ປະຫວັດ: ປິດ".into());
    m.insert("msg.setH.on".into(), "ປະຫວັດ: ເປີດ".into());
    m.insert("msg.setH.path".into(), "ເສັ້ນທາງປະຫວັດ: {}".into());
    m.insert(
        "msg.setH.path_default".into(),
        "ເສັ້ນທາງປະຫວັດ: ຄ່າເລີ່ມຕົ້ນ".into(),
    );
    m.insert("msg.setH.status".into(), "ປະຫວັດ: {}".into());
    m.insert("msg.setL.status".into(), "ເລກແຖວ: {}".into());
    m.insert("msg.setL.success".into(), "ເລກແຖວ: {}".into());
    m.insert(
        "msg.setSZ.status".into(),
        "ຂະໜາດອັດຕະໂນມັດ: ໄຟລ໌ {}, ໂຟນເດີ {}".into(),
    );
    m.insert("msg.setUC.status".into(), "ກວດອັບເດດ: {}".into());
    m.insert("msg.showcg.label_code_tools".into(), "ເຄື່ອງມືຂຽນໂຄ້ດ:".into());
    m.insert("msg.showcg.label_color".into(), "ສີ:".into());
    m.insert("msg.showcg.label_dir_view".into(), "ມຸມມອງໂຟນເດີ:".into());
    m.insert("msg.showcg.label_history".into(), "ປະຫວັດ:".into());
    m.insert("msg.showcg.label_line_numbers".into(), "ເລກແຖວ:".into());
    m.insert("msg.showcg.label_max_depth".into(), "ຄວາມເລິກສູງສຸດ:".into());
    m.insert("msg.showcg.label_nfe_density".into(), "ຄວາມໜາແໜ້ນ NFE:".into());
    m.insert("msg.showcg.label_nfe_hidden".into(), "NFE ທີ່ເຊື່ອງ:".into());
    m.insert("msg.showcg.label_nfe_layout".into(), "ຮູບແບບ NFE:".into());
    m.insert("msg.showcg.label_nfe_sort".into(), "ການຈັດລຳດັບ NFE:".into());
    m.insert("msg.showcg.label_nfe_thumb".into(), "ຮູບຫຍໍ້ NFE:".into());
    m.insert("msg.showcg.label_output_path".into(), "ເສັ້ນທາງຜົນລັບ:".into());
    m.insert("msg.showcg.label_serve_arc".into(), "ເຊີບ arc:".into());
    m.insert("msg.showcg.label_serve_backup".into(), "ເຊີບ backup:".into());
    m.insert("msg.showcg.label_serve_calmath".into(), "ເຊີບ calmath:".into());
    m.insert("msg.showcg.label_serve_chess".into(), "ເຊີບ chess:".into());
    m.insert("msg.showcg.label_serve_config".into(), "ເຊີບ config:".into());
    m.insert("msg.showcg.label_serve_deadlock".into(), "ເຊີບ deadlock:".into());
    m.insert("msg.showcg.label_serve_fake".into(), "ເຊີບ fake:".into());
    m.insert("msg.showcg.label_serve_files".into(), "ເຊີບໄຟລ໌:".into());
    m.insert("msg.showcg.label_serve_git".into(), "ເຊີບ git:".into());
    m.insert("msg.showcg.label_serve_http".into(), "ເຊີບ http:".into());
    m.insert("msg.showcg.label_serve_igcare".into(), "ເຊີບ igcare:".into());
    m.insert("msg.showcg.label_serve_mdview".into(), "ເຊີບ mdview:".into());
    m.insert("msg.showcg.label_serve_mycom".into(), "ເຊີບ mycom:".into());
    m.insert("msg.showcg.label_serve_ndb".into(), "ເຊີບ ndb:".into());
    m.insert("msg.showcg.label_serve_ral".into(), "ເຊີບ ral:".into());
    m.insert("msg.showcg.label_serve_ran".into(), "ເຊີບ ran:".into());
    m.insert("msg.showcg.label_serve_theme".into(), "ເຊີບ theme:".into());
    m.insert("msg.showcg.label_serve_tutorial".into(), "ເຊີບ tutorial:".into());
    m.insert("msg.showcg.label_threads".into(), "ຈຳນວນເທຣດ:".into());
    m.insert("msg.showcg.label_watch_limit".into(), "ຂີດຈຳກັດ watch:".into());
    m.insert("msg.showcg.label_watcher".into(), "ຕົວເຝົ້າໄຟລ໌:".into());
    m.insert("msg.size.bytes_label".into(), "ໄບຕ໌:".into());
    m.insert("msg.size.human_label".into(), "ແບບອ່ານງ່າຍ:".into());
    m.insert("msg.size.path_label".into(), "ເສັ້ນທາງ: {}".into());
    m.insert("msg.size.time_label".into(), "ເວລາ:".into());
    m.insert(
        "msg.watch.limit_status".into(),
        "ຂີດຈຳກັດການສະແດງ watch: {}".into(),
    );
    m.insert("msg.watch.status".into(), "ຕົວເຝົ້າໄຟລ໌: {}".into());
    m.insert("msg.where.executable".into(), "ໄຟລ໌ ntc: {}".into());
    m.insert("msg.setDT.status".into(), "ວັນທີເວລາໃນ prompt ແມ່ນ: {}".into());
    m.insert("msg.setDT.on".into(), "ເປີດໃຊ້ວັນທີເວລາໃນ prompt ແລ້ວ".into());
    m.insert("msg.setDT.off".into(), "ປິດວັນທີເວລາໃນ prompt ແລ້ວ".into());
    m.insert("msg.setDT.error".into(), "ການໃຊ້: config datetime ON|OFF".into());
    m.insert("msg.setCS.status".into(), "ສັນຍາລັກ cursor ຂອງ prompt: {} ({})".into());
    m.insert("msg.setCS.set".into(), "ຕັ້ງສັນຍາລັກ cursor ຂອງ prompt ແລ້ວ: {} ({})".into());
    m.insert("msg.setCS.error".into(), "ການໃຊ້: config curzor_symbol <1-6> (1=> 2=$ 3=% 4=# 5=:! 6=@)".into());
}
