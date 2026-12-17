use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("ran.info_os".into(), "  os: {}".into());

    m.insert(
        "ran.info_os_other".into(),
        "  os: {} (แพลตฟอร์มนี้: {})".into(),
    );

    m.insert(
        "ran.refuse_os".into(),
        "เป้าหมาย '{}' สำหรับ {}; แพลตฟอร์มนี้คือ {}".into(),
    );

    m.insert(
        "ran.refuse_os_unknown".into(),
        "เป้าหมาย '{}' ระบุ os '{}' ที่ไม่รู้จัก — ใช้ {} หรือ \"any\"".into(),
    );

    m.insert("ran.skip_os".into(), "ข้าม {} (ไม่ใช่แพลตฟอร์มนี้)".into());

    m.insert("ran.section_platforms".into(), "แพลตฟอร์ม:".into());

    m.insert(
        "ran.desc_platforms".into(),
        " os = [\"windows\"] จำกัดเป้าหมายให้ทำงานเฉพาะแพลตฟอร์มเหล่านั้น (windows, linux, mac, android, termux, wsl) และ os = [\"linux@arch\"] จำกัดเฉพาะดิสโทรเดียว (linux@<ID หรือ ID_LIKE>); ละไว้หรือใช้ \"any\" เพื่อทุกแพลตฟอร์ม เป้าหมายหรือ dependency ของแพลตฟอร์มอื่นจะถูกข้าม ไม่ถือว่าล้มเหลว".into(),
    );

    m.insert("ran.already_exists".into(), "{} มีอยู่แล้วใน {}".into());

    m.insert(
        "ran.calling_not_allowed".into(),
        "ไม่สามารถเรียก 'ran' จากภายใน target ของ NTCRANFILE ได้".into(),
    );

    m.insert("ran.completed".into(), "คำสั่งเสร็จสมบูรณ์.".into());

    m.insert("ran.created".into(), "สร้าง {} แล้ว".into());

    m.insert(
        "ran.desc_aliases".into(),
        " คำสั่งจะถูกขยายผ่านระบบ run-alias ของ ntc ดังนั้น alias ทำงานได้ด้วย.".into(),
    );

    m.insert(
        "ran.desc_aliases2".into(),
        " ขึ้นต้นด้วย 'run ' เพื่อข้ามการขยาย alias และเรียกเป็นคำสั่งระบบโดยตรง.".into(),
    );

    m.insert(
        "ran.desc_deps".into(),
        " Target ขึ้นอยู่กับ target อื่นได้. Dependencies เรียกก่อนตามลำดับ.".into(),
    );

    m.insert(
        "ran.desc_env".into(),
        " รายการใน [env] เป็นตัวแปรสภาพแวดล้อมของทุกคำสั่ง และใช้เป็น $(NAME) ในคำสั่งได้.".into(),
    );

    m.insert(
        "ran.desc_note".into(),
        " ไม่อนุญาตให้เรียก 'ran' จากภายในคำสั่ง target ของ NTCRANFILE.".into(),
    );

    m.insert(
        "ran.desc_reserved".into(),
        " {} \u{2014} ชื่อเหล่านี้ใช้เป็นชื่อ target ไม่ได้.".into(),
    );

    m.insert(
        "ran.desc_vars".into(),
        " กำหนดตัวแปรภายใต้ [vars] และอ้างอิงด้วย $(VAR_NAME) ในคำสั่ง.".into(),
    );

    m.insert(
        "ran.desc_vars2".into(),
        " ทำงานเหมือนตัวแปร Make แต่ใช้ไวยากรณ์ $(...).".into(),
    );

    m.insert("ran.error_prefix".into(), "ran: {}".into());

    m.insert(
        "ran.dry_run.title".into(),
        "ทดลองรัน \u{2014} จะไม่เรียกคำสั่งใด ๆ.".into(),
    );

    m.insert("ran.dry_run.header".into(), "{} ใน {}".into());

    m.insert("ran.dry_run.env".into(), "ตัวแปรสภาพแวดล้อม: {}".into());

    m.insert("ran.dry_run.good".into(), "  เมื่อสำเร็จ: {}".into());

    m.insert("ran.dry_run.bad".into(), "  เมื่อล้มเหลว/ถูกยกเลิก: {}".into());

    m.insert(
        "ran.dry_run.summary".into(),
        "ทั้งหมด {} target ตามลำดับ: {}".into(),
    );

    m.insert("ran.exec_failed".into(), "ไม่สามารถเรียกคำสั่ง: {}".into());

    m.insert("ran.executing".into(), "กำลังเรียก: {}".into());

    m.insert("ran.exit_code".into(), "คำสั่งออกด้วยรหัส: {}".into());

    m.insert(
        "ran.get_cwd_failed".into(),
        "ไม่สามารถรับไดเรกทอรีปัจจุบัน: {}".into(),
    );

    m.insert(
        "ran.help_deinit_fmt".into(),
        " ntc ran deinit ลบ {} ออกจากไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "ran.help_dry_run".into(),
        " ntc ran --dry-run [target] แสดงสิ่งที่จะรันโดยไม่เรียกจริง".into(),
    );

    m.insert(
        "ran.help_help".into(),
        " ntc ran help แสดงความช่วยเหลือนี้".into(),
    );

    m.insert(
        "ran.help_init_fmt".into(),
        " ntc ran init สร้าง {} ในไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "ran.help_info".into(),
        " ntc ran info <target> แสดงไฟล์ deps คำสั่ง และลำดับการรันของ target".into(),
    );

    m.insert(
        "ran.help_list".into(),
        " ntc ran list แสดง target ที่มีทั้งหมด".into(),
    );

    m.insert(
        "ran.info_usage".into(),
        "วิธีใช้: ntc ran info <target>".into(),
    );
    m.insert("ran.info_title".into(), "เป้าหมาย: {}".into());
    m.insert("ran.info_file".into(), "  ไฟล์: {}".into());
    m.insert("ran.info_deps".into(), "  deps: {}".into());
    m.insert("ran.info_order".into(), "  ลำดับ: {}".into());
    m.insert("ran.info_command".into(), "  คำสั่ง:".into());
    m.insert("ran.info_env".into(), "  env: {}".into());
    m.insert("ran.info_good".into(), "  เมื่อสำเร็จ: {}".into());
    m.insert("ran.info_comment".into(), "  หมายเหตุ: {}".into());
    m.insert("ran.info_bad".into(), "  เมื่อล้มเหลว: {}".into());
    m.insert("ran.info_none".into(), "(ไม่มี)".into());

    m.insert(
        "ran.help_standalone".into(),
        " ntc ran เรียก target 'standalone' (ค่าเริ่มต้น)".into(),
    );

    m.insert(
        "ran.help_target".into(),
        " ntc ran <target> เรียก target เฉพาะ".into(),
    );

    m.insert(
        "ran.help_title".into(),
        "ntc ran \u{2014} ตัวเรียกงานของ ntc (เหมือน Make แต่เป็น ntc-native)".into(),
    );

    m.insert("ran.help_usage".into(), "การใช้งาน:".into());

    m.insert(
        "ran.help_shell_note".into(),
        "ใน ntc shell ไม่ต้องพิมพ์ `ntc`: `ran ...` ใช้ได้เช่นกัน".into(),
    );

    m.insert("ran.not_found".into(), "ไม่พบ {} ใน {}".into());

    m.insert("ran.remove_failed".into(), "ไม่สามารถลบ {}: {}".into());

    m.insert("ran.removed".into(), "ลบ {} แล้ว".into());

    m.insert("ran.section_aliases".into(), "Run aliases:".into());

    m.insert("ran.section_deps".into(), "Dependencies:".into());

    m.insert("ran.section_env".into(), "ตัวแปรสภาพแวดล้อม:".into());

    m.insert("ran.section_hooks".into(), "Hooks:".into());

    m.insert(
        "ran.desc_hooks".into(),
        " good runs after the target succeeds; bad runs when it fails or is aborted. Only the target you run carries its hooks — dependencies never do.".into(),
    );

    m.insert("ran.hook_good".into(), "on success".into());
    m.insert("ran.hook_bad".into(), "on failure".into());
    m.insert("ran.good_failed".into(), "[{}] good hook failed".into());
    m.insert("ran.bad_failed".into(), "[{}] bad hook failed".into());

    m.insert("ran.section_note".into(), "หมายเหตุ:".into());

    m.insert("ran.section_reserved".into(), "ชื่อ target ที่สงวนไว้:".into());

    m.insert("ran.section_vars".into(), "ตัวแปร:".into());

    m.insert("ran.terminated".into(), "คำสั่งสิ้นสุด (Ctrl+C)".into());

    m.insert("ran.check_title".into(), "ran check กำลังวิเคราะห์ {}".into());

    m.insert("ran.check_ok".into(), "{} ไม่มีปัญหา".into());

    m.insert("ran.check_problems".into(), "พบ {} ปัญหาใน {}".into());

    m.insert("ran.check_error".into(), "ข้อผิดพลาด".into());

    m.insert("ran.check_hint".into(), "คำแนะนำ".into());

    m.insert(
        "ran.help_check_fmt".into(),
        " ntc ran check วิเคราะห์ {} และรายงานทุกปัญหาพร้อมบรรทัด".into(),
    );

    m.insert(
        "ran.help_fmt".into(),
        " ntc ran fmt <toml|json|yaml> แปลง ranfile (-o <ไฟล์>, -y ข้ามคำถาม)".into(),
    );

    m.insert(
        "ran.fmt.usage".into(),
        "วิธีใช้: ran fmt <toml|json|yaml> [-o <ไฟล์>] [-y]".into(),
    );

    m.insert(
        "ran.fmt.unknown".into(),
        "ไม่รู้จักรูปแบบ '{}' ใช้ toml, json หรือ yaml".into(),
    );

    m.insert(
        "ran.fmt.current".into(),
        "รูปแบบ ranfile ที่ตั้งไว้: {} (ran init จะสร้าง {})".into(),
    );

    m.insert(
        "ran.fmt.no_file".into(),
        "ไม่พบ ranfile ที่นี่ ตั้งรูปแบบเป็น {} แล้ว; รัน `ran init` เพื่อสร้าง {}".into(),
    );

    m.insert("ran.fmt.already".into(), "{} เป็น {} อยู่แล้ว".into());

    m.insert(
        "ran.fmt.confirm".into(),
        "แปลง {} เป็น {} \u{2192} {}? [y|n] ".into(),
    );

    m.insert(
        "ran.fmt.skipped".into(),
        "ไม่ได้เขียนไฟล์ `ran init` จะสร้าง {}".into(),
    );

    m.insert(
        "ran.fmt.exists".into(),
        "{} มีอยู่แล้ว \u{2014} ลบก่อนหรือใช้ -o <ไฟล์>".into(),
    );

    m.insert("ran.fmt.written".into(), "เขียนแล้ว {}".into());

    m.insert(
        "ran.fmt.old_kept".into(),
        "{} ยังอยู่; `ran` จะเลือก {} ก่อน (ลบไฟล์เก่าเพื่อไม่ให้มีสอง ranfile)".into(),
    );

    m.insert(
        "ran.fmt.no_terminal".into(),
        "ไม่ใช่เทอร์มินัล: ใส่ -y เพื่อยืนยันการแปลง".into(),
    );

    m.insert(
        "ran.add_usage".into(),
        "วิธีใช้: ntc ran add <target> [-c <cmd>] [-d <deps>] [-os <platforms>] [-g <cmd>] [-b <cmd>] [-m <หมายเหตุ>]"
            .into(),
    );

    m.insert(
        "ran.help_add".into(),
        " ntc ran add <target> [-c <cmd>] [-m <หมายเหตุ>] สร้างหรืออัปเดต target จากบรรทัดคำสั่ง".into(),
    );

    m.insert(
        "ran.edit_usage".into(),
        "วิธีใช้: ntc ran edit <target> [-c <cmd>] [-d <deps>] [-os <platforms>] [-g <cmd>] [-b <cmd>] [-m <หมายเหตุ>]"
            .into(),
    );

    m.insert(
        "ran.help_edit".into(),
        " ntc ran edit <target> [-c <cmd>] [-m <หมายเหตุ>] แก้ target ที่มีอยู่; ช่องที่ไม่ส่งมาจะคงไว้".into(),
    );

    m.insert(
        "ran.edit_no_target".into(),
        "ไม่พบ target '{}' ใน ranfile; รัน `ntc ran add {} -c \"...\"` เพื่อสร้าง".into(),
    );

    m.insert(
        "ran.edit_no_flags".into(),
        "ไม่มีอะไรจะแก้: ใส่ -c, -d, -os, -g, -b หรือ -m อย่างน้อยหนึ่งตัว".into(),
    );

    m.insert("ran.edited".into(), "แก้ target '{}' แล้ว".into());

    m.insert(
        "ran.add_no_file".into(),
        "ไม่พบ {} ใน {}; รัน `ntc ran init` ก่อน".into(),
    );

    m.insert(
        "ran.add_cmd_required".into(),
        "target '{}' ต้องมีคำสั่ง: ใส่ -c \"...\"".into(),
    );

    m.insert(
        "ran.add_unknown_os".into(),
        "ไม่รู้จัก os '{}' \u{2014} ใช้ {}, หรือ \"any\"".into(),
    );

    m.insert("ran.add_unknown_flag".into(), "ไม่รู้จักตัวเลือก '{}'".into());

    m.insert("ran.add_unexpected".into(), "อาร์กิวเมนต์เกิน: '{}'".into());

    m.insert(
        "ran.add_reserved_name".into(),
        "'{}' เป็นชื่อสงวนและใช้เป็น target ไม่ได้".into(),
    );

    m.insert("ran.added".into(), "เพิ่ม target '{}' แล้ว".into());

    m.insert("ran.updated".into(), "อัปเดต target '{}' แล้ว".into());

    m.insert(
        "ran.add_invalid_toml".into(),
        "ranfile ไม่ใช่ TOML ที่ถูกต้อง: {}".into(),
    );

    m.insert(
        "ran.add_targets_not_table".into(),
        "'targets' ใน ranfile ไม่ใช่ตาราง".into(),
    );

    m.insert(
        "ran.add_target_not_table".into(),
        "target '{}' ใน ranfile ไม่ใช่ตาราง".into(),
    );

    m.insert("ran.bad_failed".into(), "[{}] hook bad ล้มเหลว".into());
    m.insert("ran.good_failed".into(), "[{}] hook good ล้มเหลว".into());
    m.insert(
        "ran.desc_hooks".into(),
        " good ทำงานหลัง target สำเร็จ; bad ทำงานเมื่อล้มเหลวหรือถูกยกเลิก เฉพาะ target ที่คุณรันมี hook — dependency ไม่มี".into(),
    );
    m.insert("ran.hook_bad".into(), "เมื่อล้มเหลว".into());
    m.insert("ran.hook_good".into(), "เมื่อสำเร็จ".into());
    m.insert("ran.info_deps".into(), "  การพึ่งพา: {}".into());
    m.insert("ran.info_env".into(), "  สภาพแวดล้อม: {}".into());
    m.insert("ran.section_aliases".into(), "นามแฝง run:".into());
    m.insert("ran.section_deps".into(), "การพึ่งพา:".into());
    m.insert("ran.section_hooks".into(), "Hook:".into());
}
