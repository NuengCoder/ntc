use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.scan.depth_usage".into(),
        "ວິທີໃຊ້: scan ext <ນາມສະກຸນ...> [-d|--depth <n>] [-s|--size] [--care]".into(),
    );

    m.insert("cmd.scan.examples_title".into(), "ຕົວຢ່າງ:".into());

    m.insert(
        "cmd.scan.ext_usage".into(),
        "ວິທີໃຊ້: scan ext <ນາມສະກຸນ...> [-d|--depth <n>] [-s|--size] [--care]".into(),
    );

    m.insert("cmd.scan.help_ext".into(), "  scan ext <ນາມສະກຸນ...> [-d|--depth <n>] [-s|--size] [--care]  ສະແດງໄຟລ໌ຕາມນາມສະກຸນ (ບໍ່ນັບແຖວ)".into());

    m.insert(
        "cmd.scan.help_files".into(),
        "  scan files [ແບບ] [-d|--depth <n>] [-s|--size] [--care]  ສະແດງໄຟລ໌ຕາມຊື່ (* = ທັງໝົດ)".into(),
    );

    m.insert(
        "cmd.scan.help_dir".into(),
        "  scan dir [ແບບ] [-d|--depth <n>] [-s|--size] [--care]  ສະແດງໄດເຣັກທໍຣີຕາມຊື່ (* = ທັງໝົດ)"
            .into(),
    );

    m.insert("cmd.scan.help_port".into(), "  scan port [host] [--top N | --ports <spec> | --all] [--timeout MS]  ສະແກນ TCP port (ຄ່າເລີ່ມຕົ້ນ localhost, ທຸກ ports)".into());

    m.insert("cmd.scan.missing_ports".into(), "ຂາດຄ່າຫຼັງ '--ports'.".into());

    m.insert(
        "cmd.scan.missing_timeout".into(),
        "ຂາດຄ່າຫຼັງ '--timeout'.".into(),
    );

    m.insert("cmd.scan.missing_top".into(), "ຂາດຄ່າຫຼັງ '--top'.".into());

    m.insert("cmd.scan.invalid_depth".into(), "ຄວາມເລິກບໍ່ຖືກຕ້ອງ: {}".into());

    m.insert(
        "cmd.scan.invalid_timeout".into(),
        "ຄ່າ --timeout ບໍ່ຖືກຕ້ອງ: '{}'".into(),
    );

    m.insert(
        "cmd.scan.invalid_top".into(),
        "ຄ່າ --top ບໍ່ຖືກຕ້ອງ: '{}'".into(),
    );

    m.insert("cmd.scan.list_title".into(), "ຜົນສະແກນ: {}".into());

    m.insert("cmd.scan.no_files".into(), "ບໍ່ພົບໄຟລ໌ {}".into());

    m.insert("cmd.scan.port_done".into(), "ເປີດ: {} ຈາກ {} ທີ່ສະແກນ".into());

    m.insert(
        "cmd.scan.files_usage".into(),
        "ວິທີໃຊ້: scan files [ແບບ] [-d|--depth <n>] [-s|--size] [--care]".into(),
    );

    m.insert(
        "cmd.scan.dir_usage".into(),
        "ວິທີໃຊ້: scan dir [ແບບ] [-d|--depth <n>] [-s|--size] [--care]".into(),
    );

    m.insert("cmd.scan.no_dirs".into(), "ບໍ່ພົບໄດເຣັກທໍຣີ {}".into());

    m.insert("cmd.scan.total_dirs".into(), "ທັງໝົດ: {} ໄດເຣັກທໍຣີ".into());

    m.insert(
        "cmd.scan.total_dirs_size".into(),
        "ທັງໝົດ: {} ໄດເຣັກທໍຣີ ({})".into(),
    );

    m.insert("cmd.scan.port_none".into(), "ບໍ່ມີ port ເປີດຢູ່ {}".into());

    m.insert(
        "cmd.scan.port_start".into(),
        "ກຳລັງສະແກນ {} ({} ports)...".into(),
    );

    m.insert("cmd.scan.port_title".into(), "ports ທີ່ເປີດຢູ່ {}:".into());

    m.insert(
        "cmd.scan.progress".into(),
        "ກຳລັງສະແກນ {} … {}/{} ({}%) · ເປີດ {}".into(),
    );

    m.insert("cmd.scan.total_files".into(), "ທັງໝົດ: {} ໄຟລ໌".into());

    m.insert(
        "cmd.scan.total_files_size".into(),
        "ທັງໝົດ: {} ໄຟລ໌ ({})".into(),
    );

    m.insert(
        "cmd.scan.unknown_option".into(),
        "ບໍ່ຮູ້ຈັກ scan option: {}".into(),
    );

    m.insert(
        "cmd.scan.unknown_sub".into(),
        "ບໍ່ຮູ້ຈັກ scan subcommand: '{}'".into(),
    );

    m.insert(
        "cmd.scan.unexpected_arg".into(),
        "argument ບໍ່ຄາດຄິດ: '{}'".into(),
    );

    m.insert("cmd.scan.usage_title".into(), "ວິທີໃຊ້:".into());

    m.insert(
        "cmd.scan.help_waep".into(),
        "  scan waep <ໂຮສ|URL>   ຄົ້ນຫາເສັ້ນທາງເວັບ (endpoint discovery)".into(),
    );

    m.insert(
        "cmd.scan.waep_usage".into(),
        "ການໃຊ້: scan waep <ໂຮສ|ໂຮສ:ພອດ|URL[/base]> [ຕົວເລືອກ] (ເບິ່ງ: scan help)".into(),
    );

    m.insert("cmd.scan.waep_bad_target".into(), "ເປົ້າໝາຍບໍ່ຖືກຕ້ອງ: {}".into());

    m.insert(
        "cmd.scan.waep_bad_method".into(),
        "method ບໍ່ຖືກຕ້ອງ: {} (ໃຊ້ GET ຫຼື HEAD)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_status".into(),
        "ລາຍການ status ບໍ່ຖືກຕ້ອງ: {}".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_depth".into(),
        "ຄວາມເລິກບໍ່ຖືກຕ້ອງ: {} (1-4)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_concurrency".into(),
        "ຈຳນວນພ້ອມກັນບໍ່ຖືກຕ້ອງ: {} (1-64)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_timeout".into(),
        "ເວລາໝົດບໍ່ຖືກຕ້ອງ: {} (>=50 ms)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_header".into(),
        "header ບໍ່ຖືກຕ້ອງ: {} (ຮູບແບບ 'Name: value')".into(),
    );

    m.insert(
        "cmd.scan.waep_start".into(),
        "ກຳລັງກວດ {} ດ້ວຍ {} ເສັ້ນທາງ...".into(),
    );

    m.insert(
        "cmd.scan.waep_none".into(),
        "ບໍ່ມີເສັ້ນທາງໃດຕອບສະໜອງໃນ {}".into(),
    );

    m.insert("cmd.scan.waep_summary".into(), "ພົບ {} ລາຍການ".into());

    m.insert("cmd.scan.waep_elapsed".into(), "ໃຊ້ເວລາ: {} ms".into());

    m.insert("cmd.scan.waep_saved".into(), "ບັນທຶກແລ້ວ: {}".into());

    m.insert("cmd.scan.waep_save_failed".into(), "ບັນທຶກ {} ບໍ່ໄດ້: {}".into());

    m.insert(
        "cmd.scan.waep_wordlist_failed".into(),
        "ອ່ານ wordlist {} ບໍ່ໄດ້: {}".into(),
    );

    m.insert(
        "cmd.scan.waep_empty_wordlist".into(),
        "wordlist {} ບໍ່ມີລາຍການທີ່ໃຊ້ໄດ້".into(),
    );

    m.insert("cmd.scan.waep_flags_title".into(), "ຕົວເລືອກ:".into());

    m.insert(
        "cmd.scan.waep_flags".into(),
        "-w, --wordlist <ຟາຍ>      ໃຊ້ wordlist ຂອງຕົນເອງ (ໜຶ່ງເສັ້ນທາງຕໍ່ແຖວ)\n  -x, --ext <ນາມສະກຸນ,...>  ທົດສອບ word.ext ສຳລັບແຕ່ລະນາມສະກຸນ\n  -m, --method GET|HEAD      HTTP method (ຄ່າເລີ່ມຕົ້ນ GET)\n  -s, --status <ລະຫັດ,...>   ລະຫັດສະຖານະທີ່ຖືວ່າພົບ, ຄັ່ນດ້ວຍຈຸນພາກ\n      --all                  ສະແດງທຸກສະຖານະ ລວມ 404\n  -r, --recursive            ລົງໄປໃນເສັ້ນທາງທີ່ພົບ\n  -d, --depth <1-4>          ຄວາມເລິກ (ຄ່າເລີ່ມຕົ້ນ 1)\n  -c, --concurrency <1-64>   ຈຳນວນ probe ພ້ອມກັນ (ຄ່າເລີ່ມຕົ້ນ 16)\n      --timeout <ms>         ເວລາລໍຕໍ່ probe (ຄ່າເລີ່ມຕົ້ນ 4000)\n  -H, --header ຊື່:ຄ່າ      ເພີ່ມ header (ໃຊ້ຊ້ຳໄດ້)\n  -A, --user-agent <ua>      User-Agent header\n  -o, --output <ຟາຍ>        ບັນທຶກຜົນລົງຟາຍ\n  -q, --quiet                ສະແດງສະເພາະສະຫຼຸບ\n  -h, --help                 ສະແດງຄວາມຊ່ວຍເຫຼືອນີ້".into(),
    );

    m.insert("cmd.scan.waep_options_title".into(), "ຄຳອະທິບາຍ:".into());

    m.insert(
        "cmd.scan.waep_options".into(),
        "target        host, host:port, url ຫຼື url/base (scheme ເລີ່ມຕົ້ນ http)\n  paths         ເສັ້ນທາງເຕັມທີ່ເປີດໃນບຣາວເຊີໄດ້: .../api ຈະສະແດງ /api/files\n  ສະຖານະ 405  ຖືວ່າພົບ (ເສັ້ນທາງມີຢູ່ ແຕ່ method ນີ້ບໍ່ຮອງຮັບ)\n  recursion     ລົງໄປສະເພາະທີ່ເບິ່ງຄືໂຟນເດີ (ບໍ່ມີຈຸດ)".into(),
    );

    m.insert(
        "cmd.scan.waep_unreachable".into(),
        "ບໍ່ມີການຕອບສະໜອງຈາກ {} - ກວດເບິ່ງໂຮສ, ພອດ ແລະ scheme (DNS/ການເຊື່ອມຕໍ່/TLS ລົ້ມເຫຼວ)".into(),
    );

    m.insert(
        "cmd.scan.waep_some_failed".into(),
        "{} ຈາກ {} probe ບໍ່ມີການຕອບສະໜອງ (ໝົດເວລາ ຫຼື ຖືກປະຕິເສດການເຊື່ອມຕໍ່)".into(),
    );

    m.insert(
        "cmd.scan.help_pid".into(),
        "  scan pid [localhost] [--sort memory|pid|name] [--filter <text>] [--min-memory <size>] [--max-memory <size>] [--offset <n>] [--limit <n>]  ສະແດງໂປຣເຊສຂອງເຄື່ອງນີ້".into(),
    );

    m.insert(
        "cmd.scan.listen_unavailable".into(),
        "ອ່ານຊອກເກັດທີ່ລໍຮັບຂອງເຄື່ອງນີ້ບໍ່ໄດ້ ({}); ລາຍງານສະເພາະຜົນການເຊື່ອມຕໍ່ TCP".into(),
    );

    m.insert(
        "cmd.scan.pid_auth_no_tty".into(),
        "SSH ຢືນຢັນຕົວຕົນກັບ {} ບໍ່ສຳເລັດ; ບໍ່ມີເທີມິນັລໃຫ້ໃສ່ລະຫັດຜ່ານ (ໃຊ້ --key ຫຼື --pass-env)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_filter".into(),
        "ຂໍ້ຄວາມກັ່ນຕອງຫວ່າງບໍ່ໄດ້".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_host".into(),
        "ໂຮສບໍ່ຖືກຕ້ອງ: '{}'".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_limit".into(),
        "ຄ່າ --limit ບໍ່ຖືກຕ້ອງ: '{}' (ໃຊ້ຈຳນວນເຕັມບວກ)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_max_memory".into(),
        "ຄ່າ --max-memory ບໍ່ຖືກຕ້ອງ: '{}' (ເຊັ່ນ 512K, 100MB, 1.5GB)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_min_memory".into(),
        "ຄ່າ --min-memory ບໍ່ຖືກຕ້ອງ: '{}' (ເຊັ່ນ 512K, 100MB, 1.5GB)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_offset".into(),
        "ຄ່າ --offset ບໍ່ຖືກຕ້ອງ: '{}' (ໃຊ້ຈຳນວນເຕັມທີ່ບໍ່ຕິດລົບ)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_port".into(),
        "ພອດບໍ່ຖືກຕ້ອງ: '{}'".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_range".into(),
        "--min-memory ຕ້ອງບໍ່ຫຼາຍກວ່າ --max-memory".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_sort".into(),
        "ຄ່າ --sort ບໍ່ຖືກຕ້ອງ: '{}' (ໃຊ້ memory, pid ຫຼື name)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_timeout".into(),
        "ຄ່າ --timeout ບໍ່ຖືກຕ້ອງ: '{}'".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_user".into(),
        "ຊື່ຜູ້ໃຊ້ SSH ຫວ່າງບໍ່ໄດ້".into(),
    );

    m.insert(
        "cmd.scan.pid_connecting".into(),
        "ກຳລັງເຊື່ອມຕໍ່ {} ຜ່ານ SSH...".into(),
    );

    m.insert("cmd.scan.pid_done".into(), "ລວມ {} ໂປຣເຊສ".into());

    m.insert(
        "cmd.scan.pid_done_limited".into(),
        "ສະແດງ {} ຈາກ {} ໂປຣເຊສ".into(),
    );

    m.insert(
        "cmd.scan.pid_header".into(),
        "      PID  ຊື່                               ຄວາມຈຳ".into(),
    );

    m.insert(
        "cmd.scan.pid_local_only".into(),
        "scan pid ສະແດງສະເພາະເຄື່ອງນີ້; '{}' ເປັນເປົ້າໝາຍທາງໄກ (ໃຊ້ ps ເທິງໂຮສນັ້ນ)".into(),
    );

    m.insert(
        "cmd.scan.pid_missing".into(),
        "ບໍ່ມີຄ່າຫຼັງ '{}'".into(),
    );

    m.insert(
        "cmd.scan.pid_no_match".into(),
        "ບໍ່ພົບໂປຣເຊສທີ່ກົງກັບ '{}' ເທິງ {}".into(),
    );

    m.insert(
        "cmd.scan.pid_no_match_range".into(),
        "ບໍ່ພົບໂປຣເຊສທີ່ໃຊ້ {} ເທິງ {}".into(),
    );

    m.insert(
        "cmd.scan.pid_no_match_range_filter".into(),
        "ບໍ່ພົບໂປຣເຊສທີ່ກົງກັບ '{}' ແລະ ໃຊ້ຄວາມຈຳ {} ເທິງ {}".into(),
    );

    m.insert("cmd.scan.pid_none".into(), "ບໍ່ພົບໂປຣເຊສເທິງ {}".into());

    m.insert(
        "cmd.scan.pid_offset_empty".into(),
        "ບໍ່ມີໂປຣເຊສທີ່ຕຳແໜ່ງ {} (ກົງພຽງ {} ລາຍການ)".into(),
    );

    m.insert(
        "cmd.scan.pid_password_prompt".into(),
        "ລະຫັດຜ່ານສຳລັບ {}: ".into(),
    );

    m.insert(
        "cmd.scan.pid_profile_bad".into(),
        "ໂປຣໄຟລ໌ nssh '{}' ມີໂຮສ ຫຼື ພອດທີ່ບໍ່ຖືກຕ້ອງ".into(),
    );

    m.insert(
        "cmd.scan.pid_profile_error".into(),
        "ອ່ານໂປຣໄຟລ໌ nssh ບໍ່ໄດ້: {}".into(),
    );

    m.insert(
        "cmd.scan.pid_ps_empty".into(),
        "'{}' ບໍ່ສົ່ງແຖວໂປຣເຊສກັບມາ".into(),
    );

    m.insert(
        "cmd.scan.pid_ps_failed".into(),
        "ສະແດງໂປຣເຊສເທິງ {} ບໍ່ໄດ້ (ລອງ POSIX ps ແລະ PowerShell ແລ້ວ): {}".into(),
    );

    m.insert(
        "cmd.scan.pid_ps_status".into(),
        "'{}' ອອກດ້ວຍສະຖານະ {}".into(),
    );

    m.insert(
        "cmd.scan.pid_ps_status_msg".into(),
        "'{}' ອອກດ້ວຍສະຖານະ {}: {}".into(),
    );

    m.insert(
        "cmd.scan.pid_range_between".into(),
        "ລະຫວ່າງ {} ຫາ {}".into(),
    );

    m.insert("cmd.scan.pid_range_max".into(), "ບໍ່ເກີນ {}".into());

    m.insert("cmd.scan.pid_range_min".into(), "ຢ່າງໜ້ອຍ {}".into());

    m.insert(
        "cmd.scan.pid_remote_failed".into(),
        "ຄົ້ນຫາໂປຣເຊສເທິງ {} ຜ່ານ SSH ລົ້ມເຫຼວ: {}".into(),
    );

    m.insert("cmd.scan.pid_title".into(), "ໂປຣເຊສເທິງ {}:".into());

    m.insert(
        "cmd.scan.pid_title_remote".into(),
        "ໂປຣເຊສເທິງ {} (ຜ່ານ SSH):".into(),
    );

    m.insert(
        "cmd.scan.pid_usage".into(),
        "ວິທີໃຊ້: scan pid [localhost] [--sort memory|pid|name] [--desc] [--filter <text>] [--min-memory <size>] [--max-memory <size>] [--offset <n>] [--limit <n>]".into(),
    );
}
