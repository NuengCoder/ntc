use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("ran.already_exists".into(), "{} ມີຢູ່ແລ້ວໃນ {}".into());

    m.insert(
        "ran.calling_not_allowed".into(),
        "ການເອີ້ນ 'ran' ຈາກພາຍໃນ NTCRANFILE target ບໍ່ອະນຸຍາດ".into(),
    );

    m.insert("ran.completed".into(), "ຄຳສັ່ງສຳເລັດຢ່າງຖືກຕ້ອງ.".into());

    m.insert("ran.created".into(), "ສ້າງ {} ແລ້ວ".into());

    m.insert(
        "ran.desc_aliases".into(),
        " ຄຳສັ່ງຖືກຂະຫຍາຍຜ່ານລະບົບ run-alias ຂອງ ntc, ດັ່ງນັ້ນ aliases ກໍເຮັດວຽກ".into(),
    );

    m.insert(
        "ran.desc_aliases2".into(),
        " ຕົ້ນດ້ວຍ 'run ' ເພື່ອຂ້າມການຂະຫຍາຍ alias ແລະ ເຮັດວຽກໂດຍກົງເປັນຄຳສັ່ງລະບົບ.".into(),
    );

    m.insert(
        "ran.desc_deps".into(),
        " Targets ສາມາດຂຶ້ນກັບ targets ອື່ນ. Dependencies ເຮັດວຽກກ່ອນ, ຕາມລຳດັບ.".into(),
    );

    m.insert(
        "ran.desc_env".into(),
        " ລາຍການໃນ [env] ເປັນ environment variable ຂອງທຸກຄຳສັ່ງ ແລະ ໃຊ້ເປັນ $(NAME) ໃນຄຳສັ່ງໄດ້.".into(),
    );

    m.insert(
        "ran.desc_note".into(),
        " ການເອີ້ນ 'ran' ຈາກພາຍໃນຄຳສັ່ງ NTCRANFILE target ບໍ່ອະນຸຍາດ.".into(),
    );

    m.insert(
        "ran.desc_reserved".into(),
        " init, deinit, help, list, ls, info, check, fmt \u{2014} ສິ່ງເຫຼົ່ານີ້ບໍ່ສາມາດໃຊ້ເປັນຊື່ target."
            .into(),
    );

    m.insert(
        "ran.desc_vars".into(),
        " ກຳນົດຕົວແປພາຍໃຕ້ [vars] ແລະ ອ້າງອີງດ້ວຍ $(VAR_NAME) ໃນຄຳສັ່ງ.".into(),
    );

    m.insert(
        "ran.desc_vars2".into(),
        " ພວກມັນເຮັດວຽກຄືຕົວແປ Make ແຕ່ໃຊ້ syntax $(...).".into(),
    );

    m.insert("ran.error_prefix".into(), "ran: {}".into());

    m.insert(
        "ran.dry_run.title".into(),
        "ລອງແລ່ນ \u{2014} ຈະບໍ່ຮັນຄຳສັ່ງໃດໆ.".into(),
    );

    m.insert("ran.dry_run.header".into(), "{} ໃນ {}".into());

    m.insert("ran.dry_run.env".into(), "environment: {}".into());

    m.insert("ran.dry_run.good".into(), "  ເມື່ອສຳເລັດ: {}".into());

    m.insert("ran.dry_run.bad".into(), "  ເມື່ອລົ້ມເຫຼວ/ຖືກຢຸດ: {}".into());

    m.insert(
        "ran.dry_run.summary".into(),
        "ທັງໝົດ {} target ຕາມລຳດັບ: {}".into(),
    );

    m.insert("ran.exec_failed".into(), "ເຮັດວຽກຄຳສັ່ງບໍ່ສຳເລັດ: {}".into());

    m.insert("ran.executing".into(), "ກຳລັງເຮັດວຽກ: {}".into());

    m.insert("ran.exit_code".into(), "ຄຳສັ່ງຈົບດ້ວຍ code: {}".into());

    m.insert(
        "ran.get_cwd_failed".into(),
        "ດຶງໄດເຣັກທໍຣີປັດຈຸບັນບໍ່ສຳເລັດ: {}".into(),
    );

    m.insert(
        "ran.help_deinit_fmt".into(),
        " ntc ran deinit ລຶບ {} ຈາກໄດເຣັກທໍຣີປັດຈຸບັນ".into(),
    );

    m.insert(
        "ran.help_dry_run".into(),
        " ntc ran --dry-run [target] ສະແດງສິ່ງທີ່ຈະແລ່ນ ໂດຍບໍ່ຮັນຈິງ".into(),
    );

    m.insert(
        "ran.help_help".into(),
        " ntc ran help ສະແດງຄຳຊ່ວຍເຫຼືອນີ້".into(),
    );

    m.insert(
        "ran.help_init_fmt".into(),
        " ntc ran init ສ້າງ {} ໃນໄດເຣັກທໍຣີປັດຈຸບັນ".into(),
    );

    m.insert(
        "ran.help_info".into(),
        " ntc ran info <target> ສະແດງໄຟລ໌, deps, ຄຳສັ່ງ ແລະ ລຳດັບການແລ່ນຂອງ target".into(),
    );

    m.insert(
        "ran.help_list".into(),
        " ntc ran list ລາຍຊື່ targets ທີ່ມີທັງໝົດ".into(),
    );

    m.insert(
        "ran.info_usage".into(),
        "ການໃຊ້: ntc ran info <target>".into(),
    );
    m.insert("ran.info_title".into(), "Target: {}".into());
    m.insert("ran.info_file".into(), "  ໄຟລ໌: {}".into());
    m.insert("ran.info_deps".into(), "  deps: {}".into());
    m.insert("ran.info_order".into(), "  ລຳດັບ: {}".into());
    m.insert("ran.info_command".into(), "  ຄຳສັ່ງ:".into());
    m.insert("ran.info_env".into(), "  env: {}".into());
    m.insert("ran.info_good".into(), "  ເມື່ອສຳເລັດ: {}".into());
    m.insert("ran.info_bad".into(), "  ເມື່ອລົ້ມເຫຼວ: {}".into());
    m.insert("ran.info_none".into(), "(ບໍ່ມີ)".into());

    m.insert(
        "ran.help_standalone".into(),
        " ntc ran ເຮັດວຽກ target 'standalone' (default)".into(),
    );

    m.insert(
        "ran.help_target".into(),
        " ntc ran <target> ເຮັດວຽກ target ສະເພາະ".into(),
    );

    m.insert(
        "ran.help_title".into(),
        "ntc ran \u{2014} ntc task runner (ຄື Make ແຕ່ ntc-native)".into(),
    );

    m.insert("ran.help_usage".into(), "Usage:".into());

    m.insert(
        "ran.help_shell_note".into(),
        "ໃນ ntc shell ບໍ່ຕ້ອງພິມ `ntc`: `ran ...` ໃຊ້ໄດ້ເຊັ່ນກັນ".into(),
    );

    m.insert("ran.not_found".into(), "ບໍ່ພົບ {} ໃນ {}".into());

    m.insert("ran.remove_failed".into(), "ລຶບ {} ບໍ່ສຳເລັດ: {}".into());

    m.insert("ran.removed".into(), "ລຶບ {} ແລ້ວ".into());

    m.insert("ran.section_aliases".into(), "Run aliases:".into());

    m.insert("ran.section_deps".into(), "Dependencies:".into());

    m.insert("ran.section_env".into(), "Environment:".into());

    m.insert("ran.section_hooks".into(), "Hooks:".into());

    m.insert(
        "ran.desc_hooks".into(),
        " good runs after the target succeeds; bad runs when it fails or is aborted. Only the target you run carries its hooks — dependencies never do.".into(),
    );

    m.insert("ran.hook_good".into(), "on success".into());
    m.insert("ran.hook_bad".into(), "on failure".into());
    m.insert("ran.good_failed".into(), "[{}] good hook failed".into());
    m.insert("ran.bad_failed".into(), "[{}] bad hook failed".into());

    m.insert("ran.section_note".into(), "Note:".into());

    m.insert("ran.section_reserved".into(), "ຊື່ target ທີ່ສະຫງວນ:".into());

    m.insert("ran.section_vars".into(), "Variables:".into());

    m.insert("ran.terminated".into(), "ຄຳສັ່ງຖືກຢຸດ (Ctrl+C)".into());

    m.insert("ran.check_title".into(), "ran check ກຳລັງອ່ານ {}".into());

    m.insert("ran.check_ok".into(), "{} ບໍ່ມີບັນຫາ".into());

    m.insert("ran.check_problems".into(), "ພົບ {} ບັນຫາໃນ {}".into());

    m.insert("ran.check_error".into(), "ຂໍ້ຜິດພາດ".into());

    m.insert("ran.check_hint".into(), "ຄຳແນະນຳ".into());

    m.insert(
        "ran.help_check_fmt".into(),
        " ntc ran check ອ່ານ {} ແລະ ລາຍງານທຸກບັນຫາພ້ອມແຖວ".into(),
    );

    m.insert(
        "ran.help_fmt".into(),
        " ntc ran fmt <toml|json|yaml> ແປງ ranfile (-o <ໄຟລ໌>, -y ຂ້າມຄຳຖາມ)".into(),
    );

    m.insert(
        "ran.fmt.usage".into(),
        "ການໃຊ້: ran fmt <toml|json|yaml> [-o <ໄຟລ໌>] [-y]".into(),
    );

    m.insert(
        "ran.fmt.unknown".into(),
        "ບໍ່ຮູ້ຈັກຮູບແບບ '{}' ໃຊ້ toml, json ຫຼື yaml".into(),
    );

    m.insert(
        "ran.fmt.current".into(),
        "ຮູບແບບ ranfile ທີ່ຕັ້ງໄວ້: {} (ran init ຈະສ້າງ {})".into(),
    );

    m.insert(
        "ran.fmt.no_file".into(),
        "ບໍ່ພົບ ranfile ຢູ່ນີ້. ຕັ້ງຮູບແບບເປັນ {} ແລ້ວ; ຣັນ `ran init` ເພື່ອສ້າງ {}".into(),
    );

    m.insert("ran.fmt.already".into(), "{} ເປັນ {} ຢູ່ແລ້ວ".into());

    m.insert(
        "ran.fmt.confirm".into(),
        "ແປງ {} ເປັນ {} \u{2192} {}? [y|n] ".into(),
    );

    m.insert(
        "ran.fmt.skipped".into(),
        "ບໍ່ໄດ້ຂຽນໄຟລ໌. `ran init` ຈະສ້າງ {}".into(),
    );

    m.insert(
        "ran.fmt.exists".into(),
        "{} ມີຢູ່ແລ້ວ \u{2014} ລຶບກ່ອນ ຫຼື ໃຊ້ -o <ໄຟລ໌>".into(),
    );

    m.insert("ran.fmt.written".into(), "ຂຽນແລ້ວ {}".into());

    m.insert(
        "ran.fmt.old_kept".into(),
        "{} ຍັງຢູ່; `ran` ຈະເລືອກ {} ກ່ອນ (ລຶບໄຟລ໌ເກົ່າເພື່ອບໍ່ໃຫ້ມີສອງ ranfile)".into(),
    );

    m.insert(
        "ran.fmt.no_terminal".into(),
        "ບໍ່ແມ່ນເທີມິນັລ: ໃສ່ -y ເພື່ອຢືນຢັນການແປງ".into(),
    );
}
