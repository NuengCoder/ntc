use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "misc.qur.usage".into(),
        "ວິທີໃຊ້: qur [glob] [-s \"pattern\"] [-rp \"replacement\"] [-dp] [-d <depth>] [-l <limit>] [-x] [-z] [-h|-g|-w]"
            .into(),
    );

    m.insert(
        "misc.qur.example1".into(),
        " qur # ສະແດງໄຟລ໌ທີ່ກົງກັບ glob ເລີ່ມຕົ້ນ *.* (ແບບເອີ້ນຊ້ຳ)".into(),
    );

    m.insert(
        "misc.qur.example2".into(),
        " qur *.rs -s \"TODO|FIXME\" # ສະຫຼຸບຕໍ່ໄຟລ໌ (ຄຳໃດຄຳໜຶ່ງ)".into(),
    );

    m.insert(
        "misc.qur.example3".into(),
        " qur *.rs -sxzg \"TODO|FIXME\" -dp # ຂໍ້ຄວາມກົງຕົວ ແຍກຕົວພິມ ລົງທ້າຍ".into(),
    );

    m.insert(
        "misc.qur.example4".into(),
        " qur *.md -s \"old\" -rp \"new\" -d 3 # ເບິ່ງຕົວຢ່າງ, ຢືນຢັນ, ແທນທີ່".into(),
    );

    m.insert("misc.qur.searching".into(), "ກຳລັງຄົ້ນຫາໄຟລ໌...".into());

    m.insert("misc.qur.no_files".into(), "qur: ບໍ່ມີໄຟລ໌ທີ່ກົງກັບ '{}'".into());

    m.insert("misc.qur.no_matches".into(), "qur: ບໍ່ພົບ '{}'".into());

    m.insert("misc.qur.files_header".into(), "ໄຟລ໌ທີ່ກົງກັບຄຳຄົ້ນ ({})：".into());

    m.insert(
        "misc.qur.summary_header".into(),
        "ຜົນທີ່ກົງກັບ \"{}\" ({} ແຖວ ໃນ {} ໄຟລ໌):".into(),
    );

    m.insert(
        "misc.qur.summary_hint".into(),
        "ເພີ່ມ -dp ເພື່ອເບິ່ງແຖວລາຍລະອຽດ (ຄື gs) ຫຼື -rp \"new\" ເພື່ອແທນທີ່".into(),
    );

    m.insert(
        "misc.qur.replace_preview".into(),
        "ແທນທີ່ \"{}\" ດ້ວຍ \"{}\" — {} ຕຳແໜ່ງ ໃນ {} ໄຟລ໌:".into(),
    );

    m.insert(
        "misc.qur.confirm".into(),
        "ແທນທີ່ {} ຕຳແໜ່ງ ໃນ {} ໄຟລ໌? [y/N]:".into(),
    );

    m.insert("misc.qur.cancelled".into(), "ຍົກເລີກການແທນທີ່ແລ້ວ".into());

    m.insert(
        "misc.qur.replaced".into(),
        "ແທນທີ່ {} ຕຳແໜ່ງ ໃນ {} ໄຟລ໌ແລ້ວ".into(),
    );

    m.insert(
        "misc.qur.skipped".into(),
        "ຂ້າມ {} ໄຟລ໌ (ອ່ານ/ຂຽນບໍ່ສຳເລັດ)".into(),
    );

    m.insert(
        "misc.qur.many_results".into(),
        "qur: ພົບ {} ລາຍການ ສະແດງພຽງ 5,000 ລາຍການທຳອິດ ກະລຸນາຈຳກັດການຄົ້ນຫາ".into(),
    );

    m.insert(
        "misc.qur.replace_needs_select".into(),
        "qur: -rp ຕ້ອງໃຊ້ -s \"<pattern>\" (ເຊັ່ນ qur *.* -s \"old\" -rp \"new\")".into(),
    );

    m.insert(
        "misc.qur.display_needs_select".into(),
        "qur: -dp ຕ້ອງໃຊ້ -s \"<pattern>\" (ເຊັ່ນ qur *.* -s \"foo\" -dp)".into(),
    );

    m.insert(
        "misc.qur.empty_select".into(),
        "qur: -s ຕ້ອງມີ pattern (ເຊັ່ນ -s \"foo\")".into(),
    );

    m.insert(
        "misc.qur.empty_replace".into(),
        "qur: -rp ຕ້ອງມີຂໍ້ຄວາມແທນທີ່ (ເຊັ່ນ -rp \"bar\")".into(),
    );

    m.insert(
        "misc.qur.stdin_needs_select".into(),
        "qur: ຂໍ້ມູນທີ່ pipe ເຂົ້າມາຕ້ອງໃຊ້ -s \"<pattern>\" (ເຊັ່ນ cmd | qur -s \"foo\")".into(),
    );

    m.insert(
        "misc.qur.mode_conflict".into(),
        "qur: -h, -g ແລະ -w ໃຊ້ພ້ອມກັນບໍ່ໄດ້ (ເລືອກຢ່າງໜຶ່ງ)".into(),
    );

    m.insert(
        "misc.qel.usage".into(),
        "ການໃຊ້: qel 'PATTERN { ACTION }' [ໄຟລ໌...]  |  qel -f program.qel [ໄຟລ໌...]  |  qel -e 'PROGRAM' [ໄຟລ໌...]".into(),
    );
    m.insert(
        "misc.qel.example1".into(),
        " qel '{ print $1, $3 }' data.txt".into(),
    );
    m.insert(
        "misc.qel.example2".into(),
        " qel -F, --header '{ total += $amount } END { print total }' data.csv".into(),
    );
    m.insert(
        "misc.qel.example3".into(),
        " gs TODO | qel '/urgent/ { n++ } END { print n }'".into(),
    );
    m.insert(
        "misc.qel.example4".into(),
        " qel --json-lines '{ print $name }' events.jsonl".into(),
    );
    m.insert(
        "misc.qel.parse_error".into(),
        "qel: ຂໍ້ຜິດພາດໄວຍາກອນ: {}".into(),
    );
    m.insert(
        "misc.qel.runtime_error".into(),
        "qel: ຂໍ້ຜິດພາດຂະນະທຳງານ: {}".into(),
    );
    m.insert("misc.qel.input_error".into(), "qel: ຂໍ້ຜິດພາດອິນພຸດ: {}".into());
    m.insert("misc.qel.usage_error".into(), "qel: ຂໍ້ຜິດພາດການໃຊ້: {}".into());
    m.insert(
        "misc.qel.unknown_flag".into(),
        "qel: ບໍ່ຮູ້ຈັກຕົວເລືອກ (ໃຊ້ --help ເພື່ອເບິ່ງແຟລັກທີ່ຮອງຮັບ).".into(),
    );
    m.insert(
        "misc.qel.no_program".into(),
        "qel: ບໍ່ໄດ້ໃສ່ໂປຣແກຣມ (ໃຊ້ໂປຣແກຣມໃນເຄື່ອງໝາຍຄຳເວົ້າ, -e ຫຼື -f).".into(),
    );
    m.insert(
        "misc.qel.no_input".into(),
        "qel: ບໍ່ມີອິນພຸດ; ໃສ່ໄຟລ໌ ຫຼືສົ່ງຂໍ້ຄວາມຜ່ານໄພປ໌.".into(),
    );
    m.insert(
        "misc.qel.program_file_error".into(),
        "qel: ອ່ານໄຟລ໌ໂປຣແກຣມ '{}' ບໍ່ໄດ້: {}".into(),
    );
    m.insert(
        "misc.qel.input_file_error".into(),
        "qel: ອ່ານອິນພຸດບໍ່ໄດ້: {}".into(),
    );

    m.insert(
        "misc.head.usage".into(),
        "ວິທີໃຊ້: head [N] [file] (N ຄ່າເລີ່ມຕົ້ນ 10; ຖ້າບໍ່ລະບຸໄຟລ໌ຈະອ່ານຈາກ pipe)".into(),
    );

    m.insert(
        "misc.tail.usage".into(),
        "ວິທີໃຊ້: tail [N] [file] (N ຄ່າເລີ່ມຕົ້ນ 10; ຖ້າບໍ່ລະບຸໄຟລ໌ຈະອ່ານຈາກ pipe)".into(),
    );

    m.insert(
        "misc.betw.usage".into(),
        "ວິທີໃຊ້: betw A[:B] [file] (A/B: ແຖວ, f|s|h=ທຳອິດ, l|g|e=ສຸດທ້າຍ, m=ກາງ, fm|mf=25%, ml|lm=75%, ffm/llm/fml/lmf=ໜຶ່ງໃນແປດ, Np=ເປີເຊັນ; ຖ້າບໍ່ລະບຸໄຟລ໌ຈະອ່ານຈາກ pipe)"
            .into(),
    );

    m.insert(
        "misc.betw.invalid_range".into(),
        "betw: ຊ່ວງ '{}' ບໍ່ຖືກຕ້ອງ (ໃຊ້ A:B ເປັນເລກແຖວ, ຊື່ຫຍໍ້ f/l/m ຫຼື Np ເປີເຊັນ)".into(),
    );

    m.insert(
        "misc.skip.usage".into(),
        "ວິທີໃຊ້: skip [N] [file]  |  skip -x <lines> [file] (ຖ້າບໍ່ລະບຸໄຟລ໌ຈະອ່ານຈາກ pipe)".into(),
    );

    m.insert(
        "misc.window.bad_arg".into(),
        "{}: ອາກິວເມັນທີ່ບໍ່ຄາດຄິດ '{}'".into(),
    );

    m.insert(
        "misc.window.no_input".into(),
        "{}: ບໍ່ມີ input (ໃຫ້ pipe ເຂົ້າມາ ຫຼື ລະບຸໄຟລ໌)".into(),
    );

    m.insert(
        "misc.sort.usage".into(),
        "ວິທີໃຊ້: sort [-r] [-n] [-u] [-f] [file]  (ອ່ານ input ທີ່ pipe ເຂົ້າມາເມື່ອບໍ່ລະບຸໄຟລ໌)".into(),
    );

    m.insert("misc.sort.bad_arg".into(), "sort: ຕົວເລືອກທີ່ບໍ່ຮູ້ຈັກ '{}'".into());

    m.insert(
        "misc.rev.usage".into(),
        "ວິທີໃຊ້: rev [-u] [file]  (ຍ້ອນຕົວອັກສອນຂອງແຕ່ລະແຖວ; -u ຈະສະຫຼັບລຳດັບແຖວຈາກລຸ່ມຂຶ້ນເທິງແທນ; ອ່ານ input ທີ່ pipe ເຂົ້າມາເມື່ອບໍ່ລະບຸໄຟລ໌)".into(),
    );

    m.insert(
        "misc.rev.bad_arg".into(),
        "rev: ອາກິວເມັນທີ່ບໍ່ຄາດຄິດ '{}' (ວິທີໃຊ້: rev [-u] [file])".into(),
    );

    m.insert(
        "misc.trim.usage".into(),
        "ວິທີໃຊ້: trim <pattern> [ຂໍ້ຄວາມ]   (ຫຼື: <ຄຳສັ່ງ> | trim <pattern> [...])".into(),
    );

    m.insert(
        "misc.trim.empty_pattern".into(),
        "trim: pattern ຕ້ອງບໍ່ຫວ່າງ".into(),
    );

    m.insert(
        "misc.clear.type_help".into(),
        "ພິມ 'help' ສຳລັບຄຳສັ່ງທີ່ມີ, 'exit' ເພື່ອອອກ.".into(),
    );

    m.insert(
        "misc.clear.welcome".into(),
        "ຍິນດີຕ້ອນຮັບສູ່ ntc {} - Navigate, Toolkit, Center".into(),
    );

    m.insert(
        "misc.ds.example1".into(),
        " ds src # ຄົ້ນຫາດ້ວຍ config depth".into(),
    );

    m.insert(
        "misc.ds.example2".into(),
        " ds src -d 3 # ຄົ້ນຫາສູງເຖິງ 3 ລະດັບ".into(),
    );

    m.insert(
        "misc.ds.example3".into(),
        " ds test # ກົງບາງສ່ວນ: ຊອກເຫັນ test_utils/ ອື່ນໆ.".into(),
    );

    m.insert(
        "misc.ds.usage".into(),
        "Usage: ds <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.fs.example1".into(),
        " fs main.c # ຄົ້ນຫາດ້ວຍ config depth".into(),
    );

    m.insert(
        "misc.fs.example2".into(),
        " fs main.c -d 5 # ຄົ້ນຫາສູງເຖິງ 5 ລະດັບ".into(),
    );

    m.insert(
        "misc.fs.example3".into(),
        " fs main # ກົງບາງສ່ວນ: ຊອກເຫັນ main_helper.c ອື່ນໆ.".into(),
    );

    m.insert(
        "misc.fs.usage".into(),
        "Usage: fs <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.fsc.copied".into(),
        "ສຳເນົາ '{}' ໃສ່ clipboard ແລ້ວ!".into(),
    );

    m.insert(
        "misc.fsc.copy_prompt".into(),
        "ສຳເນົາໃສ່ clipboard ບໍ? (y/N): ".into(),
    );

    m.insert("misc.fsc.done_opt".into(), "0. ສຳເລັດ".into());

    m.insert("misc.fsc.done_str".into(), "ສຳເລັດ.".into());

    m.insert(
        "misc.fsc.example1".into(),
        " fsc main.rs # ຄົ້ນຫາຈາກນັ້ນເລືອກໄຟລ໌ເພື່ອສະແດງ".into(),
    );

    m.insert(
        "misc.fsc.example2".into(),
        " fsc main.rs -c # ຄົ້ນຫາ path ທີ່ຖືກ ignore ນຳ".into(),
    );

    m.insert("misc.fsc.found".into(), "ພົບໄຟລ໌ {} ສຳລັບ \"{}\":".into());

    m.insert("misc.fsc.invalid_input".into(), "ຂໍ້ມູນເຂົ້າບໍ່ຖືກຕ້ອງ.".into());

    m.insert("misc.fsc.invalid_selection".into(), "ການເລືອກບໍ່ຖືກຕ້ອງ.".into());

    m.insert("misc.fsc.not_file".into(), "path ທີ່ເລືອກບໍ່ແມ່ນໄຟລ໌.".into());

    m.insert("misc.fsc.select_prompt".into(), "ເລືອກໄຟລ໌ເພື່ອສະແດງ: ".into());

    m.insert("misc.fsc.skipped".into(), "ຂ້າມ (ບໍ່ຮອງຮັບຮູບແບບ): {}".into());

    m.insert(
        "misc.fsc.usage".into(),
        "Usage: fsc <pattern> [-d <depth>] [-c|--care] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.gs.example1".into(),
        " gs main # ຄົ້ນຫາເນື້ອໃນໄຟລ໌ດ້ວຍຄວາມເລິກຈາກ config".into(),
    );

    m.insert(
        "misc.gs.example2".into(),
        " gs main -d 5 # ຄົ້ນຫາສູງເຖິງ 5 ລະດັບ".into(),
    );

    m.insert(
        "misc.gs.example3".into(),
        " gs -I main # ແບບໂຕ້ຕອບ (ເລື່ອນເບິ່ງຜົນ, Enter ເພື່ອເປີດ)".into(),
    );

    m.insert(
        "misc.gs.example4".into(),
        " gs -I main -d 3 # ແບບໂຕ້ຕອບດ້ວຍຄວາມເລິກ 3 ລະດັບ".into(),
    );

    m.insert(
        "misc.gs.example5".into(),
        " gs main -d 5 -l 10 # ສະແດງພຽງ 10 ລາຍການທຳອິດ".into(),
    );

    m.insert(
        "misc.gs.example6".into(),
        " gs main -p \"*.rs\" # ຄົ້ນສະເພາະໄຟລ໌ທີ່ກົງ glob".into(),
    );

    m.insert(
        "misc.gs.example7".into(),
        " gs main -s size # ຮຽງຕາມຂະໜາດໄຟລ໌ (line|path|size, -s ເປົ່າ = line)".into(),
    );

    m.insert(
        "misc.gs.example8".into(),
        " gs error\\|warning # ຄົ້ນຫາແບບ OR: ກົງກັບຄຳໃດຄຳໜຶ່ງ (a\\|b)".into(),
    );

    m.insert(
        "misc.gs.example9".into(),
        " gs -w main # ສະເພາະແຖວທີ່ເປັນ 'main' ທັງແຖວ".into(),
    );

    m.insert(
        "misc.gs.example10".into(),
        " gs -z Main -h # ຕົວພິມກົງ, ແຖວເລີ່ມດ້ວຍ 'Main'".into(),
    );

    m.insert(
        "misc.gs.pager.header".into(),
        " gs: {}/{} ລາຍການ | ໜ້າ {}/{} (10/ໜ້າ) ".into(),
    );

    m.insert("misc.gs.pager.hint_help".into(), "?=ຊ່ວຍເຫຼືອ".into());
    m.insert("misc.gs.pager.hint_pattern".into(), "f=ຮູບແບບ".into());
    m.insert(
        "misc.gs.pager.hint_filters".into(),
        "x/h/g/w/z=ຕົວກອງ".into(),
    );
    m.insert("misc.gs.pager.hint_open".into(), "Enter/e=ເປີດ".into());
    m.insert("misc.gs.pager.hint_row".into(), "0-9=ແຖວ".into());
    m.insert("misc.gs.pager.hint_move".into(), "j/k".into());
    m.insert("misc.gs.pager.hint_page".into(), "n/p".into());
    m.insert("misc.gs.pager.hint_context".into(), "c=ບໍລິບົດ ({}/{})".into());
    m.insert("misc.gs.pager.hint_quit".into(), "q=ອອກ".into());
    m.insert("misc.gs.pager.help_title".into(), "GS ແບບໂຕ້ຕອບ — ປຸ່ມ".into());
    m.insert(
        "misc.gs.pager.help_body".into(),
        "  j/k, ຂຶ້ນ/ລົງ        ເລື່ອນ             n/p, ຊ່ອງຫວ່າງ, ຊ້າຍ/ຂວາ  ປ່ຽນໜ້າ\n  0-9                ໄປແຖວ           Home/End              ທຳອິດ/ສຸດທ້າຍ\n  Enter/e            ເປີດໃນເອດິເຕີ      f  ຮູບແບບ   c  ບໍລິບົດ\n  x ຂໍ້ຄວາມກົງຕົວ  z ຕົວພິມ  h ເລີ່ມຕົ້ນ  g ສິ້ນສຸດ  w ທັງແຖວ".into(),
    );
    m.insert(
        "misc.gs.pager.help_close".into(),
        "Esc ຫຼື q ປິດການຊ່ວຍເຫຼືອ  ·  ກົດ ? ເປີດອີກ  ·  q ອອກຈາກ gs -I".into(),
    );
    m.insert("misc.gs.pager.hint_type".into(), "ພິມຮູບແບບ".into());
    m.insert("misc.gs.pager.hint_accept".into(), "Enter=ຕົກລົງ".into());
    m.insert("misc.gs.pager.hint_cancel".into(), "Esc=ຍົກເລີກ".into());
    m.insert("misc.gs.pager.pattern_box".into(), "ຮູບແບບ: ".into());
    m.insert("misc.gs.pager.searching".into(), "ກຳລັງຄົ້ນຫາ…".into());

    m.insert(
        "misc.gs.i_renamed".into(),
        "gs: -i ປ່ຽນເປັນ -I ແລ້ວ (gs -I ເປີດຕົວແບ່ງໜ້າແບບໂຕ້ຕອບ)".into(),
    );

    m.insert(
        "misc.gs.mode_conflict".into(),
        "gs: ໃຊ້ -h, -g ແລະ -w ຮ່ວມກັນບໍ່ໄດ້ (ເລືອກໄດ້ທີລະຕົວ)".into(),
    );

    m.insert(
        "misc.gs.no_pipe_path".into(),
        "gs: -p ໃຊ້ກັບ piped input ບໍ່ໄດ້ (pipe ສົ່ງຂໍ້ຄວາມ ບໍ່ແມ່ນໄຟລ໌)".into(),
    );

    m.insert(
        "misc.gs.pipe_sort_only_line".into(),
        "gs: piped input ໃຊ້ໄດ້ແຄ່ -s line (path/size ຕ້ອງໃຊ້ໄຟລ໌)".into(),
    );

    m.insert("misc.gs.searching".into(), "ກຳລັງຄົ້ນຫາເນື້ອໃນ...".into());

    m.insert(
        "misc.gs.searching_header".into(),
        "ກຳລັງຄົ້ນຫາເນື້ອໃນ \"{}\" (ຄວາມເລິກ: {})...".into(),
    );

    m.insert("misc.gs.depth_unlimited".into(), "ບໍ່ຈຳກັດ".into());

    m.insert(
        "misc.gs.many_results".into(),
        "gs: ພົບ {} ລາຍການ, ສະແດງ 5,000 ທຳອິດ. ຈຳກັດການຄົ້ນຫາໃຫ້ແຄບລົງ.".into(),
    );

    m.insert(
        "misc.gs.usage".into(),
        "Usage: gs <pattern> [-d <depth>] [-l <limit>] [-A <n>] [-B <n>] [-I] [-x] [-h|-g|-w] [-z] [-p <glob>]... [-s [line|path|size]]"
            .into(),
    );

    m.insert("misc.wi.not_dir".into(), "wi: ບໍ່ແມ່ນໄດເຣັກທໍຣີ: '{}'".into());

    m.insert("misc.wi.start_error".into(), "wi: ເຝົ້າລະວັງບໍ່ໄດ້: {}".into());

    m.insert("misc.wi.usage".into(), "ການໃຊ້: wi [path] [-c|--cmd <cmd>] [-d|--delay <ວິນາທີ>] [-l|--log]".into());

    m.insert(
        "misc.locate.example1".into(),
        " locate main.c # ຄົ້ນຫາໄຟລ໌ ແລະ dirs (config depth)".into(),
    );

    m.insert(
        "misc.locate.example2".into(),
        " locate main.c -d 5 # ຄົ້ນຫາສູງເຖິງ 5 ລະດັບ".into(),
    );

    m.insert(
        "misc.locate.example3".into(),
        " locate main # ກົງບາງສ່ວນ: ຊອກເຫັນ main.c, main_helper/ ອື່ນໆ.".into(),
    );

    m.insert(
        "misc.locate.header".into(),
        "{} ສຳລັບ \"{}\" ({} ຜົນ):".into(),
    );

    m.insert(
        "misc.locate.label_didyoumean".into(),
        "ທ່ານໝາຍຄວາມວ່າບໍ?".into(),
    );

    m.insert("misc.locate.label_exact".into(), "ກົງທີ່ແນ່ນອນ".into());

    m.insert("misc.locate.label_partial".into(), "ກົງບາງສ່ວນ".into());

    m.insert(
        "misc.locate.no_results".into(),
        "\nບໍ່ມີຜົນສຳລັບ \"{}\"\n".into(),
    );

    m.insert(
        "misc.locate.usage".into(),
        "Usage: locate <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("misc.mkd.created".into(), "ສ້າງໄດເຣັກທໍຣີ: {}".into());

    m.insert("misc.mkd.error".into(), "mkd: {}: {}".into());

    m.insert("misc.mkd.missing".into(), "mkd: ຂາດ operand".into());

    m.insert("misc.mkf.created".into(), "ສ້າງໄຟລ໌: {}".into());

    m.insert("misc.mkf.error".into(), "mkf: {}: {}".into());

    m.insert("misc.mkf.exists".into(), "ມີຢູ່ແລ້ວ: {}".into());

    m.insert("misc.mkf.missing".into(), "mkf: ຂາດ operand".into());

    m.insert(
        "misc.ne.create_failed".into(),
        "ບໍ່ສາມາດສ້າງ template: {}".into(),
    );

    m.insert(
        "misc.ne.created_hyper".into(),
        "ສ້າງ hyper project: {}".into(),
    );

    m.insert(
        "misc.ne.created_super".into(),
        "ສ້າງ super template: {}".into(),
    );

    m.insert("misc.ne.created_template".into(), "ສ້າງ template: {}".into());

    m.insert("misc.ne.editor_error".into(), "Editor error: {}".into());

    m.insert(
        "misc.ne.file_missing".into(),
        "ບໍ່ພົບໄຟລ໌: {} ໃຊ້ --init <file> ຫຼື --super <file> ເພື່ອສ້າງ".into(),
    );

    m.insert(
        "misc.ne.hyper_error".into(),
        "Hyper project error: {}".into(),
    );

    m.insert("misc.ne.missing_file".into(), "ne: ຂາດ operand ໄຟລ໌".into());

    m.insert("misc.ne.one_file".into(), "ສ້າງໄດ້ພຽງໜຶ່ງໄຟລ໌ໃນເວລາດຽວ".into());

    m.insert(
        "misc.ne.open_not_created".into(),
        "ໄຟລ໌ -I ຕ້ອງເປັນໜຶ່ງໃນໄຟລ໌ທີ່ກຳລັງສ້າງ: {}".into(),
    );

    m.insert(
        "misc.ne.opened_welcome".into(),
        "ເປີດໜ້າຈໍ welcome ໃນ {}".into(),
    );

    m.insert(
        "misc.ne.usage_open".into(),
        "ການໃຊ້: -I <file> ຕ້ອງເປັນ argument ສຸດທ້າຍ (ໄຟລ໌ດຽວເທົ່ານັ້ນ)".into(),
    );

    m.insert(
        "misc.ne.usage_hyper".into(),
        "Usage: ne --hyper <name> --lang <lang> (name ຕ້ອງບໍ່ມີ extension)".into(),
    );

    m.insert(
        "misc.pathcp.copied".into(),
        "ສຳເນົາ path ໃສ່ clipboard: {}".into(),
    );

    m.insert("misc.pip.found".into(), "ພົບ pip ທີ່: {}".into());

    m.insert(
        "misc.pip.not_found".into(),
        "ບໍ່ພົບ pip ໃນໄດເຣັກທໍຣີ venv/Scripts".into(),
    );

    m.insert("misc.rmd.error".into(), "rmd: {}: {}".into());

    m.insert("misc.rmd.missing".into(), "rmd: ຂາດ operand".into());

    m.insert("misc.rmd.not_dir".into(), "rmd: '{}' ບໍ່ແມ່ນໄດເຣັກທໍຣີ".into());

    m.insert("misc.rmd.not_exist".into(), "rmd: '{}' ບໍ່ມີຢູ່".into());

    m.insert("misc.rmd.removed".into(), "ລຶບໄດເຣັກທໍຣີ: {}".into());

    m.insert("misc.rmd.no_match".into(), "rmd: ບໍ່ມີໄດເຣັກທໍຣີກົງກັບ '{}'".into());

    m.insert(
        "misc.rmd.pattern_matches".into(),
        "ມີ {} ໄດເຣັກທໍຣີກົງກັບ '{}':".into(),
    );

    m.insert("misc.rmd.confirm_delete".into(), "ລຶບ {} ໄດເຣັກທໍຣີບໍ?".into());

    m.insert("misc.rmd.cancelled".into(), "ຍົກເລີກແລ້ວ".into());

    m.insert(
        "misc.rmd.deadlock_vault_admin_only".into(),
        "rmd: '{}' ມີ deadlock vault ລຶບໄດ້ໂດຍ root/ຜູ່ດູ້ແຕ່ດາຍເທັກ".into(),
    );

    m.insert("misc.rmf.error".into(), "rmf: {}: {}".into());

    m.insert(
        "misc.rmf.is_dir".into(),
        "rmf: '{}' ເປັນໄດເຣັກທໍຣີ (ໃຊ້ rmd ແທນ)".into(),
    );

    m.insert("misc.rmf.missing".into(), "rmf: ຂາດ operand".into());

    m.insert("misc.rmf.not_exist".into(), "rmf: '{}' ບໍ່ມີຢູ່".into());

    m.insert("misc.rmf.no_match".into(), "rmf: ບໍ່ມີໄຟລ໌ກົງກັບ '{}'".into());

    m.insert(
        "misc.rmf.pattern_matches".into(),
        "ມີ {} ໄຟລ໌ກົງກັບ '{}':".into(),
    );

    m.insert(
        "misc.rmf.confirm_delete".into(),
        "ລຶບ {} ໄຟລ໌ທີ່ກົງກັບ '{}' ບໍ?".into(),
    );

    m.insert(
        "misc.rmf.confirm_again".into(),
        "ແນ່ໃຈບໍ? {} ໄຟລ໌ຈະຖືກລຶບຖາວອນ".into(),
    );

    m.insert("misc.rmf.cancelled".into(), "ຍົກເລີກແລ້ວ".into());

    m.insert("misc.rmf.removed".into(), "ລຶບແລ້ວ: {}".into());

    m.insert(
        "misc.rmf.deadlock_vault_admin_only".into(),
        "rmf: '{}' ເປັນ deadlock vault ລືບໄດ້ໂດຍ root/ຜູ່ດູ້ແຕ່ດາຍເທັກ".into(),
    );

    m.insert(
        "misc.rnmd.bad_pattern".into(),
        "rnmd: '{}' ແລະ '{}' ຕ້ອງມີ '*' ຈຳນວນເທົ່າກັນ".into(),
    );

    m.insert(
        "misc.rnmd.clear_failed".into(),
        "rnmd: ລຶບເປົ້າໝາຍເກົ່າ '{}' ບໍ່ໄດ້".into(),
    );

    m.insert("misc.rnmd.error".into(), "rnmd: {}".into());

    m.insert(
        "misc.rnmd.exists".into(),
        "rnmd: '{}' ມີຢູ່ແລ້ວ (ໃຊ້ -f|--force ເພື່ອຂຽນທັບ)".into(),
    );

    m.insert("misc.rnmd.missing".into(), "rnmd: ຂາດ operand".into());

    m.insert(
        "misc.rnmd.no_match".into(),
        "rnmd: ບໍ່ມີໄດເຣັກທໍຣີທີ່ກົງກັບ '{}'".into(),
    );

    m.insert("misc.rnmd.not_dir".into(), "rnmd: '{}' ບໍ່ແມ່ນໄດເຣັກທໍຣີ".into());

    m.insert("misc.rnmd.not_exist".into(), "rnmd: '{}' ບໍ່ມີຢູ່".into());

    m.insert(
        "misc.rnmd.pattern_done".into(),
        "ປ່ຽນຊື່ແລ້ວ {} ໄດເຣັກທໍຣີທີ່ກົງກັບ '{}'".into(),
    );

    m.insert(
        "misc.rnmd.pattern_exists".into(),
        "rnmd: '{}' ມີຢູ່ແລ້ວ — ບໍ່ໄດ້ປ່ຽນຊື່ໃດໆ ເພີ່ມ -f|--force ເພື່ອຂຽນທັບ".into(),
    );

    m.insert(
        "misc.rnmd.pattern_new".into(),
        "rnmd: '{}' ເປັນຮູບແບບ ດັ່ງນັ້ນ '{}' ຕ້ອງເປັນຮູບແບບດ້ວຍ (ມີ '*')".into(),
    );

    m.insert(
        "misc.rnmd.renamed".into(),
        "ປ່ຽນຊື່ໄດເຣັກທໍຣີ '{}' -> '{}'".into(),
    );

    m.insert(
        "misc.rnmd.sub_done".into(),
        "ປ່ຽນຊື່ {} ໄດເຣັກທໍຣີແລ້ວ: ປ່ຽນ '{}' ເປັນ '{}'".into(),
    );

    m.insert(
        "misc.rnmd.same".into(),
        "rnmd: ຕົ້ນທາງ ແລະ ປາຍທາງ ເປັນໄດເຣັກທໍຣີດຽວກັນ: '{}'".into(),
    );

    m.insert(
        "misc.rnmd.usage".into(),
        " ການໃຊ້: rnmd <old|pattern> <new|pattern> [-f] ຫຼື rnmd -s <text> [-rp <text>] [-e|--ext <ext,...>] [dir]".into(),
    );

    m.insert(
        "misc.rnmf.bad_pattern".into(),
        "rnmf: '{}' ແລະ '{}' ຕ້ອງມີ '*' ຈຳນວນເທົ່າກັນ".into(),
    );

    m.insert(
        "misc.rnmf.cannot_overwrite_dir".into(),
        "rnmf: ຂຽນທັບໄດເຣັກທໍຣີ '{}' ດ້ວຍໄຟລ໌ບໍ່ໄດ້".into(),
    );

    m.insert(
        "misc.rnmf.clear_failed".into(),
        "rnmf: ລຶບເປົ້າໝາຍເກົ່າ '{}' ບໍ່ໄດ້".into(),
    );

    m.insert("misc.rnmf.error".into(), "rnmf: {}".into());

    m.insert(
        "misc.rnmf.exists".into(),
        "rnmf: '{}' ມີຢູ່ແລ້ວ (ໃຊ້ -f|--force ເພື່ອຂຽນທັບ)".into(),
    );

    m.insert(
        "misc.rnmf.is_dir".into(),
        "rnmf: '{}' ເປັນໄດເຣັກທໍຣີ (ໃຊ້ rnmd ແທນ)".into(),
    );

    m.insert("misc.rnmf.missing".into(), "rnmf: ຂາດ operand".into());

    m.insert("misc.rnmf.no_match".into(), "rnmf: ບໍ່ມີໄຟລ໌ທີ່ກົງກັບ '{}'".into());

    m.insert("misc.rnmf.not_exist".into(), "rnmf: '{}' ບໍ່ມີຢູ່".into());

    m.insert(
        "misc.rnmf.pattern_done".into(),
        "ປ່ຽນຊື່ແລ້ວ {} ໄຟລ໌ທີ່ກົງກັບ '{}'".into(),
    );

    m.insert(
        "misc.rnmf.pattern_exists".into(),
        "rnmf: '{}' ມີຢູ່ແລ້ວ — ບໍ່ໄດ້ປ່ຽນຊື່ໃດໆ ເພີ່ມ -f|--force ເພື່ອຂຽນທັບ".into(),
    );

    m.insert(
        "misc.rnmf.pattern_new".into(),
        "rnmf: '{}' ເປັນຮູບແບບ ດັ່ງນັ້ນ '{}' ຕ້ອງເປັນຮູບແບບດ້ວຍ (ມີ '*')".into(),
    );

    m.insert("misc.rnmf.renamed".into(), "ປ່ຽນຊື່ '{}' -> '{}'".into());

    m.insert(
        "misc.rnmf.sub_done".into(),
        "ປ່ຽນຊື່ {} ໄຟລ໌ແລ້ວ: ປ່ຽນ '{}' ເປັນ '{}'".into(),
    );

    m.insert(
        "misc.rnmf.same".into(),
        "rnmf: ຕົ້ນທາງ ແລະ ປາຍທາງ ເປັນໄຟລ໌ດຽວກັນ: '{}'".into(),
    );

    m.insert(
        "misc.rnmf.usage".into(),
        " ການໃຊ້: rnmf <old|pattern> <new|pattern> [-f] ຫຼື rnmf -s <text> [-rp <text>] [-e|--ext <ext,...>] [dir]".into(),
    );

    m.insert("misc.mv.error".into(), "mv: {}".into());

    m.insert(
        "misc.mv.exists".into(),
        "mv: ເປົ້າໝາຍມີຢູ່ແລ້ວ: '{}' (ໃຊ້ -f ເພື່ອຂຽນທັບ)".into(),
    );

    m.insert("misc.mv.missing".into(), "mv: ຂາດ operand".into());

    m.insert("misc.mv.moved".into(), "ຍ້າຍ '{}' -> '{}' ແລ້ວ".into());

    m.insert("misc.mv.not_exist".into(), "mv: ບໍ່ພົບຕົ້ນທາງ: '{}'".into());

    m.insert("misc.mv.no_match".into(), "mv: ບໍ່ມີໄຟລ໌ທີ່ກົງກັບ '{}'".into());

    m.insert(
        "misc.mv.dst_dir".into(),
        "mv: ປາຍທາງຕ້ອງເປັນໂຟນເດີ: '{}'".into(),
    );

    m.insert("misc.mv.wild_done".into(), "ຍ້າຍ {} ໄຟລ໌ໄປຍັງ '{}' ແລ້ວ".into());

    m.insert(
        "misc.mv.usage".into(),
        "Usage: mv <src|@tp|pattern> <dst|@tp> [-f]".into(),
    );

    m.insert("misc.cp.error".into(), "cp: {}".into());

    m.insert(
        "misc.cp.exists".into(),
        "cp: ເປົ້າໝາຍມີຢູ່ແລ້ວ: '{}' (ໃຊ້ -f ເພື່ອຂຽນທັບ)".into(),
    );

    m.insert("misc.cp.missing".into(), "cp: ຂາດ operand".into());

    m.insert("misc.cp.copied".into(), "ສຳເນົາ '{}' -> '{}' ແລ້ວ".into());

    m.insert("misc.cp.not_exist".into(), "cp: ບໍ່ພົບຕົ້ນທາງ: '{}'".into());

    m.insert("misc.cp.no_match".into(), "cp: ບໍ່ມີໄຟລ໌ທີ່ກົງກັບ '{}'".into());

    m.insert(
        "misc.cp.dst_dir".into(),
        "cp: ປາຍທາງຕ້ອງເປັນໂຟນເດີ: '{}'".into(),
    );

    m.insert(
        "misc.cp.wild_done".into(),
        "ສຳເນົາ {} ໄຟລ໌ໄປຍັງ '{}' ແລ້ວ".into(),
    );

    m.insert(
        "misc.cp.same".into(),
        "cp: ຕົ້ນທາງແລະປາຍທາງແມ່ນໄຟລ໌ດຽວກັນ: '{}'".into(),
    );

    m.insert(
        "misc.cp.usage".into(),
        "Usage: cp <src|@tp|pattern> <dst|@tp> [-f]".into(),
    );

    m.insert(
        "misc.say.example1".into(),
        " say \"hello world\" --loop 5 -n # 5 ແຖວ".into(),
    );

    m.insert(
        "misc.say.example2".into(),
        " say \"hello world\" --loop 3 -t # 1 ແຖວ, 3 ຄັ້ງ".into(),
    );

    m.insert(
        "misc.say.loop_exceed".into(),
        "ຄ່າ --loop ເກີນສູງສຸດ ({}), ກຳລັງຈຳກັດ".into(),
    );

    m.insert(
        "misc.say.loop_invalid".into(),
        "ຄ່າ --loop '{}' ບໍ່ຖືກຕ້ອງ, ໃຊ້ 1".into(),
    );

    m.insert(
        "misc.say.loop_requires".into(),
        "--loop ຕ້ອງເປັນຈຳນວນ, ໃຊ້ 1".into(),
    );

    m.insert(
        "misc.say.loop_warning".into(),
        "ຄ່າ --loop ບໍ່ສາມາດນ້ອຍກວ່າ 1, ໃຊ້ 1".into(),
    );

    m.insert(
        "misc.say.usage".into(),
        "Usage: say <text> [--loop N] [-n|-t]".into(),
    );

    m.insert(
        "misc.nprintf.usage".into(),
        "Usage: nprintf <format> [arguments...]".into(),
    );

    m.insert(
        "misc.nprintf.example1".into(),
        " nprintf \"%s ມີ %d ລາຍການ\\n\" cart 3 # ຈັດຮູບແບບໜຶ່ງແຖວ".into(),
    );

    m.insert(
        "misc.nprintf.example2".into(),
        " nprintf \"%.2f%%\\n\" 93.5 # ຄວາມກວ້າງແລະຄວາມແມ່ນຍຳ".into(),
    );

    m.insert(
        "misc.nprintf.invalid_number".into(),
        "nprintf: '{}': ຕົວເລກບໍ່ຖືກຕ້ອງ".into(),
    );

    m.insert(
        "misc.show_env.activate_hint".into(),
        "ເຮັດວຽກ 'python_activate' ເພື່ອເປີດໃຊ້ virtual environment".into(),
    );

    m.insert(
        "misc.show_env.active".into(),
        "Virtual environment ກຳລັງ".into(),
    );

    m.insert("misc.show_env.and_more".into(), "... ແລະ {} ອີກ".into());

    m.insert("misc.show_env.cwd_label".into(), "ໄດເຣັກທໍຣີປັດຈຸບັນ:".into());

    m.insert(
        "misc.show_env.deactivate_hint".into(),
        "ເຮັດວຽກ 'deactivate' ເພື່ອອອກຈາກ virtual environment".into(),
    );

    m.insert(
        "misc.show_env.not_active".into(),
        "Virtual environment ບໍ່".into(),
    );

    m.insert("misc.show_env.not_set".into(), "(ບໍ່ໄດ້ຕັ້ງ)".into());

    m.insert("misc.show_env.os_label".into(), "OS:".into());

    m.insert(
        "misc.show_env.other_header".into(),
        "ຕົວແປ Other Python/Venv:".into(),
    );

    m.insert("misc.show_env.path_full".into(), "PATH (full):".into());

    m.insert(
        "misc.show_env.path_header".into(),
        "PATH (ສອງສາມລາຍການທຳອິດ):".into(),
    );

    m.insert("misc.show_env.shell_label".into(), "Shell:".into());

    m.insert("misc.show_env.summary_header".into(), "ສະຫຼຸບ:".into());

    m.insert("misc.show_env.sys_header".into(), "ຂໍ້ມູນລະບົບ:".into());

    m.insert(
        "misc.show_env.venv_header".into(),
        "Python Virtual Environment:".into(),
    );

    m.insert("misc.size.bytes_label".into(), "Bytes:".into());

    m.insert(
        "misc.size.calculating".into(),
        "ກຳລັງຄິດໄລ່ຂະໜາດໄດເຣັກທໍຣີ...".into(),
    );

    m.insert("misc.size.human_label".into(), "Human:".into());

    m.insert("misc.size.path_label".into(), "ເສັ້ນທາງ:".into());

    m.insert("misc.size.time_label".into(), "Time:".into());

    m.insert("misc.size.title".into(), "ຂະໜາດໄດເຣັກທໍຣີປັດຈຸບັນ".into());

    m.insert(
        "misc.tp.example_info".into(),
        "ຕົວຢ່າງ: tp info my_project".into(),
    );

    m.insert("misc.tp.info_canonical".into(), "Canonical".into());

    m.insert("misc.tp.info_exists".into(), "Exists".into());

    m.insert("misc.tp.info_global".into(), "global".into());

    m.insert("misc.tp.info_index".into(), "Index".into());

    m.insert("misc.tp.info_name".into(), "Name".into());

    m.insert("misc.tp.info_path".into(), "Path".into());

    m.insert("misc.tp.info_source".into(), "Source".into());

    m.insert("misc.tp.info_title".into(), "ຂໍ້ມູນ Teleport Savepoint".into());

    m.insert(
        "misc.tp.invalid_format".into(),
        "ຮູບແບບບໍ່ຖືກຕ້ອງ. ໃຊ້: tp rnm <old> to <new>".into(),
    );

    m.insert("misc.tp.not_found".into(), "ບໍ່ພົບ Savepoint '{}'".into());

    m.insert(
        "misc.tp.type_help".into(),
        "ພິມ 'tp help' ສຳລັບການໃຊ້ງານ.".into(),
    );

    m.insert(
        "misc.tp.unknown_subcmd".into(),
        "tp subcommand ບໍ່ຮູ້ຈັກ: {}".into(),
    );

    m.insert(
        "misc.tp.usage_add".into(),
        "Usage: tp add <name> [path]".into(),
    );

    m.insert("misc.tp.usage_info".into(), "Usage: tp info <name>".into());

    m.insert(
        "misc.tp.usage_jump".into(),
        "Usage: tp jump <name|number>".into(),
    );

    m.insert(
        "misc.tp.usage_rm".into(),
        "Usage: tp rm <name|number>[, <name|number>, ...]".into(),
    );

    m.insert(
        "misc.tp.usage_rnm".into(),
        "Usage: tp rnm <old_name> to <new_name>".into(),
    );

    m.insert("misc.tpb.unknown".into(), "tpb option ບໍ່ຮູ້ຈັກ: {}".into());

    m.insert("misc.tpb.usage".into(), "Usage:".into());

    m.insert(
        "misc.tpb.usage_basic".into(),
        " tpb - Teleport ກັບໄປຕຳແໜ່ງກ່ອນໜ້າ".into(),
    );

    m.insert(
        "misc.tpb.usage_clear".into(),
        " tpb clear - ລຶບ teleport history".into(),
    );

    m.insert(
        "misc.tpb.usage_history".into(),
        " tpb history - ສະແດງ teleport history".into(),
    );

    m.insert("cmd.ui.status".into(), "ໂໝດ UI: {}".into());
    m.insert("cmd.ui.mode_normal".into(), "normal".into());
    m.insert("cmd.ui.mode_modern".into(), "modern".into());
    m.insert("cmd.ui.set_normal".into(), "ຕັ້ງໂໝດ UI ເປັນ normal ແລ້ວ".into());
    m.insert("cmd.ui.set_modern".into(), "ຕັ້ງໂໝດ UI ເປັນ modern ແລ້ວ".into());
    m.insert(
        "cmd.ui.error".into(),
        "ui: ບໍ່ຮູ້ໂໝດ '{}' (ໃຊ້ normal ຫຼື modern)".into(),
    );

    m.insert("misc.venva.activated".into(), "ເປີດໃຊ້ແລ້ວ: {}".into());

    m.insert(
        "misc.venva.activating".into(),
        "ກຳລັງເປີດໃຊ້ virtual environment: {}".into(),
    );

    m.insert(
        "misc.venva.active_info".into(),
        "Virtual environment ເປີດໃຊ້ງານແລ້ວ. ຄຳສັ່ງ pip ແລະ python ຈະໃຊ້ environment ນີ້.".into(),
    );

    m.insert(
        "misc.venva.already_in".into(),
        "ຢູ່ໃນ virtual environment ແລ້ວ. ໃຊ້ 'deactivate' ເພື່ອອອກກ່ອນ.".into(),
    );

    m.insert("misc.venva.failed".into(), "ເປີດໃຊ້ບໍ່ສຳເລັດ: {}".into());

    m.insert(
        "misc.venva.no_script".into(),
        "ບໍ່ພົບ activate script ໃນ: {}".into(),
    );

    m.insert(
        "misc.venva.not_found".into(),
        "ບໍ່ພົບ virtual environment. Usage: python_activate <venv_name>".into(),
    );

    m.insert(
        "misc.venvd.deactivated".into(),
        "ປິດໃຊ້ງານ virtual environment ແລ້ວ".into(),
    );

    m.insert(
        "misc.venvd.not_in_venv".into(),
        "ບໍ່ໄດ້ຢູ່ໃນ virtual environment".into(),
    );

    m.insert(
        "misc.show_env.ntc_header".into(),
        "ຕົວແປສະພາບແວດລ້ອມຂອງ NTC:".into(),
    );

    m.insert(
        "misc.show_env.ntc_empty".into(),
        "(ຍັງບໍ່ໄດ້ຕັ້ງ — ໃຊ້: config env NAME value)".into(),
    );

    m.insert(
        "misc.show_env.ntc_local".into(),
        "local (ntconfig.toml)".into(),
    );

    m.insert(
        "misc.show_env.ntc_global".into(),
        "global (ຄອນຟິກ ntc)".into(),
    );

    m.insert("misc.show_env.ntc_session".into(), "ເຊສຊັນ (-os)".into());

    m.insert("misc.show_env.os_header".into(), "ສະພາບແວດລ້ອມ OS:".into());

    m.insert(
        "misc.show_env.os_more".into(),
        "... ແລະ ອີກ {} ລາຍການ (ໃຊ້ 'showenv --all')".into(),
    );

    m.insert(
        "misc.show_env.os_masked".into(),
        "*** (ໃຊ້ 'showenv --all' ເພື່ອສະແດງ)".into(),
    );

    m.insert(
        "misc.count.usage".into(),
        "ວິທີໃຊ້: count <needle> [text]   (ຫຼື: <command> | count <needle>)".into(),
    );

    m.insert(
        "misc.count.line_usage".into(),
        "ວິທີໃຊ້: <command> | count -l|--line   (ນັບຈຳນວນແຖວຂອງຂໍ້ມູນທີ່ pipe ເຂົ້າມາ; ບໍ່ຮັບ <needle>)".into(),
    );

    m.insert(
        "misc.count.line_no_input".into(),
        "count -l: ຕ້ອງມີຂໍ້ມູນທີ່ສົ່ງຜ່ານທໍ່ (ເຊັ່ນ: <command> | count -l)".into(),
    );

    m.insert(
        "misc.count.line_bad_flag".into(),
        "count -l: -l|--line ບໍ່ຮັບຄ່າ ແລະ ໃຊ້ຮ່ວມກັບທຸງອື່ນບໍ່ໄດ້ (ໄດ້ຮັບ '{}')".into(),
    );
    m.insert(
        "misc.exit.in_editor".into(),
        "ອອກຈາກ ntc ພາຍໃນ ntceditor ບໍ່ໄດ້ - ປິດຕົວແກ້ໄຂເພື່ອອອກ (Ctrl+Q ເຊື່ອງເທີມິນອນ)".into(),
    );
    m.insert(
        "misc.exit.no_nested_ntc".into(),
        "ຊ້ອນ shell ntc ພາຍໃນ ntceditor ບໍ່ໄດ້ - ເທີມິນອນນີ້ຣັນ ntc ຢູ່ແລ້ວ".into(),
    );
    m.insert("misc.ne.already_in_editor".into(), "ທ່ານຢູ່ໃນຕົວແກ້ໄຂແລ້ວ".into());

    m.insert(
        "misc.cp.usage".into(),
        "ວິທີໃຊ້: cp <src|@tp|pattern> <dst|@tp> [-f]".into(),
    );
    m.insert(
        "misc.ds.usage".into(),
        "ວິທີໃຊ້: ds <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );
    m.insert(
        "misc.fs.usage".into(),
        "ວິທີໃຊ້: fs <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );
    m.insert(
        "misc.fsc.usage".into(),
        "ວິທີໃຊ້: fsc <pattern> [-d <depth>] [-c|--care] [--no-fuzzy|-no-fz]".into(),
    );
    m.insert(
        "misc.locate.usage".into(),
        "ວິທີໃຊ້: locate <pattern> [-d <depth>] [--no-fuzzy|-no-fz]".into(),
    );
    m.insert(
        "misc.mv.usage".into(),
        "ວິທີໃຊ້: mv <src|@tp|pattern> <dst|@tp> [-f]".into(),
    );
    m.insert(
        "misc.ne.editor_error".into(),
        "ຕົວແກ້ໄຂຜິດພາດ: {}".into(),
    );
    m.insert(
        "misc.ne.hyper_error".into(),
        "ໂປຣເຈັກ Hyper ຜິດພາດ: {}".into(),
    );
    m.insert(
        "misc.nprintf.usage".into(),
        "ວິທີໃຊ້: nprintf <format> [arguments...]".into(),
    );
    m.insert(
        "misc.say.usage".into(),
        "ວິທີໃຊ້: say <text> [--loop N] [-n|-t]".into(),
    );
    m.insert(
        "misc.show_env.ntc_local".into(),
        "ທ້ອງຖິ່ນ (ntconfig.toml)".into(),
    );
    m.insert("misc.show_env.os_label".into(), "OS:".into());
    m.insert("misc.show_env.path_full".into(), "PATH (ເຕັມ):".into());
    m.insert("misc.show_env.shell_label".into(), "ເຊລ:".into());
    m.insert(
        "misc.show_env.venv_header".into(),
        "ສະພາບແວດລ້ອມສະເໝືອນ Python:".into(),
    );
    m.insert("misc.size.bytes_label".into(), "ໄບຕ໌:".into());
    m.insert("misc.size.human_label".into(), "ແບບອ່ານງ່າຍ:".into());
    m.insert("misc.size.time_label".into(), "ເວລາ:".into());
    m.insert("misc.tp.info_canonical".into(), "ພາດຕົ້ນສະບັບ".into());
    m.insert("misc.tp.info_exists".into(), "ມີຢູ່".into());
    m.insert("misc.tp.info_global".into(), "ທົ່ວໄປ".into());
    m.insert("misc.tp.info_index".into(), "ລຳດັບ".into());
    m.insert("misc.tp.info_name".into(), "ຊື່".into());
    m.insert("misc.tp.info_path".into(), "ເສັ້ນທາງ".into());
    m.insert("misc.tp.info_source".into(), "ແຫຼ່ງ".into());
    m.insert("misc.tp.usage_add".into(), "ວິທີໃຊ້: tp add <name> [path]".into());
    m.insert("misc.tp.usage_info".into(), "ວິທີໃຊ້: tp info <name>".into());
    m.insert(
        "misc.tp.usage_jump".into(),
        "ວິທີໃຊ້: tp jump <name|number>".into(),
    );
    m.insert(
        "misc.tp.usage_rm".into(),
        "ວິທີໃຊ້: tp rm <name|number>[, <name|number>, ...]".into(),
    );
    m.insert(
        "misc.tp.usage_rnm".into(),
        "ວິທີໃຊ້: tp rnm <old_name> to <new_name>".into(),
    );
    m.insert("misc.tpb.usage".into(), "ວິທີໃຊ້:".into());
    m.insert("misc.wi.usage".into(), "ການໃຊ້: wi [path] [-c|--cmd <cmd>] [-d|--delay <ວິນາທີ>] [-l|--log]".into());

    m.insert(
        "misc.ne.legacy_windows_unsupported".into(),
        "ຕົວແກ້ໄຂບໍ່ຮອງຮັບ Windows 7/8/8.1 ໃຊ້ `serve editor` (ຕົວແກ້ໄຂເວັບ) ຫຼື `serve http-server` ແທນ".into(),
    );

    m.insert(
        "misc.nfe.legacy_windows_unsupported".into(),
        "ຕົວສຳຫຼວດໄຟລ໌ບໍ່ຮອງຮັບ Windows 7/8/8.1 ໃຊ້ `serve editor` ຫຼື `serve http-server` ແທນ".into(),
    );
    m.insert("misc.clear.type_help".into(), "ພິມ 'help' ສຳລັບຄຳສັ່ງ, 'exit' ເພື່ອອອກ.\nTAB ວົນ ghost hint ຕໍ່ໄປ, right ເພື່ອຍອມຮັບ\nSHIFT+TAB ກັບຄືນ.".into());
    m.insert("misc.wi.usage".into(), "ການໃຊ້: wi [path] [-c|--cmd <cmd>] [-d|--delay <ວິນາທີ>] [-l|--log]".into());
    m.insert("misc.wi.missing_cmd".into(), "wi: -c/--cmd ຕ້ອງການຄຳສັ່ງ".into());
    m.insert("misc.wi.invalid_delay".into(), "wi: delay ບໍ່ຖືກຕ້ອງ '{}' (ຕ້ອງເປັນຈຳນວນວິນາທີບວກ)".into());
    m.insert("misc.wi.cmd_forbidden".into(), "wi: ປະຕິເສດການລັນ '{}' (ບໍ່ອະນຸຍາດ wi ເອງ ຫຼື ຄຳສັ່ງ TUI)".into());
    m.insert("misc.nsheet.legacy_windows_unsupported".into(), "ຕົວເບິ່ງສະເປຣດຊີດໃນເທີມິນັລບໍ່ຮອງຮັບ Windows 7/8/8.1. ໃຊ້ `serve nsheet` (ສະເປຣດຊີດເວັບ) ແທນ.".into());
}
