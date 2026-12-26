use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "msg.ignore.dir_added".into(),
        "กำลังละเว้นไดเรกทอรี: {} แล้ว".into(),
    );

    m.insert(
        "msg.ignore.dir_removed".into(),
        "เลิกละเว้นไดเรกทอรี: {} แล้ว".into(),
    );

    m.insert("msg.ignore.ext_added".into(), "กำลังละเว้นไฟล์ .{} แล้ว".into());

    m.insert("msg.ignore.ext_removed".into(), "กำลังดูแลไฟล์ .{} แล้ว".into());

    m.insert(
        "msg.ignore.file_added".into(),
        "กำลังละเว้นไฟล์: {} แล้ว".into(),
    );

    m.insert(
        "msg.ignore.file_removed".into(),
        "กำลังดูแลไฟล์: {} แล้ว".into(),
    );

    m.insert("msg.ignored.dirs".into(), "ไดเรกทอรีที่ถูกละเว้น: {}".into());

    m.insert("msg.ignored.extensions".into(), "นามสกุลที่ถูกละเว้น: {}".into());

    m.insert(
        "msg.ignored.extra_extensions".into(),
        "นามสกุลที่รองรับเพิ่มเติม: {}".into(),
    );

    m.insert(
        "msg.ignored.extra_files".into(),
        "ไฟล์ที่รองรับเพิ่มเติม: {}".into(),
    );

    m.insert("msg.ignored.files".into(), "ไฟล์ที่ถูกละเว้น: {}".into());

    m.insert(
        "msg.image.converted".into(),
        "แปลงภาพและบันทึกไปที่: {} แล้ว".into(),
    );

    m.insert("msg.image.not_found".into(), "ไม่พบภาพ: {}".into());

    m.insert(
        "msg.init.template_created".into(),
        "สร้างเทมเพลตแล้ว: {}".into(),
    );

    m.insert("msg.list.entry_format".into(), " {}".into());

    m.insert("msg.list.title".into(), "ntc {} - ฟังก์ชันบรรทัดคำสั่งที่มี:".into());

    m.insert(
        "msg.report.binary_clipboard_warning".into(),
        "รายงาน {} ไม่สามารถคัดลอกไปยังคลิปบอร์ดได้ (รูปแบบไบนารี)".into(),
    );

    m.insert(
        "msg.report.copied_to_clipboard".into(),
        "คัดลอกรายงาน {} ไปยังคลิปบอร์ดแล้ว!".into(),
    );

    m.insert("msg.report.file_saved".into(), "บันทึกไฟล์ไปที่: {} แล้ว".into());

    m.insert("msg.report.path_not_found".into(), "ไม่พบเส้นทาง: {}".into());

    m.insert(
        "msg.report.skipped_unsupported".into(),
        "ข้าม (ไม่รองรับรูปแบบ): {}".into(),
    );

    m.insert(
        "msg.setA.error".into(),
        "ค่า setA ไม่ถูกต้อง: {}. ใช้ ON หรือ OFF.".into(),
    );

    m.insert("msg.setA.off".into(), "ข้อความเลือน: OFF".into());

    m.insert("msg.setA.on".into(), "ข้อความเลือน: ON".into());

    m.insert(
        "msg.setA.status".into(),
        "ข้อความเลือน (ghost text): {}".into(),
    );

    m.insert(
        "msg.setIS.status".into(),
        "Integration shell (shell hints + ntc ps): {}".into(),
    );
    m.insert("msg.setIS.on".into(), "Integration shell: ON".into());
    m.insert("msg.setIS.off".into(), "Integration shell: OFF".into());
    m.insert(
        "msg.setIS.error".into(),
        "ค่า integration_shell ไม่ถูกต้อง: {}. ใช้ ON หรือ OFF.".into(),
    );
    m.insert(
        "msg.setIS.platform".into(),
        "แพลตฟอร์ม: {} (ตัวจัดการแพ็กเกจ: {})".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_ok".into(),
        "bash-completion: ติดตั้งแล้ว".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_missing".into(),
        "bash-completion: ยังไม่ได้ติดตั้ง — การเติมอาร์กิวเมนต์ของ bash ต้องใช้".into(),
    );
    m.insert(
        "msg.setIS.bash_completion_install".into(),
        "ติดตั้งด้วย: {}".into(),
    );
    m.insert(
        "msg.setIS.ps_windows_only".into(),
        "การเชื่อมต่อ PowerShell ใช้ได้เฉพาะบน Windows".into(),
    );
    m.insert(
        "msg.setIS.bash_linux_only".into(),
        "การเชื่อมต่อ bash ใช้ได้เฉพาะบน Linux เดสก์ท็อป".into(),
    );
    m.insert("msg.setIS.bash_missing".into(), "ไม่พบ bash ในระบบนี้".into());
    m.insert(
        "msg.setIS.bash_start_failed".into(),
        "โฮสต์ bash เริ่มต้นไม่สำเร็จ".into(),
    );
    m.insert("msg.setIS.bash_exited".into(), "bash ออกแล้ว".into());
    m.insert(
        "msg.setIS.bash_stopped".into(),
        "โฮสต์ bash ไม่ตอบสนอง".into(),
    );
    m.insert(
        "msg.setIS.zsh_macos_only".into(),
        "การเชื่อมต่อ zsh ใช้ได้เฉพาะบน macOS".into(),
    );
    m.insert("msg.setIS.zsh_missing".into(), "ไม่พบ zsh ในระบบนี้".into());
    m.insert(
        "msg.setIS.zsh_start_failed".into(),
        "โฮสต์ zsh เริ่มต้นไม่สำเร็จ".into(),
    );
    m.insert("msg.setIS.zsh_exited".into(), "zsh ออกแล้ว".into());
    m.insert("msg.setIS.zsh_stopped".into(), "โฮสต์ zsh ไม่ตอบสนอง".into());

    m.insert(
        "msg.setCT.status".into(),
        "Code tools (คอมไพเลอร์/โปรแกรมช่วยเขียนโค้ด): {}".into(),
    );
    m.insert("msg.setCT.on".into(), "Code tools: ON".into());

    m.insert("msg.setNfe.header".into(), "ค่าเริ่มต้น nfe:".into());
    m.insert("msg.setNfe.layout".into(), "  เลย์เอาต์:      {}".into());
    m.insert("msg.setNfe.thumb".into(), "  ขนาดย่อ:    {}".into());
    m.insert("msg.setNfe.density".into(), "  ความละเอียด: {}".into());
    m.insert("msg.setNfe.hidden".into(), "  ซ่อนไฟล์:    {}".into());
    m.insert("msg.setNfe.sort".into(), "  เรียงตาม:   {}".into());
    m.insert("msg.setNfe.set".into(), "nfe {}: {}".into());
    m.insert(
        "msg.setNfe.error".into(),
        "การตั้งค่าหรือค่า nfe ไม่ถูกต้อง: {} ใช้ layout half|wide|full, thumb fill|16|24|32|48, density auto|sextant|half, hidden on|off, sort name|size|date|type".into(),
    );
    m.insert("msg.setCT.off".into(), "Code tools: OFF".into());
    m.insert(
        "msg.setCT.error".into(),
        "ค่า code_tools ไม่ถูกต้อง: {}. ใช้ ON หรือ OFF.".into(),
    );

    m.insert(
        "msg.setC.error".into(),
        "ค่าสี setC ไม่ถูกต้อง: {}. ใช้ ON หรือ OFF.".into(),
    );

    m.insert("msg.setC.status".into(), "การแสดงสี: {}".into());

    m.insert("msg.setC.success".into(), "สี: {}".into());

    m.insert(
        "msg.setD.error_out_of_range".into(),
        "ค่าความลึกไม่ถูกต้อง: {}. ต้องอยู่ระหว่าง 1 ถึง 20.".into(),
    );

    m.insert(
        "msg.setD.error_parse".into(),
        "ค่าความลึกไม่ถูกต้อง: {}. ต้องเป็นจำนวนเต็มบวกระหว่าง 1 ถึง 20.".into(),
    );

    m.insert("msg.setD.status".into(), "ความลึกสูงสุดปัจจุบัน: {}".into());

    m.insert("msg.setD.success".into(), "ตั้งความลึกสูงสุดเป็น: {} แล้ว".into());

    m.insert("msg.setH.off".into(), "ประวัติ: OFF".into());

    m.insert("msg.setH.on".into(), "ประวัติ: ON".into());

    m.insert("msg.setH.path".into(), "เส้นทางประวัติ: {}".into());

    m.insert(
        "msg.setH.path_default".into(),
        "เส้นทางประวัติ: ค่าเริ่มต้น".into(),
    );

    m.insert(
        "msg.setH.path_reset".into(),
        "รีเซ็ตเส้นทางประวัติเป็นค่าเริ่มต้นแล้ว".into(),
    );

    m.insert(
        "msg.setH.path_set".into(),
        "ตั้งเส้นทางประวัติเป็น: {} แล้ว".into(),
    );

    m.insert("msg.setH.status".into(), "ประวัติ: {}".into());

    m.insert(
        "msg.setL.error".into(),
        "ค่า setL ไม่ถูกต้อง: {}. ใช้ ON หรือ OFF.".into(),
    );

    m.insert("msg.setL.status".into(), "หมายเลขบรรทัด: {}".into());

    m.insert("msg.setL.success".into(), "หมายเลขบรรทัด: {}".into());

    m.insert(
        "msg.setDebug.error".into(),
        "ค่า debug ไม่ถูกต้อง: {} ใช้ ON หรือ OFF".into(),
    );

    m.insert("msg.setDebug.status".into(), "ดีบักไทม์มิ่ง: {}".into());

    m.insert("msg.setDebug.success".into(), "ดีบักไทม์มิ่ง: {}".into());

    m.insert(
        "msg.setInfo.error".into(),
        "การใช้งาน: config info ON|OFF".into(),
    );

    m.insert("msg.setInfo.status".into(), "ข้อมูลการเรียกคำสั่ง: {}".into());

    m.insert(
        "msg.setInfo.on".into(),
        "เปิดข้อมูลการเรียกคำสั่ง (แสดงข้อความ Executing และ exit)".into(),
    );

    m.insert(
        "msg.setInfo.off".into(),
        "ปิดข้อมูลการเรียกคำสั่ง (แสดงเฉพาะผลลัพธ์ของคำสั่ง)".into(),
    );

    m.insert("msg.setO.status".into(), "เส้นทางผลลัพธ์ปัจจุบัน: {}".into());

    m.insert("msg.setO.success".into(), "ตั้งเส้นทางผลลัพธ์เป็น: {} แล้ว".into());

    m.insert(
        "msg.setT.error_out_of_range".into(),
        "จำนวนเธรดไม่ถูกต้อง: {}. ต้องอยู่ระหว่าง 1 ถึง 64.".into(),
    );

    m.insert(
        "msg.setT.error_parse".into(),
        "จำนวนเธรดไม่ถูกต้อง: {}. ต้องเป็นจำนวนเต็มบวกระหว่าง 1 ถึง 64.".into(),
    );

    m.insert("msg.setT.status".into(), "เธรดปัจจุบัน: {}".into());

    m.insert("msg.setT.success".into(), "ตั้งเธรดเป็น: {} แล้ว".into());

    m.insert("msg.showcg.box_bottom".into(), "\u{2514}{}\u{2518}".into());

    m.insert("msg.showcg.box_divider".into(), "\u{251C}{}\u{2524}".into());

    m.insert("msg.showcg.box_top".into(), "\u{250C}{}\u{2510}".into());

    m.insert("msg.showcg.label_color".into(), "สี:".into());

    m.insert("msg.showcg.label_history".into(), "ประวัติ:".into());

    m.insert(
        "msg.showcg.label_line_numbers".into(),
        "หมายเลขบรรทัด:".into(),
    );

    m.insert("msg.showcg.label_max_depth".into(), "ความลึกสูงสุด:".into());

    m.insert("msg.showcg.label_output_path".into(), "เส้นทางผลลัพธ์:".into());

    m.insert("msg.showcg.label_threads".into(), "เธรด:".into());

    m.insert("msg.showcg.label_watcher".into(), "ตัวเฝ้าดูไฟล์:".into());

    m.insert(
        "msg.showcg.label_watch_limit".into(),
        "ขีดจำกัด watch:".into(),
    );

    m.insert("msg.showcg.label_dir_view".into(), "Dir View:".into());

    m.insert(
        "msg.showcg.label_update_check".into(),
        "Update check:".into(),
    );

    m.insert("msg.showcg.label_serve_files".into(), "Serve files:".into());

    m.insert("msg.showcg.label_serve_http".into(), "Serve http:".into());

    m.insert("msg.showcg.label_serve_chess".into(), "Serve chess:".into());
    m.insert("msg.showcg.label_serve_xo".into(), "เสิร์ฟ xo:".into());
    m.insert("msg.showcg.label_serve_ndoc".into(), "เสิร์ฟ ndoc:".into());
    m.insert("msg.showcg.label_serve_nppt".into(), "เสิร์ฟ nppt:".into());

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

    m.insert("msg.showcg.title".into(), "การกำหนดค่าปัจจุบัน".into());

    m.insert("msg.size.bytes_label".into(), "ไบต์:".into());

    m.insert("msg.size.human_label".into(), "มนุษย์:".into());

    m.insert("msg.size.path_label".into(), "เส้นทาง: {}".into());

    m.insert("msg.size.time_label".into(), "เวลา:".into());

    m.insert("msg.size.title".into(), "ขนาดไดเรกทอรีปัจจุบัน".into());

    m.insert(
        "msg.teleport.error".into(),
        "ไม่สามารถเทเลพอร์ตไปยัง '{}': {}".into(),
    );

    m.insert(
        "msg.teleport.hint_list".into(),
        "ใช้ 'ntc --tp-list' เพื่อดูจุดบันทึกทั้งหมด.".into(),
    );

    m.insert(
        "msg.teleport.not_found".into(),
        "ไม่พบจุดเทเลพอร์ต: '{}'".into(),
    );

    m.insert(
        "msg.teleport.success".into(),
        "เทเลพอร์ตไปยัง '{}' -> {} แล้ว".into(),
    );

    m.insert("msg.version.format".into(), "ntc {}".into());

    m.insert(
        "msg.watch.invalid".into(),
        "ใช้ --watch ON หรือ --watch OFF".into(),
    );

    m.insert(
        "msg.watch.off".into(),
        "ตัวเฝ้าดูไฟล์: OFF (รีสตาร์ท ntc เพื่อปิดใช้งาน)".into(),
    );

    m.insert(
        "msg.watch.on".into(),
        "ตัวเฝ้าดูไฟล์: ON (รีสตาร์ท ntc เพื่อเปิดใช้งาน)".into(),
    );

    m.insert("msg.watch.status".into(), "ตัวเฝ้าดูไฟล์: {}".into());

    m.insert(
        "msg.watch.limit_status".into(),
        "ขีดจำกัดการแสดงผล watch: {}".into(),
    );

    m.insert(
        "msg.watch.limit_success".into(),
        "ตั้งขีดจำกัดการแสดงผล watch เป็น {}".into(),
    );

    m.insert(
        "msg.watch.limit_error".into(),
        "ขีดจำกัด watch ไม่ถูกต้อง: '{}' ใช้ตัวเลขที่เป็นบวก".into(),
    );

    m.insert("msg.where.current_dir".into(), "ไดเรกทอรีปัจจุบัน: {}".into());

    m.insert(
        "msg.where.executable".into(),
        "ไฟล์ปฏิบัติการของ ntc: {}".into(),
    );

    m.insert("msg.showcg.label_file_view".into(), "มุมมองไฟล์:".into());
    m.insert(
        "msg.showcg.label_auto_clear_screen".into(),
        "ล้างจออัตโนมัติ:".into(),
    );
    m.insert("msg.showcg.label_exec_info".into(), "ข้อมูลคำสั่ง:".into());

    m.insert("msg.showcg.label_auto_size".into(), "ขนาดอัตโนมัติ:".into());

    m.insert(
        "msg.showcg.auto_size_value".into(),
        "ไฟล์ {}, โฟลเดอร์ {}".into(),
    );

    m.insert("msg.setGit.status".into(), "Git integration: {}".into());

    m.insert("msg.setGit.on".into(), "เปิดใช้ Git integration แล้ว".into());

    m.insert("msg.setGit.off".into(), "ปิด Git integration แล้ว".into());

    m.insert(
        "msg.setGit.error".into(),
        "การใช้งาน: config git ON|OFF".into(),
    );

    m.insert("msg.setIV.status".into(), "Intro view: {}".into());

    m.insert(
        "msg.setIV.on".into(),
        "เปิดใช้ Intro view แล้ว (โลโก้, ข้อมูล ntpkg และ watcher)".into(),
    );

    m.insert(
        "msg.setIV.off".into(),
        "ปิด Intro view แล้ว (ไม่แสดงโลโก้, ข้อมูล ntpkg และ watcher)".into(),
    );

    m.insert(
        "msg.setIV.error".into(),
        "การใช้งาน: config intro_view ON|OFF".into(),
    );

    m.insert("msg.setSN.status".into(), "คำนำหน้าชื่อภาพหน้าจอ: {}".into());

    m.insert(
        "msg.setSN.set".into(),
        "ภาพหน้าจอจะถูกบันทึกเป็น {}_<n>.png".into(),
    );

    m.insert(
        "msg.setSN.error".into(),
        "คำนำหน้าชื่อภาพ '{}' ไม่ถูกต้อง ใช้ตัวอักษร ตัวเลข '-' หรือ '_' 1-32 ตัว".into(),
    );

    m.insert("msg.showcg.label_snip_name".into(), "ชื่อภาพหน้าจอ:".into());
    m.insert("msg.showcg.label_intro_view".into(), "Intro View:".into());
    m.insert(
        "msg.showcg.label_integration_shell".into(),
        "Integration Shell:".into(),
    );
    m.insert("msg.showcg.label_code_tools".into(), "Code Tools:".into());
    m.insert("msg.showcg.label_nfe_layout".into(), "NFE Layout:".into());
    m.insert("msg.showcg.label_nfe_thumb".into(), "NFE Thumbnail:".into());
    m.insert("msg.showcg.label_nfe_density".into(), "NFE Density:".into());
    m.insert("msg.showcg.label_nfe_hidden".into(), "NFE Hidden:".into());
    m.insert("msg.showcg.label_nfe_sort".into(), "NFE Sort:".into());

    m.insert("msg.setDV.status".into(), "Dir view: {}".into());

    m.insert("msg.setDV.on".into(), "เปิดใช้ Dir view แล้ว".into());

    m.insert("msg.setDV.off".into(), "ปิด Dir view แล้ว".into());

    m.insert(
        "msg.setDV.error".into(),
        "การใช้งาน: config dir_view ON|OFF".into(),
    );

    m.insert("msg.setFV.status".into(), "File view: {}".into());

    m.insert(
        "msg.setFV.on".into(),
        "เปิดใช้ File view แล้ว ไฟล์จะแสดงหลังจากเปลี่ยนไดเรกทอรี".into(),
    );

    m.insert("msg.setFV.off".into(), "ปิด File view แล้ว".into());

    m.insert(
        "msg.setFV.error".into(),
        "การใช้งาน: config file_view ON|OFF".into(),
    );
    m.insert(
        "msg.setACS.status".into(),
        "ล้างหน้าจออัตโนมัติเมื่อ cd/tp/tpb/gos: {}".into(),
    );
    m.insert(
        "msg.setACS.on".into(),
        "เปิดการล้างหน้าจออัตโนมัติแล้ว (การนำทางจะล้างหน้าจอ)".into(),
    );
    m.insert(
        "msg.setACS.off".into(),
        "ปิดการล้างหน้าจออัตโนมัติแล้ว (การนำทางจะเก็บข้อความเดิม)".into(),
    );
    m.insert(
        "msg.setACS.error".into(),
        "การใช้งาน: config auto_clear_screen ON|OFF".into(),
    );

    m.insert(
        "msg.setSZ.status".into(),
        "Auto size: files {}, dirs {}".into(),
    );

    m.insert(
        "msg.setSZ.target_status".into(),
        "Auto size สำหรับ {}: {}".into(),
    );

    m.insert("msg.setSZ.on".into(), "เปิดใช้ Auto size สำหรับ {} แล้ว".into());

    m.insert("msg.setSZ.off".into(), "ปิด Auto size สำหรับ {} แล้ว".into());

    m.insert(
        "msg.setSZ.error".into(),
        "การตั้งค่าขนาดไม่ถูกต้อง การใช้งาน: config size all|file|dir ON|OFF".into(),
    );

    m.insert(
        "msg.setSZ.slow_warn".into(),
        "คำเตือน: Auto size ใช้ --care ทุกครั้ง cd/teleport อาจช้าลง".into(),
    );

    m.insert(
        "msg.setSZ.usage".into(),
        "การใช้งาน: config size all|file|dir ON|OFF".into(),
    );

    m.insert("msg.setUC.status".into(), "Update check: {}".into());

    m.insert("msg.setUC.on".into(), "เปิดแจ้งเตือนเวอร์ชันใหม่รายวันแล้ว".into());

    m.insert("msg.setUC.off".into(), "ปิดแจ้งเตือนเวอร์ชันใหม่แล้ว".into());

    m.insert(
        "msg.setUC.error".into(),
        "การใช้งาน: config update_check ON|OFF".into(),
    );

    m.insert(
        "msg.update.available".into(),
        "มี NTC {} ใหม่ (คุณใช้ {}) — รัน 'ntc --upgrade' ใน {} หรือดู {}".into(),
    );

    m.insert("msg.setTD.status".into(), "รูปแบบ Todo: {}".into());

    m.insert(
        "msg.setTD.set".into(),
        "ตั้งรูปแบบ Todo ให้เป็น {} (ไฟล์: future_todo.{})".into(),
    );

    m.insert(
        "msg.setTD.error".into(),
        "การใช้งาน: config todo format <txt|md|json|toml|yaml|html>".into(),
    );

    m.insert("msg.setIdle.status".into(), "คำแนะนำตอนว่าง: {}".into());

    m.insert(
        "msg.setIdle.on".into(),
        "เปิดคำแนะนำตอนว่าง: พร้อมท์ว่างจะสอนคำสั่งทีละรายการ".into(),
    );

    m.insert("msg.setIdle.off".into(), "ปิดคำแนะนำตอนว่าง".into());

    m.insert(
        "msg.setIdle.error".into(),
        "ค่าไม่รู้จัก: {} (ใช้ ON หรือ OFF)".into(),
    );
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
        "Serve network:".into(),
    );

    m.insert(
        "msg.showcg.label_serve_editor".into(),
        "Serve editor:".into(),
    );

    m.insert("msg.setCT.off".into(), "เครื่องมือเขียนโค้ด: ปิด".into());
    m.insert("msg.setCT.on".into(), "เครื่องมือเขียนโค้ด: เปิด".into());
    m.insert("msg.setIS.off".into(), "เชลล์ผสาน: ปิด".into());
    m.insert("msg.setIS.on".into(), "เชลล์ผสาน: เปิด".into());
    m.insert(
        "msg.setIS.status".into(),
        "เชลล์ผสาน (คำใบ้เชลล์ + ntc ps): {}".into(),
    );
    m.insert(
        "msg.setSZ.status".into(),
        "ขนาดอัตโนมัติ: ไฟล์ {}, โฟลเดอร์ {}".into(),
    );
    m.insert("msg.setUC.status".into(), "ตรวจอัปเดต: {}".into());
    m.insert(
        "msg.showcg.label_code_tools".into(),
        "เครื่องมือเขียนโค้ด:".into(),
    );
    m.insert("msg.showcg.label_dir_view".into(), "มุมมองไดเรกทอรี:".into());
    m.insert(
        "msg.showcg.label_integration_shell".into(),
        "เชลล์ผสาน:".into(),
    );
    m.insert("msg.showcg.label_intro_view".into(), "มุมมองเริ่มต้น:".into());
    m.insert("msg.showcg.label_nfe_density".into(), "ความหนาแน่น NFE:".into());
    m.insert("msg.showcg.label_nfe_hidden".into(), "NFE ที่ซ่อน:".into());
    m.insert("msg.showcg.label_nfe_layout".into(), "รูปแบบ NFE:".into());
    m.insert("msg.showcg.label_nfe_sort".into(), "การเรียง NFE:".into());
    m.insert("msg.showcg.label_nfe_thumb".into(), "ภาพย่อ NFE:".into());

    m.insert("msg.showcg.label_serve_arc".into(), "เสิร์ฟ arc:".into());
    m.insert("msg.showcg.label_serve_backup".into(), "เสิร์ฟ backup:".into());
    m.insert("msg.showcg.label_serve_calmath".into(), "เสิร์ฟ calmath:".into());
    m.insert("msg.showcg.label_serve_chess".into(), "เสิร์ฟ chess:".into());
    m.insert("msg.showcg.label_serve_config".into(), "เสิร์ฟ config:".into());
    m.insert("msg.showcg.label_serve_deadlock".into(), "เสิร์ฟ deadlock:".into());
    m.insert("msg.showcg.label_serve_fake".into(), "เสิร์ฟ fake:".into());
    m.insert("msg.showcg.label_serve_files".into(), "เสิร์ฟไฟล์:".into());
    m.insert("msg.showcg.label_serve_git".into(), "เสิร์ฟ git:".into());
    m.insert("msg.showcg.label_serve_http".into(), "เสิร์ฟ http:".into());
    m.insert("msg.showcg.label_serve_igcare".into(), "เสิร์ฟ igcare:".into());
    m.insert("msg.showcg.label_serve_mdview".into(), "เสิร์ฟ mdview:".into());
    m.insert("msg.showcg.label_serve_mycom".into(), "เสิร์ฟ mycom:".into());
    m.insert("msg.showcg.label_serve_ndb".into(), "เสิร์ฟ ndb:".into());
    m.insert("msg.showcg.label_serve_ral".into(), "เสิร์ฟ ral:".into());
    m.insert("msg.showcg.label_serve_ran".into(), "เสิร์ฟ ran:".into());
    m.insert("msg.showcg.label_serve_theme".into(), "เสิร์ฟ theme:".into());
    m.insert(
        "msg.showcg.label_serve_tutorial".into(),
        "เสิร์ฟ tutorial:".into(),
    );
    m.insert("msg.setDT.status".into(), "วันที่เวลาในพรอมป์คือ: {}".into());
    m.insert("msg.setDT.on".into(), "เปิดใช้วันที่เวลาในพรอมป์แล้ว".into());
    m.insert("msg.setDT.off".into(), "ปิดวันที่เวลาในพรอมป์แล้ว".into());
    m.insert("msg.setDT.error".into(), "วิธีใช้: config datetime ON|OFF".into());
    m.insert("msg.setCS.status".into(), "สัญลักษณ์เคอร์เซอร์พรอมป์: {} ({})".into());
    m.insert("msg.setCS.set".into(), "ตั้งสัญลักษณ์เคอร์เซอร์พรอมป์แล้ว: {} ({})".into());
    m.insert("msg.setCS.error".into(), "วิธีใช้: config curzor_symbol <1-6> (1=> 2=$ 3=% 4=# 5=:! 6=@)".into());
}
