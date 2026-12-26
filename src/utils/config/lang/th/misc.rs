use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "misc.qur.usage".into(),
        "วิธีใช้: qur [glob] [-s \"pattern\"] [-rp \"replacement\"] [-dp] [-d <depth>] [-l <limit>] [-x] [-z] [-h|-g|-w]"
            .into(),
    );

    m.insert(
        "misc.qur.example1".into(),
        " qur # แสดงไฟล์ที่ตรงกับ glob เริ่มต้น *.* (แบบเรียกซ้ำ)".into(),
    );

    m.insert(
        "misc.qur.example2".into(),
        " qur *.rs -s \"TODO|FIXME\" # สรุปรายไฟล์ (คำใดคำหนึ่ง)".into(),
    );

    m.insert(
        "misc.qur.example3".into(),
        " qur *.rs -sxzg \"TODO|FIXME\" -dp # ข้อความตรงตัว แยกตัวพิมพ์ ลงท้าย".into(),
    );

    m.insert(
        "misc.qur.example4".into(),
        " qur *.md -s \"old\" -rp \"new\" -d 3 # ดูตัวอย่าง ยืนยัน แทนที่".into(),
    );

    m.insert("misc.qur.searching".into(), "กำลังค้นหาไฟล์...".into());

    m.insert("misc.qur.no_files".into(), "qur: ไม่มีไฟล์ที่ตรงกับ '{}'".into());

    m.insert("misc.qur.no_matches".into(), "qur: ไม่พบ '{}'".into());

    m.insert("misc.qur.files_header".into(), "ไฟล์ที่ตรงกับคำค้น ({}):".into());

    m.insert(
        "misc.qur.summary_header".into(),
        "ผลที่ตรงกับ \"{}\" ({} บรรทัด ใน {} ไฟล์):".into(),
    );

    m.insert(
        "misc.qur.summary_hint".into(),
        "เพิ่ม -dp เพื่อดูบรรทัดละเอียด (เหมือน gs) หรือ -rp \"new\" เพื่อแทนที่".into(),
    );

    m.insert(
        "misc.qur.replace_preview".into(),
        "แทนที่ \"{}\" ด้วย \"{}\" — {} ตำแหน่ง ใน {} ไฟล์:".into(),
    );

    m.insert(
        "misc.qur.confirm".into(),
        "แทนที่ {} ตำแหน่ง ใน {} ไฟล์? [y/N]:".into(),
    );

    m.insert("misc.qur.cancelled".into(), "ยกเลิกการแทนที่แล้ว".into());

    m.insert(
        "misc.qur.replaced".into(),
        "แทนที่ {} ตำแหน่ง ใน {} ไฟล์แล้ว".into(),
    );

    m.insert(
        "misc.qur.skipped".into(),
        "ข้าม {} ไฟล์ (อ่าน/เขียนไม่สำเร็จ)".into(),
    );

    m.insert(
        "misc.qur.many_results".into(),
        "qur: พบ {} รายการ แสดงเฉพาะ 5,000 รายการแรก โปรดจำกัดการค้นหา".into(),
    );

    m.insert(
        "misc.qur.replace_needs_select".into(),
        "qur: -rp ต้องใช้ -s \"<pattern>\" (เช่น qur *.* -s \"old\" -rp \"new\")".into(),
    );

    m.insert(
        "misc.qur.display_needs_select".into(),
        "qur: -dp ต้องใช้ -s \"<pattern>\" (เช่น qur *.* -s \"foo\" -dp)".into(),
    );

    m.insert(
        "misc.qur.empty_select".into(),
        "qur: -s ต้องมี pattern (เช่น -s \"foo\")".into(),
    );

    m.insert(
        "misc.qur.empty_replace".into(),
        "qur: -rp ต้องมีข้อความแทนที่ (เช่น -rp \"bar\")".into(),
    );

    m.insert(
        "misc.qur.stdin_needs_select".into(),
        "qur: ข้อมูลที่ pipe เข้ามาต้องใช้ -s \"<pattern>\" (เช่น cmd | qur -s \"foo\")".into(),
    );

    m.insert(
        "misc.qur.mode_conflict".into(),
        "qur: -h, -g และ -w ใช้พร้อมกันไม่ได้ (เลือกอย่างใดอย่างหนึ่ง)".into(),
    );

    m.insert(
        "misc.qel.usage".into(),
        "การใช้: qel 'PATTERN { ACTION }' [ไฟล์...]  |  qel -f program.qel [ไฟล์...]  |  qel -e 'PROGRAM' [ไฟล์...]".into(),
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
        "qel: ข้อผิดพลาดไวยากรณ์: {}".into(),
    );
    m.insert(
        "misc.qel.runtime_error".into(),
        "qel: ข้อผิดพลาดขณะทำงาน: {}".into(),
    );
    m.insert(
        "misc.qel.input_error".into(),
        "qel: ข้อผิดพลาดอินพุต: {}".into(),
    );
    m.insert(
        "misc.qel.usage_error".into(),
        "qel: ข้อผิดพลาดการใช้งาน: {}".into(),
    );
    m.insert(
        "misc.qel.unknown_flag".into(),
        "qel: ไม่รู้จักตัวเลือก (ใช้ --help ดูแฟล็กที่รองรับ).".into(),
    );
    m.insert(
        "misc.qel.no_program".into(),
        "qel: ไม่ได้ระบุโปรแกรม (ใช้โปรแกรมในเครื่องหมายคำพูด, -e หรือ -f).".into(),
    );
    m.insert(
        "misc.qel.no_input".into(),
        "qel: ไม่มีอินพุต; ระบุไฟล์หรือส่งข้อความผ่านไปป์.".into(),
    );
    m.insert(
        "misc.qel.program_file_error".into(),
        "qel: อ่านไฟล์โปรแกรม '{}' ไม่ได้: {}".into(),
    );
    m.insert(
        "misc.qel.input_file_error".into(),
        "qel: อ่านอินพุตไม่ได้: {}".into(),
    );

    m.insert(
        "misc.head.usage".into(),
        "วิธีใช้: head [N] [file] (N ค่าเริ่มต้น 10; ถ้าไม่ระบุไฟล์จะอ่านจาก pipe)".into(),
    );

    m.insert(
        "misc.tail.usage".into(),
        "วิธีใช้: tail [N] [file] (N ค่าเริ่มต้น 10; ถ้าไม่ระบุไฟล์จะอ่านจาก pipe)".into(),
    );

    m.insert(
        "misc.betw.usage".into(),
        "วิธีใช้: betw A[:B] [file] (A/B: บรรทัด, f|s|h=แรก, l|g|e=สุดท้าย, m=กลาง, fm|mf=25%, ml|lm=75%, ffm/llm/fml/lmf=หนึ่งในแปด, Np=เปอร์เซ็นต์; ถ้าไม่ระบุไฟล์จะอ่านจาก pipe)"
            .into(),
    );

    m.insert(
        "misc.betw.invalid_range".into(),
        "betw: ช่วง '{}' ไม่ถูกต้อง (ใช้ A:B เป็นเลขบรรทัด, ชื่อย่อ f/l/m หรือ Np เปอร์เซ็นต์)".into(),
    );

    m.insert(
        "misc.skip.usage".into(),
        "วิธีใช้: skip [N] [file]  |  skip -x <lines> [file] (ถ้าไม่ระบุไฟล์จะอ่านจาก pipe)".into(),
    );

    m.insert(
        "misc.window.bad_arg".into(),
        "{}: อาร์กิวเมนต์ที่ไม่คาดคิด '{}'".into(),
    );

    m.insert(
        "misc.window.no_input".into(),
        "{}: ไม่มีอินพุต (ให้ pipe เข้ามาหรือระบุไฟล์)".into(),
    );

    m.insert(
        "misc.sort.usage".into(),
        "วิธีใช้: sort [-r] [-n] [-u] [-f] [file]  (อ่านอินพุตที่ pipe เข้ามาเมื่อไม่ระบุไฟล์)".into(),
    );

    m.insert("misc.sort.bad_arg".into(), "sort: ตัวเลือกที่ไม่รู้จัก '{}'".into());

    m.insert(
        "misc.rev.usage".into(),
        "วิธีใช้: rev [-u] [file]  (กลับตัวอักษรของแต่ละบรรทัด; -u จะสลับลำดับบรรทัดบนลงล่างแทน; อ่านอินพุตที่ pipe เข้ามาเมื่อไม่ระบุไฟล์)".into(),
    );

    m.insert(
        "misc.rev.bad_arg".into(),
        "rev: อาร์กิวเมนต์ที่ไม่คาดคิด '{}' (วิธีใช้: rev [-u] [file])".into(),
    );

    m.insert(
        "misc.trim.usage".into(),
        "วิธีใช้: trim <pattern> [ข้อความ]   (หรือ: <คำสั่ง> | trim <pattern> [...])".into(),
    );

    m.insert(
        "misc.trim.empty_pattern".into(),
        "trim: แพตเทิร์นต้องไม่ว่าง".into(),
    );

    m.insert(
        "misc.clear.type_help".into(),
        "พิมพ์ 'help' สำหรับคำสั่งที่มี 'exit' เพื่อออก.".into(),
    );

    m.insert(
        "misc.clear.welcome".into(),
        "ยินดีต้อนรับสู่ ntc {} - Navigate, Toolkit, Center".into(),
    );

    m.insert(
        "misc.ds.example1".into(),
        "  ds src # ค้นหาโดยใช้ความลึกจาก config".into(),
    );

    m.insert(
        "misc.ds.example2".into(),
        "  ds src -d 3 # ค้นหาลึกสุด 3 ระดับ".into(),
    );

    m.insert(
        "misc.ds.example3".into(),
        "  ds test # ตรงกันบางส่วน: พบ test_utils/ เป็นต้น".into(),
    );

    m.insert(
        "misc.ds.usage".into(),
        "การใช้งาน: ds <รูปแบบ> [-d <ความลึก>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.fs.example1".into(),
        "  fs main.c # ค้นหาโดยใช้ความลึกจาก config".into(),
    );

    m.insert(
        "misc.fs.example2".into(),
        "  fs main.c -d 5 # ค้นหาลึกสุด 5 ระดับ".into(),
    );

    m.insert(
        "misc.fs.example3".into(),
        "  fs main # ตรงกันบางส่วน: พบ main_helper.c เป็นต้น".into(),
    );

    m.insert(
        "misc.fs.usage".into(),
        "การใช้งาน: fs <รูปแบบ> [-d <ความลึก>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.fsc.copied".into(),
        "คัดลอก '{}' ไปยังคลิปบอร์ดแล้ว!".into(),
    );

    m.insert(
        "misc.fsc.copy_prompt".into(),
        "คัดลอกไปยังคลิปบอร์ด? (y/N): ".into(),
    );

    m.insert("misc.fsc.done_opt".into(), "0. เสร็จสิ้น".into());

    m.insert("misc.fsc.done_str".into(), "เสร็จสิ้น.".into());

    m.insert(
        "misc.fsc.example1".into(),
        "  fsc main.rs # ค้นหาแล้วเลือกไฟล์เพื่อแสดง".into(),
    );

    m.insert(
        "misc.fsc.example2".into(),
        "  fsc main.rs -c # ค้นหาพาธที่ถูกละเว้นด้วย".into(),
    );

    m.insert("misc.fsc.found".into(), "พบ {} ไฟล์สำหรับ \"{}\":".into());

    m.insert("misc.fsc.invalid_input".into(), "ข้อมูลนำเข้าไม่ถูกต้อง.".into());

    m.insert(
        "misc.fsc.invalid_selection".into(),
        "การเลือกไม่ถูกต้อง.".into(),
    );

    m.insert("misc.fsc.not_file".into(), "เส้นทางที่เลือกไม่ใช่ไฟล์.".into());

    m.insert("misc.fsc.select_prompt".into(), "เลือกไฟล์เพื่อแสดง: ".into());

    m.insert("misc.fsc.skipped".into(), "ข้าม (ไม่รองรับรูปแบบ): {}".into());

    m.insert(
        "misc.fsc.usage".into(),
        "การใช้งาน: fsc <รูปแบบ> [-d <ความลึก>] [-c|--care] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert(
        "misc.gs.example1".into(),
        "  gs main # ค้นหาเนื้อหาไฟล์โดยใช้ความลึกจาก config".into(),
    );

    m.insert(
        "misc.gs.example2".into(),
        "  gs main -d 5 # ค้นหาลึกสุด 5 ระดับ".into(),
    );

    m.insert(
        "misc.gs.example3".into(),
        "  gs -I main # โหมดโต้ตอบ (เรียกดูผลลัพธ์ Enter เพื่อเปิด)".into(),
    );

    m.insert(
        "misc.gs.example4".into(),
        "  gs -I main -d 3 # โหมดโต้ตอบพร้อมจำกัดความลึก".into(),
    );

    m.insert(
        "misc.gs.example5".into(),
        "  gs main -d 5 -l 10 # แสดงเพียง 10 รายการแรก".into(),
    );

    m.insert(
        "misc.gs.example6".into(),
        "  gs main -p \"*.rs\" # ค้นเฉพาะไฟล์ที่ตรง glob".into(),
    );

    m.insert(
        "misc.gs.example7".into(),
        "  gs main -s size # เรียงตามขนาดไฟล์ (line|path|size, -s เปล่า = line)".into(),
    );

    m.insert(
        "misc.gs.example8".into(),
        "  gs error\\|warning # ค้นหาแบบ OR: ตรงกับคำใดคำหนึ่ง (a\\|b)".into(),
    );

    m.insert(
        "misc.gs.example9".into(),
        "  gs -w main # เฉพาะบรรทัดที่เป็น 'main' ทั้งบรรทัด".into(),
    );

    m.insert(
        "misc.gs.example10".into(),
        "  gs -z Main -h # ตัวพิมพ์ตรง บรรทัดขึ้นต้นด้วย 'Main'".into(),
    );

    m.insert(
        "misc.gs.pager.header".into(),
        " gs: {}/{} รายการ | หน้า {}/{} (10/หน้า) ".into(),
    );

    m.insert("misc.gs.pager.hint_help".into(), "?=ช่วยเหลือ".into());
    m.insert("misc.gs.pager.hint_pattern".into(), "f=รูปแบบ".into());
    m.insert(
        "misc.gs.pager.hint_filters".into(),
        "x/h/g/w/z=ตัวกรอง".into(),
    );
    m.insert("misc.gs.pager.hint_open".into(), "Enter/e=เปิด".into());
    m.insert("misc.gs.pager.hint_row".into(), "0-9=แถว".into());
    m.insert("misc.gs.pager.hint_move".into(), "j/k".into());
    m.insert("misc.gs.pager.hint_page".into(), "n/p".into());
    m.insert("misc.gs.pager.hint_context".into(), "c=บริบท ({}/{})".into());
    m.insert("misc.gs.pager.hint_quit".into(), "q=ออก".into());
    m.insert("misc.gs.pager.help_title".into(), "GS แบบโต้ตอบ — ปุ่ม".into());
    m.insert(
        "misc.gs.pager.help_body".into(),
        "  j/k, ขึ้น/ลง      เลื่อน             n/p, เว้นวรรค, ซ้าย/ขวา  เปลี่ยนหน้า\n  0-9              ไปยังแถว          Home/End            แรก/สุดท้าย\n  Enter/e          เปิดในเอดิเตอร์    f  รูปแบบ   c  บริบท\n  x ข้อความตรงตัว  z ตัวพิมพ์  h ขึ้นต้น  g ลงท้าย  w ทั้งบรรทัด".into(),
    );
    m.insert(
        "misc.gs.pager.help_close".into(),
        "Esc หรือ q ปิดช่วยเหลือ  ·  กด ? เปิดอีกครั้ง  ·  q ออกจาก gs -I".into(),
    );
    m.insert("misc.gs.pager.hint_type".into(), "พิมพ์รูปแบบ".into());
    m.insert("misc.gs.pager.hint_accept".into(), "Enter=ตกลง".into());
    m.insert("misc.gs.pager.hint_cancel".into(), "Esc=ยกเลิก".into());
    m.insert("misc.gs.pager.pattern_box".into(), "รูปแบบ: ".into());
    m.insert("misc.gs.pager.searching".into(), "กำลังค้นหา…".into());

    m.insert(
        "misc.gs.i_renamed".into(),
        "gs: -i เปลี่ยนเป็น -I แล้ว (gs -I เปิดตัวแบ่งหน้าแบบโต้ตอบ)".into(),
    );

    m.insert(
        "misc.gs.mode_conflict".into(),
        "gs: ใช้ -h, -g และ -w ร่วมกันไม่ได้ (เลือกได้ทีละตัว)".into(),
    );

    m.insert(
        "misc.gs.no_pipe_path".into(),
        "gs: -p ใช้กับ piped input ไม่ได้ (pipe ส่งข้อความ ไม่ใช่ไฟล์)".into(),
    );

    m.insert(
        "misc.gs.pipe_sort_only_line".into(),
        "gs: piped input ใช้ได้แค่ -s line (path/size ต้องใช้ไฟล์)".into(),
    );

    m.insert("misc.gs.searching".into(), "กำลังค้นหาเนื้อหา...".into());

    m.insert(
        "misc.gs.searching_header".into(),
        "กำลังค้นหาเนื้อหา \"{}\" (ความลึก: {})...".into(),
    );

    m.insert("misc.gs.depth_unlimited".into(), "ไม่จำกัด".into());

    m.insert(
        "misc.gs.many_results".into(),
        "gs: พบ {} จากการตรงกัน แสดง 5,000 รายการแรก. แคบการค้นหาให้แคบลง.".into(),
    );

    m.insert(
        "misc.gs.usage".into(),
        "การใช้งาน: gs <รูปแบบ> [-d <ความลึก>] [-l <จำนวน>] [-A <n>] [-B <n>] [-I] [-x] [-h|-g|-w] [-z] [-p <glob>]... [-s [line|path|size]]"
            .into(),
    );

    m.insert("misc.wi.not_dir".into(), "wi: ไม่ใช่ไดเรกทอรี: '{}'".into());

    m.insert("misc.wi.start_error".into(), "wi: เฝ้าดูไม่ได้: {}".into());

    m.insert("misc.wi.usage".into(), "วิธีใช้: wi [พาธ] [-c|--cmd <คำสั่ง>] [-d|--delay <วินาที>] [-l|--log]".into());

    m.insert(
        "misc.locate.example1".into(),
        "  locate main.c # ค้นหาไฟล์และไดเรกทอรี (ความลึกจาก config)".into(),
    );

    m.insert(
        "misc.locate.example2".into(),
        "  locate main.c -d 5 # ค้นหาลึกสุด 5 ระดับ".into(),
    );

    m.insert(
        "misc.locate.example3".into(),
        "  locate main # ตรงกันบางส่วน: พบ main.c, main_helper/ เป็นต้น".into(),
    );

    m.insert(
        "misc.locate.header".into(),
        "{} สำหรับ \"{}\" ({} ผลลัพธ์):".into(),
    );

    m.insert("misc.locate.label_didyoumean".into(), "คุณหมายถึง?".into());

    m.insert("misc.locate.label_exact".into(), "ตรงกันทุกประการ".into());

    m.insert("misc.locate.label_partial".into(), "ตรงกันบางส่วน".into());

    m.insert(
        "misc.locate.no_results".into(),
        "\nไม่มีผลลัพธ์สำหรับ \"{}\"\n".into(),
    );

    m.insert(
        "misc.locate.usage".into(),
        "การใช้งาน: locate <รูปแบบ> [-d <ความลึก>] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("misc.mkd.created".into(), "สร้างไดเรกทอรีแล้ว: {}".into());

    m.insert("misc.mkd.error".into(), "mkd: {}: {}".into());

    m.insert("misc.mkd.missing".into(), "mkd: ขาดอาร์กิวเมนต์".into());

    m.insert("misc.mkf.created".into(), "สร้างไฟล์แล้ว: {}".into());

    m.insert("misc.mkf.error".into(), "mkf: {}: {}".into());

    m.insert("misc.mkf.exists".into(), "มีอยู่แล้ว: {}".into());

    m.insert("misc.mkf.missing".into(), "mkf: ขาดอาร์กิวเมนต์".into());

    m.insert(
        "misc.ne.create_failed".into(),
        "ไม่สามารถสร้างเทมเพลต: {}".into(),
    );

    m.insert(
        "misc.ne.created_hyper".into(),
        "สร้างโปรเจกต์ hyper แล้ว: {}".into(),
    );

    m.insert(
        "misc.ne.created_super".into(),
        "สร้างเทมเพลต super แล้ว: {}".into(),
    );

    m.insert(
        "misc.ne.created_template".into(),
        "สร้างเทมเพลตแล้ว: {}".into(),
    );

    m.insert("misc.ne.editor_error".into(), "ข้อผิดพลาดตัวแก้ไข: {}".into());

    m.insert(
        "misc.ne.file_missing".into(),
        "ไม่พบไฟล์: {} ใช้ --init <ไฟล์> หรือ --super <ไฟล์> เพื่อสร้าง".into(),
    );

    m.insert(
        "misc.ne.hyper_error".into(),
        "ข้อผิดพลาดโปรเจกต์ hyper: {}".into(),
    );

    m.insert("misc.ne.missing_file".into(), "ne: ไม่มีไฟล์ที่ระบุ".into());

    m.insert("misc.ne.one_file".into(), "สร้างได้ครั้งละหนึ่งไฟล์เท่านั้น".into());

    m.insert(
        "misc.ne.open_not_created".into(),
        "ไฟล์ -I ต้องเป็นหนึ่งในไฟล์ที่กำลังสร้าง: {}".into(),
    );

    m.insert(
        "misc.ne.opened_welcome".into(),
        "เปิดหน้าจอต้อนรับใน {} แล้ว".into(),
    );

    m.insert(
        "misc.ne.usage_open".into(),
        "การใช้งาน: -I <ไฟล์> ต้องเป็นอาร์กิวเมนต์สุดท้าย (หนึ่งไฟล์เท่านั้น)".into(),
    );

    m.insert(
        "misc.ne.usage_hyper".into(),
        "การใช้งาน: ne --hyper <ชื่อ> --lang <lang> (ชื่อต้องไม่มีนามสกุล)".into(),
    );

    m.insert(
        "misc.pathcp.copied".into(),
        "คัดลอกเส้นทางไปยังคลิปบอร์ดแล้ว: {}".into(),
    );

    m.insert("misc.pip.found".into(), "พบ pip ที่: {}".into());

    m.insert(
        "misc.pip.not_found".into(),
        "ไม่พบ pip ในไดเรกทอรี venv/Scripts".into(),
    );

    m.insert("misc.rmd.error".into(), "rmd: {}: {}".into());

    m.insert("misc.rmd.missing".into(), "rmd: ขาดอาร์กิวเมนต์".into());

    m.insert("misc.rmd.not_dir".into(), "rmd: '{}' ไม่ใช่ไดเรกทอรี".into());

    m.insert("misc.rmd.not_exist".into(), "rmd: '{}' ไม่มีอยู่".into());

    m.insert("misc.rmd.removed".into(), "ลบไดเรกทอรีแล้ว: {}".into());

    m.insert(
        "misc.rmd.no_match".into(),
        "rmd: ไม่มีไดเรกทอรีตรงกับ '{}'".into(),
    );

    m.insert(
        "misc.rmd.pattern_matches".into(),
        "มี {} ไดเรกทอรีตรงกับ '{}':".into(),
    );

    m.insert(
        "misc.rmd.confirm_delete".into(),
        "ลบ {} ไดเรกทอรีหรือไม่?".into(),
    );

    m.insert("misc.rmd.cancelled".into(), "ยกเลิกแล้ว".into());

    m.insert(
        "misc.rmd.deadlock_vault_admin_only".into(),
        "rmd: '{}' มี deadlock vault ลบได้เฉพาะ root/ผู้ดูแลระบบ".into(),
    );

    m.insert("misc.rmf.error".into(), "rmf: {}: {}".into());

    m.insert(
        "misc.rmf.is_dir".into(),
        "rmf: '{}' เป็นไดเรกทอรี (ใช้ rmd แทน)".into(),
    );

    m.insert("misc.rmf.missing".into(), "rmf: ขาดอาร์กิวเมนต์".into());

    m.insert("misc.rmf.not_exist".into(), "rmf: '{}' ไม่มีอยู่".into());

    m.insert("misc.rmf.no_match".into(), "rmf: ไม่มีไฟล์ตรงกับ '{}'".into());

    m.insert(
        "misc.rmf.pattern_matches".into(),
        "มี {} ไฟล์ตรงกับ '{}':".into(),
    );

    m.insert(
        "misc.rmf.confirm_delete".into(),
        "ลบ {} ไฟล์ที่ตรงกับ '{}' หรือไม่?".into(),
    );

    m.insert(
        "misc.rmf.confirm_again".into(),
        "แน่ใจหรือไม่? {} ไฟล์จะถูกลบถาวร".into(),
    );

    m.insert("misc.rmf.cancelled".into(), "ยกเลิกแล้ว".into());

    m.insert("misc.rmf.removed".into(), "ลบแล้ว: {}".into());

    m.insert(
        "misc.rmf.deadlock_vault_admin_only".into(),
        "rmf: '{}' คือคลังล็อคตาย ลบได้เฉพาะ root/ผู้ดูแลระบบ".into(),
    );

    m.insert(
        "misc.rnmd.bad_pattern".into(),
        "rnmd: '{}' และ '{}' ต้องมี '*' จำนวนเท่ากัน".into(),
    );

    m.insert(
        "misc.rnmd.clear_failed".into(),
        "rnmd: ไม่สามารถล้างเป้าหมายเดิม '{}'".into(),
    );

    m.insert("misc.rnmd.error".into(), "rnmd: {}".into());

    m.insert(
        "misc.rnmd.exists".into(),
        "rnmd: '{}' มีอยู่แล้ว (ใช้ -f|--force เพื่อเขียนทับ)".into(),
    );

    m.insert("misc.rnmd.missing".into(), "rnmd: ขาดอาร์กิวเมนต์".into());

    m.insert(
        "misc.rnmd.no_match".into(),
        "rnmd: ไม่มีไดเรกทอรีที่ตรงกับ '{}'".into(),
    );

    m.insert("misc.rnmd.not_dir".into(), "rnmd: '{}' ไม่ใช่ไดเรกทอรี".into());

    m.insert("misc.rnmd.not_exist".into(), "rnmd: '{}' ไม่มีอยู่".into());

    m.insert(
        "misc.rnmd.pattern_done".into(),
        "เปลี่ยนชื่อแล้ว {} ไดเรกทอรีที่ตรงกับ '{}'".into(),
    );

    m.insert(
        "misc.rnmd.pattern_exists".into(),
        "rnmd: '{}' มีอยู่แล้ว — ไม่ได้เปลี่ยนชื่อใด ๆ เพิ่ม -f|--force เพื่อเขียนทับ".into(),
    );

    m.insert(
        "misc.rnmd.pattern_new".into(),
        "rnmd: '{}' เป็นรูปแบบ ดังนั้น '{}' ต้องเป็นรูปแบบด้วย (มี '*')".into(),
    );

    m.insert(
        "misc.rnmd.renamed".into(),
        "เปลี่ยนชื่อไดเรกทอรี '{}' -> '{}' แล้ว".into(),
    );

    m.insert(
        "misc.rnmd.sub_done".into(),
        "เปลี่ยนชื่อแล้ว {} โฟลเดอร์: แทน '{}' ด้วย '{}'".into(),
    );

    m.insert(
        "misc.rnmd.same".into(),
        "rnmd: ต้นทางและปลายทางเป็นไดเรกทอรีเดียวกัน: '{}'".into(),
    );

    m.insert(
        "misc.rnmd.usage".into(),
        " การใช้งาน: rnmd <ชื่อเดิม|รูปแบบ> <ชื่อใหม่|รูปแบบ> [-f] หรือ rnmd -s <ข้อความ> [-rp <ข้อความ>] [-e|--ext <นามสกุล,...>] [โฟลเดอร์]".into(),
    );

    m.insert(
        "misc.rnmf.bad_pattern".into(),
        "rnmf: '{}' และ '{}' ต้องมี '*' จำนวนเท่ากัน".into(),
    );

    m.insert(
        "misc.rnmf.cannot_overwrite_dir".into(),
        "rnmf: ไม่สามารถเขียนทับไดเรกทอรี '{}' ด้วยไฟล์".into(),
    );

    m.insert(
        "misc.rnmf.clear_failed".into(),
        "rnmf: ไม่สามารถล้างเป้าหมายเดิม '{}'".into(),
    );

    m.insert("misc.rnmf.error".into(), "rnmf: {}".into());

    m.insert(
        "misc.rnmf.exists".into(),
        "rnmf: '{}' มีอยู่แล้ว (ใช้ -f|--force เพื่อเขียนทับ)".into(),
    );

    m.insert(
        "misc.rnmf.is_dir".into(),
        "rnmf: '{}' เป็นไดเรกทอรี (ใช้ rnmd แทน)".into(),
    );

    m.insert("misc.rnmf.missing".into(), "rnmf: ขาดอาร์กิวเมนต์".into());

    m.insert(
        "misc.rnmf.no_match".into(),
        "rnmf: ไม่มีไฟล์ที่ตรงกับ '{}'".into(),
    );

    m.insert("misc.rnmf.not_exist".into(), "rnmf: '{}' ไม่มีอยู่".into());

    m.insert(
        "misc.rnmf.pattern_done".into(),
        "เปลี่ยนชื่อแล้ว {} ไฟล์ที่ตรงกับ '{}'".into(),
    );

    m.insert(
        "misc.rnmf.pattern_exists".into(),
        "rnmf: '{}' มีอยู่แล้ว — ไม่ได้เปลี่ยนชื่อใด ๆ เพิ่ม -f|--force เพื่อเขียนทับ".into(),
    );

    m.insert(
        "misc.rnmf.pattern_new".into(),
        "rnmf: '{}' เป็นรูปแบบ ดังนั้น '{}' ต้องเป็นรูปแบบด้วย (มี '*')".into(),
    );

    m.insert(
        "misc.rnmf.renamed".into(),
        "เปลี่ยนชื่อ '{}' -> '{}' แล้ว".into(),
    );

    m.insert(
        "misc.rnmf.sub_done".into(),
        "เปลี่ยนชื่อแล้ว {} ไฟล์: แทน '{}' ด้วย '{}'".into(),
    );

    m.insert(
        "misc.rnmf.same".into(),
        "rnmf: ต้นทางและปลายทางเป็นไฟล์เดียวกัน: '{}'".into(),
    );

    m.insert(
        "misc.rnmf.usage".into(),
        " การใช้งาน: rnmf <ชื่อเดิม|รูปแบบ> <ชื่อใหม่|รูปแบบ> [-f] หรือ rnmf -s <ข้อความ> [-rp <ข้อความ>] [-e|--ext <นามสกุล,...>] [โฟลเดอร์]".into(),
    );

    m.insert("misc.mv.error".into(), "mv: {}".into());

    m.insert(
        "misc.mv.exists".into(),
        "mv: เป้าหมายมีอยู่แล้ว: '{}' (ใช้ -f เพื่อเขียนทับ)".into(),
    );

    m.insert("misc.mv.missing".into(), "mv: ขาดอาร์กิวเมนต์".into());

    m.insert("misc.mv.moved".into(), "ย้าย '{}' -> '{}' แล้ว".into());

    m.insert("misc.mv.not_exist".into(), "mv: ไม่พบต้นทาง: '{}'".into());

    m.insert("misc.mv.no_match".into(), "mv: ไม่มีไฟล์ที่ตรงกับ '{}'".into());

    m.insert(
        "misc.mv.dst_dir".into(),
        "mv: ปลายทางต้องเป็นไดเรกทอรี: '{}'".into(),
    );

    m.insert("misc.mv.wild_done".into(), "ย้าย {} ไฟล์ไปยัง '{}' แล้ว".into());

    m.insert(
        "misc.mv.usage".into(),
        "การใช้งาน: mv <src|@tp|pattern> <dst|@tp> [-f]".into(),
    );

    m.insert("misc.cp.error".into(), "cp: {}".into());

    m.insert(
        "misc.cp.exists".into(),
        "cp: เป้าหมายมีอยู่แล้ว: '{}' (ใช้ -f เพื่อเขียนทับ)".into(),
    );

    m.insert("misc.cp.missing".into(), "cp: ขาดอาร์กิวเมนต์".into());

    m.insert("misc.cp.copied".into(), "คัดลอก '{}' -> '{}' แล้ว".into());

    m.insert("misc.cp.not_exist".into(), "cp: ไม่พบต้นทาง: '{}'".into());

    m.insert("misc.cp.no_match".into(), "cp: ไม่มีไฟล์ที่ตรงกับ '{}'".into());

    m.insert(
        "misc.cp.dst_dir".into(),
        "cp: ปลายทางต้องเป็นไดเรกทอรี: '{}'".into(),
    );

    m.insert(
        "misc.cp.wild_done".into(),
        "คัดลอก {} ไฟล์ไปยัง '{}' แล้ว".into(),
    );

    m.insert(
        "misc.cp.same".into(),
        "cp: ต้นทางและปลายทางคือไฟล์เดียวกัน: '{}'".into(),
    );

    m.insert(
        "misc.cp.usage".into(),
        "การใช้งาน: cp <src|@tp|pattern> <dst|@tp> [-f]".into(),
    );

    m.insert(
        "misc.say.example1".into(),
        "  say \"hello world\" --loop 5 -n # 5 บรรทัด".into(),
    );

    m.insert(
        "misc.say.example2".into(),
        "  say \"hello world\" --loop 3 -t # 1 บรรทัด 3 ครั้ง".into(),
    );

    m.insert(
        "misc.say.loop_exceed".into(),
        "ค่า --loop เกินค่าสูงสุด ({}), กำลังจำกัดค่า".into(),
    );

    m.insert(
        "misc.say.loop_invalid".into(),
        "ค่า --loop '{}' ไม่ถูกต้อง ใช้ 1".into(),
    );

    m.insert(
        "misc.say.loop_requires".into(),
        "--loop ต้องเป็นตัวเลข ใช้ 1".into(),
    );

    m.insert(
        "misc.say.loop_warning".into(),
        "ค่า --loop ต้องไม่น้อยกว่า 1 ใช้ 1".into(),
    );

    m.insert(
        "misc.say.usage".into(),
        "การใช้งาน: say <ข้อความ> [--loop N] [-n|-t]".into(),
    );

    m.insert(
        "misc.nprintf.usage".into(),
        "การใช้งาน: nprintf <รูปแบบ> [อาร์กิวเมนต์...]".into(),
    );

    m.insert(
        "misc.nprintf.example1".into(),
        " nprintf \"%s มี %d รายการ\\n\" cart 3 # จัดรูปแบบหนึ่งบรรทัด".into(),
    );

    m.insert(
        "misc.nprintf.example2".into(),
        " nprintf \"%.2f%%\\n\" 93.5 # ความกว้างและความแม่นยำ".into(),
    );

    m.insert(
        "misc.nprintf.invalid_number".into(),
        "nprintf: '{}': ตัวเลขไม่ถูกต้อง".into(),
    );

    m.insert(
        "misc.show_env.activate_hint".into(),
        "เรียก 'python_activate' เพื่อเปิดใช้งานสภาพแวดล้อม virtual".into(),
    );

    m.insert(
        "misc.show_env.active".into(),
        "สภาพแวดล้อม virtual คือ".into(),
    );

    m.insert(
        "misc.show_env.and_more".into(),
        "... และอีก {} รายการ".into(),
    );

    m.insert("misc.show_env.cwd_label".into(), "ไดเรกทอรีปัจจุบัน:".into());

    m.insert(
        "misc.show_env.deactivate_hint".into(),
        "เรียก 'deactivate' เพื่อออกจากสภาพแวดล้อม virtual".into(),
    );

    m.insert(
        "misc.show_env.not_active".into(),
        "สภาพแวดล้อม virtual คือ".into(),
    );

    m.insert("misc.show_env.not_set".into(), "(ไม่ได้ตั้งค่า)".into());

    m.insert("misc.show_env.os_label".into(), "ระบบปฏิบัติการ:".into());

    m.insert(
        "misc.show_env.other_header".into(),
        "ตัวแปร Python/Venv อื่น ๆ:".into(),
    );

    m.insert("misc.show_env.path_full".into(), "PATH (ทั้งหมด):".into());

    m.insert(
        "misc.show_env.path_header".into(),
        "PATH (รายการแรก ๆ):".into(),
    );

    m.insert("misc.show_env.shell_label".into(), "เชลล์:".into());

    m.insert("misc.show_env.summary_header".into(), "สรุป:".into());

    m.insert("misc.show_env.sys_header".into(), "ข้อมูลระบบ:".into());

    m.insert(
        "misc.show_env.venv_header".into(),
        "สภาพแวดล้อม virtual ของ Python:".into(),
    );

    m.insert("misc.size.bytes_label".into(), "ไบต์:".into());

    m.insert(
        "misc.size.calculating".into(),
        "กำลังคำนวณขนาดไดเรกทอรี...".into(),
    );

    m.insert("misc.size.human_label".into(), "มนุษย์:".into());

    m.insert("misc.size.path_label".into(), "เส้นทาง:".into());

    m.insert("misc.size.time_label".into(), "เวลา:".into());

    m.insert("misc.size.title".into(), "ขนาดไดเรกทอรีปัจจุบัน".into());

    m.insert(
        "misc.tp.example_info".into(),
        "ตัวอย่าง: tp info my_project".into(),
    );

    m.insert("misc.tp.info_canonical".into(), "Canonical".into());

    m.insert("misc.tp.info_exists".into(), "Exists".into());

    m.insert("misc.tp.info_global".into(), "global".into());

    m.insert("misc.tp.info_index".into(), "ดัชนี".into());

    m.insert("misc.tp.info_name".into(), "ชื่อ".into());

    m.insert("misc.tp.info_path".into(), "เส้นทาง".into());

    m.insert("misc.tp.info_source".into(), "แหล่งที่มา".into());

    m.insert("misc.tp.info_title".into(), "ข้อมูลจุดบันทึกเทเลพอร์ต".into());

    m.insert(
        "misc.tp.invalid_format".into(),
        "รูปแบบไม่ถูกต้อง. ใช้: tp rnm <เก่า> to <ใหม่>".into(),
    );

    m.insert("misc.tp.not_found".into(), "ไม่พบจุดบันทึก '{}'".into());

    m.insert(
        "misc.tp.type_help".into(),
        "พิมพ์ 'tp help' สำหรับการใช้งาน.".into(),
    );

    m.insert(
        "misc.tp.unknown_subcmd".into(),
        "ไม่รู้จักคำสั่งย่อยของ tp: {}".into(),
    );

    m.insert(
        "misc.tp.usage_add".into(),
        "การใช้งาน: tp add <ชื่อ> [path]".into(),
    );

    m.insert("misc.tp.usage_info".into(), "การใช้งาน: tp info <ชื่อ>".into());

    m.insert(
        "misc.tp.usage_jump".into(),
        "การใช้งาน: tp jump <ชื่อ|หมายเลข>".into(),
    );

    m.insert(
        "misc.tp.usage_rm".into(),
        "การใช้งาน: tp rm <ชื่อ|หมายเลข>[, <ชื่อ|หมายเลข>, ...]".into(),
    );

    m.insert(
        "misc.tp.usage_rnm".into(),
        "การใช้งาน: tp rnm <ชื่อเดิม> to <ชื่อใหม่>".into(),
    );

    m.insert("misc.tpb.unknown".into(), "ตัวเลือก tpb ไม่รู้จัก: {}".into());

    m.insert("misc.tpb.usage".into(), "การใช้งาน:".into());

    m.insert(
        "misc.tpb.usage_basic".into(),
        "  tpb - เทเลพอร์ตกลับไปยังตำแหน่งก่อนหน้า".into(),
    );

    m.insert(
        "misc.tpb.usage_clear".into(),
        "  tpb clear - ล้างประวัติเทเลพอร์ต".into(),
    );

    m.insert(
        "misc.tpb.usage_history".into(),
        "  tpb history - แสดงประวัติเทเลพอร์ต".into(),
    );

    m.insert("cmd.ui.status".into(), "โหมด UI: {}".into());
    m.insert("cmd.ui.mode_normal".into(), "normal".into());
    m.insert("cmd.ui.mode_modern".into(), "modern".into());
    m.insert("cmd.ui.set_normal".into(), "ตั้งโหมด UI เป็น normal แล้ว".into());
    m.insert("cmd.ui.set_modern".into(), "ตั้งโหมด UI เป็น modern แล้ว".into());
    m.insert(
        "cmd.ui.error".into(),
        "ui: โหมดไม่รู้จัก '{}' (ใช้ normal หรือ modern)".into(),
    );

    m.insert("misc.venva.activated".into(), "เปิดใช้งานแล้ว: {}".into());

    m.insert(
        "misc.venva.activating".into(),
        "กำลังเปิดใช้งานสภาพแวดล้อม virtual: {}".into(),
    );

    m.insert(
        "misc.venva.active_info".into(),
        "สภาพแวดล้อม virtual ทำงานอยู่แล้ว. คำสั่ง pip และ python จะใช้สภาพแวดล้อมนี้.".into(),
    );

    m.insert(
        "misc.venva.already_in".into(),
        "อยู่ในสภาพแวดล้อม virtual แล้ว. ใช้ 'deactivate' เพื่อออกก่อน".into(),
    );

    m.insert("misc.venva.failed".into(), "ไม่สามารถเปิดใช้งาน: {}".into());

    m.insert(
        "misc.venva.no_script".into(),
        "ไม่พบสคริปต์ activate ใน: {}".into(),
    );

    m.insert(
        "misc.venva.not_found".into(),
        "ไม่พบสภาพแวดล้อม virtual. การใช้งาน: python_activate <ชื่อ_venv>".into(),
    );

    m.insert(
        "misc.venvd.deactivated".into(),
        "ปิดใช้งานสภาพแวดล้อม virtual แล้ว".into(),
    );

    m.insert(
        "misc.venvd.not_in_venv".into(),
        "ไม่ได้อยู่ในสภาพแวดล้อม virtual".into(),
    );

    m.insert(
        "misc.show_env.ntc_header".into(),
        "ตัวแปรสภาพแวดล้อมของ NTC:".into(),
    );

    m.insert(
        "misc.show_env.ntc_empty".into(),
        "(ยังไม่ได้ตั้ง — ใช้: config env NAME value)".into(),
    );

    m.insert(
        "misc.show_env.ntc_local".into(),
        "local (ntconfig.toml)".into(),
    );

    m.insert(
        "misc.show_env.ntc_global".into(),
        "global (คอนฟิก ntc)".into(),
    );

    m.insert("misc.show_env.ntc_session".into(), "เซสชัน (-os)".into());

    m.insert("misc.show_env.os_header".into(), "สภาพแวดล้อม OS:".into());

    m.insert(
        "misc.show_env.os_more".into(),
        "... และอีก {} รายการ (ใช้ 'showenv --all')".into(),
    );

    m.insert(
        "misc.show_env.os_masked".into(),
        "*** (ใช้ 'showenv --all' เพื่อแสดง)".into(),
    );

    m.insert(
        "misc.count.usage".into(),
        "วิธีใช้: count <needle> [text]   (หรือ: <command> | count <needle>)".into(),
    );

    m.insert(
        "misc.count.line_usage".into(),
        "วิธีใช้: <command> | count -l|--line   (นับจำนวนบรรทัดของข้อมูลที่ pipe เข้ามา; ไม่รับ <needle>)"
            .into(),
    );

    m.insert(
        "misc.count.line_no_input".into(),
        "count -l: ต้องมีข้อมูลที่ส่งผ่านท่อ (เช่น: <command> | count -l)".into(),
    );

    m.insert(
        "misc.count.line_bad_flag".into(),
        "count -l: -l|--line ไม่รับค่าและใช้ร่วมกับแฟล็กอื่นไม่ได้ (ได้รับ '{}')".into(),
    );
    m.insert(
        "misc.exit.in_editor".into(),
        "ออกจาก ntc ภายใน ntceditor ไม่ได้ - ปิดตัวแก้ไขเพื่อออก (Ctrl+Q ซ่อนเทอร์มินัล)".into(),
    );
    m.insert(
        "misc.exit.no_nested_ntc".into(),
        "ซ้อน shell ของ ntc ภายใน ntceditor ไม่ได้ - เทอร์มินัลนี้รัน ntc อยู่แล้ว".into(),
    );
    m.insert("misc.ne.already_in_editor".into(), "คุณอยู่ในตัวแก้ไขแล้ว".into());

    m.insert(
        "misc.ne.legacy_windows_unsupported".into(),
        "ตัวแก้ไขไม่รองรับบน Windows 7/8/8.1 ใช้ `serve editor` (ตัวแก้ไขเว็บ) หรือ `serve http-server` แทน".into(),
    );

    m.insert(
        "misc.nfe.legacy_windows_unsupported".into(),
        "ตัวสำรวจไฟล์ไม่รองรับบน Windows 7/8/8.1 ใช้ `serve editor` หรือ `serve http-server` แทน".into(),
    );
    m.insert("misc.clear.type_help".into(), "พิมพ์ 'help' สำหรับคำสั่งที่มี 'exit' เพื่อออก\nTAB วน ghost hint ถัดไป, right เพื่อยอมรับ\nSHIFT+TAB ย้อนกลับ".into());
    m.insert("misc.wi.usage".into(), "วิธีใช้: wi [พาธ] [-c|--cmd <คำสั่ง>] [-d|--delay <วินาที>] [-l|--log]".into());
    m.insert("misc.wi.missing_cmd".into(), "wi: -c/--cmd ต้องระบุคำสั่ง".into());
    m.insert("misc.wi.invalid_delay".into(), "wi: ค่า delay ไม่ถูกต้อง '{}' (ต้องเป็นจำนวนวินาทีบวก)".into());
    m.insert("misc.wi.cmd_forbidden".into(), "wi: ปฏิเสธการรัน '{}' (ไม่อนุญาตให้รัน wi เองหรือคำสั่ง TUI)".into());
    m.insert("misc.nsheet.legacy_windows_unsupported".into(), "ตัวดูสเปรดชีตในเทอร์มินัลไม่รองรับ Windows 7/8/8.1 ใช้ `serve nsheet` (สเปรดชีตบนเว็บ) แทน".into());
}
