use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("cli.completions.shell.bash".into(), "bash".into());

    m.insert("cli.completions.shell.fish".into(), "fish".into());

    m.insert(
        "cli.completions.shell.powershell".into(),
        "powershell".into(),
    );

    m.insert("cli.completions.shell.zsh".into(), "zsh".into());

    m.insert(
        "cli.example.cat_file".into(),
        " ntc -i file.txt แสดงเนื้อหาไฟล์".into(),
    );

    m.insert(
        "cli.example.image".into(),
        " ntc -image display screenshot.png แสดงภาพในเทอร์มินัล\n".into(),
    );

    m.insert(
        "cli.example.interactive".into(),
        " ntc เปิดเชลล์แบบโต้ตอบ".into(),
    );

    m.insert(
        "cli.example.math_arithmetic".into(),
        " ntc --math \"3+4*5\" ประเมินนิพจน์คณิตศาสตร์".into(),
    );

    m.insert(
        "cli.example.math_func".into(),
        " ntc --math \"sin(PI/2)\" คณิตศาสตร์พร้อมฟังก์ชันและค่าคงที่".into(),
    );

    m.insert(
        "cli.example.report_cp".into(),
        " ntc -i src --cp คัดลอกโครงสร้างไดเรกทอรีไปยังคลิปบอร์ด".into(),
    );

    m.insert(
        "cli.example.report_docx".into(),
        " ntc -i src -f docx สร้างรายงาน DOCX จาก src".into(),
    );

    m.insert(
        "cli.example.report_json_cp".into(),
        " ntc -i src -f json --cp คัดลอกรายงาน JSON ไปยังคลิปบอร์ด".into(),
    );

    m.insert(
        "cli.example.report_pdf".into(),
        " ntc -i src -f pdf สร้างรายงาน PDF จาก src".into(),
    );

    m.insert(
        "cli.example.report_txt".into(),
        " ntc -i src สร้างรายงาน TXT ของไดเรกทอรี src".into(),
    );

    m.insert(
        "cli.example.report_xlsx".into(),
        " ntc -i src -f xlsx สร้างรายงาน XLSX (พร้อมการวิเคราะห์การอ้างอิง)".into(),
    );

    m.insert(
        "cli.example.say".into(),
        " ntc -say \"Hello World\" พิมพ์ Hello World".into(),
    );

    m.insert(
        "cli.example.setL".into(),
        " ntc --setL ON เปิดใช้งานหมายเลขบรรทัด".into(),
    );

    m.insert(
        "cli.example.showcg".into(),
        " ntc --showcg แสดงการกำหนดค่า".into(),
    );

    m.insert(
        "cli.example.teleport_at".into(),
        " ntc @web เปิดและเทเลพอร์ตไปยังจุดบันทึก 'web'".into(),
    );

    m.insert(
        "cli.example.watch".into(),
        " ntc --watch ON เปิดใช้งานตัวเฝ้าดูไฟล์".into(),
    );

    m.insert(
        "cli.flag.cared".into(),
        " --cared <name> หยุดการละเว้นชื่อไดเรกทอรี".into(),
    );

    m.insert(
        "cli.flag.caref".into(),
        " --caref <ext> สนใจนามสกุลไฟล์".into(),
    );

    m.insert(
        "cli.flag.caren".into(),
        " --caren <file> สนใจไฟล์เฉพาะ\n".into(),
    );

    m.insert("cli.flag.clear".into(), " --clear ล้างหน้าจอเทอร์มินัล".into());

    m.insert(
        "cli.flag.copy".into(),
        " --cp คัดลอกรายงานไปยังคลิปบอร์ดแทนการบันทึกเป็นไฟล์".into(),
    );

    m.insert(
        "cli.flag.edit".into(),
        " -e, --edit <file> เปิดไฟล์ในตัวแก้ไขข้อความในตัว".into(),
    );

    m.insert(
        "cli.flag.explorer".into(),
        " -x, --explorer [PATH] เปิดตัวสำรวจไฟล์ NTC".into(),
    );

    m.insert(
        "cli.flag.format".into(),
        " -f, --format <FORMAT> รูปแบบผลลัพธ์: txt, html, json, md, pdf, docx, xlsx (ค่าเริ่มต้น: txt)"
            .into(),
    );

    m.insert(
        "cli.flag.generate_completions".into(),
        " --generate-completions <SHELL> สร้างความสมบูรณ์ (bash|zsh|fish|powershell)\n".into(),
    );

    m.insert(
        "cli.flag.help_flag".into(),
        " --help แสดงข้อความช่วยเหลือนี้".into(),
    );

    m.insert(
        "cli.flag.hyper".into(),
        " --hyper <name> --lang c สร้างโครงสร้างโปรเจกต์ C/C++ hyper\n".into(),
    );

    m.insert(
        "cli.flag.igcare_export_all".into(),
        " --igcare-export-all <name> ส่งออกการตั้งค่า ignore/care ทั้งหมด".into(),
    );

    m.insert(
        "cli.flag.igcare_export_select".into(),
        " --igcare-export-select <name> เลือกหมวดหมู่เพื่อส่งออก".into(),
    );

    m.insert(
        "cli.flag.igcare_import".into(),
        " --igcare-import <file> นำเข้าการตั้งค่าจากไฟล์ .ntc.igcare / .ntc_igcare\n".into(),
    );

    m.insert(
        "cli.flag.ignore".into(),
        " --ignore <name> ละเว้นชื่อไดเรกทอรี".into(),
    );

    m.insert(
        "cli.flag.ignored".into(),
        " --ignored แสดงรายการที่ถูกละเว้นปัจจุบัน".into(),
    );

    m.insert(
        "cli.flag.ignoref".into(),
        " --ignoref <ext> ละเว้นนามสกุลไฟล์".into(),
    );

    m.insert(
        "cli.flag.ignoren".into(),
        " --ignoren <file> ละเว้นไฟล์เฉพาะ (เช่น Cargo.lock)".into(),
    );

    m.insert(
        "cli.flag.image".into(),
        " -image <path> to <fmt> แปลงภาพเป็นเอกสารสำหรับ AI (json|md|html|txt)".into(),
    );

    m.insert(
        "cli.flag.init".into(),
        " --init <file> สร้างเทมเพลตเริ่มต้นและเปิดในตัวแก้ไข".into(),
    );

    m.insert(
        "cli.flag.input".into(),
        " -i, --input <path> ประมวลผลไฟล์หรือไดเรกทอรี".into(),
    );

    m.insert(
        "cli.flag.list".into(),
        " --list, --fun แสดงรายการฟังก์ชันบรรทัดคำสั่งทั้งหมด".into(),
    );

    m.insert(
        "cli.flag.math".into(),
        " --math <EXPR> ประเมินนิพจน์คณิตศาสตร์ (เช่น --math \"3+4*5\")".into(),
    );

    m.insert(
        "cli.flag.output".into(),
        " -o, --output <file> บันทึกผลลัพธ์ไปยังไฟล์ที่ระบุ".into(),
    );

    m.insert(
        "cli.flag.ral_export_all".into(),
        " --ral-export-all <name> ส่งออก run alias ทั้งหมดไปยัง <name>.ntc.ral".into(),
    );

    m.insert(
        "cli.flag.ral_export_select".into(),
        " --ral-export-select <name> เลือก alias เพื่อส่งออก".into(),
    );

    m.insert(
        "cli.flag.ral_import".into(),
        " --ral-import <file> นำเข้า alias จากไฟล์ .ntc.ral / .ntc_ral".into(),
    );

    m.insert(
        "cli.flag.say".into(),
        " -say, -print <text> พิมพ์ข้อความไปยัง stdout".into(),
    );

    m.insert(
        "cli.flag.setA".into(),
        " --setA [ON|OFF] แสดง/ตั้งค่า autosuggest (ข้อความเลือน)".into(),
    );

    m.insert(
        "cli.flag.setC".into(),
        " --setC [ON|OFF] แสดงหรือสลับสีผลลัพธ์".into(),
    );

    m.insert(
        "cli.flag.setD".into(),
        " --setD [depth] แสดงหรือตั้งค่าความลึกการเรียกซ้ำสูงสุด (ต่ำสุด: 1, สูงสุด: 20)".into(),
    );

    m.insert(
        "cli.flag.setH".into(),
        " --setH [path|ON|OFF] แสดง/ตั้งค่าเส้นทางประวัติหรือเปิด/ปิดใช้งาน".into(),
    );

    m.insert(
        "cli.flag.setL".into(),
        " --setL [ON|OFF] แสดงหรือสลับหมายเลขบรรทัดสำหรับการแสดงไฟล์".into(),
    );

    m.insert(
        "cli.flag.setO".into(),
        " --setO [path] แสดงหรือตั้งค่าไดเรกทอรีผลลัพธ์ (ค่าเริ่มต้น: Desktop)".into(),
    );

    m.insert(
        "cli.flag.setT".into(),
        " --setT [threads] แสดงหรือตั้งค่าจำนวนเธรด (ค่าเริ่มต้น: 4)".into(),
    );

    m.insert(
        "cli.flag.showcg".into(),
        " --showcg แสดงภาพรวมการกำหนดค่าปัจจุบัน".into(),
    );

    m.insert(
        "cli.flag.size".into(),
        " --size แสดงขนาดไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "cli.flag.tp_add".into(),
        " --tp-add <name> บันทึกไดเรกทอรีปัจจุบันเป็นจุดเทเลพอร์ต".into(),
    );

    m.insert(
        "cli.flag.tp_list".into(),
        " --tp-list แสดงรายการจุดเทเลพอร์ตทั้งหมด".into(),
    );

    m.insert(
        "cli.flag.tp_rm".into(),
        " --tp-rm <name> ลบจุดเทเลพอร์ต\n".into(),
    );

    m.insert(
        "cli.flag.version".into(),
        " --version แสดงข้อมูลเวอร์ชัน".into(),
    );

    m.insert(
        "cli.flag.view".into(),
        " --view ดูโครงสร้างไดเรกทอรีปัจจุบันอย่างรวดเร็ว".into(),
    );

    m.insert(
        "cli.flag.view_size".into(),
        " --view --size ดูโครงสร้างอย่างรวดเร็วพร้อมขนาดไดเรกทอรี\n".into(),
    );

    m.insert(
        "cli.flag.watch_flag".into(),
        " --watch [ON|OFF] แสดง/ตั้งค่าสถานะตัวเฝ้าดูไฟล์".into(),
    );

    m.insert(
        "cli.flag.where".into(),
        " --where แสดงตำแหน่งไฟล์ปฏิบัติการและการกำหนดค่า ntc\n".into(),
    );

    m.insert(
        "cli.help.description".into(),
        "การรวมของ Navigation, Project Toolkit Center hub.\n".into(),
    );

    m.insert(
        "cli.help.title".into(),
        "ntc <version> \u{2014} Navigate, Toolkit, Center".into(),
    );

    m.insert("cli.helpers.basic_usage".into(), " ntc [OPTIONS]\n ntc -i <path> [-o <output>]\n ntc -i <path> --cp คัดลอกรายงานไปยังคลิปบอร์ด\n".into());

    m.insert("cli.helpers.cli_examples".into(), " ntc เปิดเชลล์แบบโต้ตอบ\n ntc @web เปิดและเทเลพอร์ตไปยังจุดบันทึก 'web'\n ntc --math \"3+4*5\" ประเมินนิพจน์คณิตศาสตร์\n ntc --math \"sin(PI/2)\" คณิตศาสตร์พร้อมฟังก์ชันและค่าคงที่\n ntc -i src สร้างรายงาน TXT ของไดเรกทอรี src\n ntc -i src --cp คัดลอกโครงสร้างไดเรกทอรีไปยังคลิปบอร์ด\n ntc -i src -f json --cp คัดลอกรายงาน JSON ไปยังคลิปบอร์ด\n ntc -i src -f pdf สร้างรายงาน PDF จาก src\n ntc -i src -f docx สร้างรายงาน DOCX จาก src\n ntc -i src -f xlsx สร้างรายงาน XLSX (พร้อมการวิเคราะห์การอ้างอิง)\n ntc -i file.txt แสดงเนื้อหาไฟล์\n ntc --setL ON เปิดใช้งานหมายเลขบรรทัด\n ntc --showcg แสดงการกำหนดค่า\n ntc -say \"Hello World\" พิมพ์ Hello World\n ntc --watch ON เปิดใช้งานตัวเฝ้าดูไฟล์\n ntc -image display screenshot.png แสดงภาพในเทอร์มินัล\n".into());

    m.insert(
        "cli.helpers.config_header".into(),
        "ตัวเลือกการกำหนดค่า:".into(),
    );

    m.insert("cli.helpers.config_options".into(), " --setO [path] แสดงหรือตั้งค่าไดเรกทอรีผลลัพธ์ (ค่าเริ่มต้น: Desktop)\n --setD [depth] แสดงหรือตั้งค่าความลึกการเรียกซ้ำสูงสุด (ต่ำสุด: 1, สูงสุด: 20)\n --setL [ON|OFF] แสดงหรือสลับหมายเลขบรรทัดสำหรับการแสดงไฟล์\n --setC [ON|OFF] แสดงหรือสลับสีผลลัพธ์\n --setT [threads] แสดงหรือตั้งค่าจำนวนเธรด (ค่าเริ่มต้น: 4)\n --setH [path|ON|OFF] แสดง/ตั้งค่าเส้นทางประวัติหรือเปิด/ปิดใช้งาน\n --setA [ON|OFF] แสดง/ตั้งค่า autosuggest (ข้อความเลือน)\n --showcg แสดงภาพรวมการกำหนดค่าปัจจุบัน\n --watch [ON|OFF] แสดง/ตั้งค่าสถานะตัวเฝ้าดูไฟล์\n --where แสดงตำแหน่งไฟล์ปฏิบัติการและการกำหนดค่า ntc\n".into());

    m.insert("cli.helpers.editor_header".into(), "ตัวเลือกตัวแก้ไข:".into());

    m.insert("cli.helpers.editor_options".into(), " -e, --edit <file> เปิดไฟล์ในตัวแก้ไขข้อความในตัว\n --init <file> สร้างเทมเพลตเริ่มต้นและเปิดในตัวแก้ไข\n --hyper <name> --lang c สร้างโครงสร้างโปรเจกต์ C/C++ hyper\n".into());

    m.insert("cli.helpers.examples_header".into(), "ตัวอย่าง:".into());

    m.insert(
        "cli.helpers.export_header".into(),
        "การส่งออก ALIAS / IGNORE/CARE:".into(),
    );

    m.insert("cli.helpers.export_options".into(), " --ral-export-all <name> ส่งออก run alias ทั้งหมดไปยัง <name>.ntc.ral\n --ral-export-select <name> เลือก alias เพื่อส่งออก\n --ral-import <file> นำเข้า alias จากไฟล์ .ntc.ral / .ntc_ral\n --igcare-export-all <name> ส่งออกการตั้งค่า ignore/care ทั้งหมด\n --igcare-export-select <name> เลือกหมวดหมู่เพื่อส่งออก\n --igcare-import <file> นำเข้าการตั้งค่าจากไฟล์ .ntc.igcare / .ntc_igcare\n".into());

    m.insert("cli.helpers.igcare_options".into(), " --ignored แสดงรายการที่ถูกละเว้นปัจจุบัน\n --ignore <name> ละเว้นชื่อไดเรกทอรี\n --cared <name> หยุดการละเว้นชื่อไดเรกทอรี\n --ignoref <ext> ละเว้นนามสกุลไฟล์\n --caref <ext> สนใจนามสกุลไฟล์\n --ignoren <file> ละเว้นไฟล์เฉพาะ (เช่น Cargo.lock)\n --caren <file> สนใจไฟล์เฉพาะ\n".into());

    m.insert(
        "cli.helpers.ignore_header".into(),
        "ตัวเลือก IGNORE/CARE:".into(),
    );

    m.insert("cli.helpers.interactive_note".into(), "เฉพาะแบบโต้ตอบ (รัน 'ntc' โดยไม่มีอาร์กิวเมนต์):\n การนำทาง: cd, back, gos, gosc\n เทเลพอร์ต: tp jump, tp to, @name\n บทเรียน: tutorial \u{2014} เริ่มบทเรียนแบบทีละขั้นตอน\n".into());

    m.insert("cli.helpers.other_header".into(), "ตัวเลือกอื่นๆ:".into());

    m.insert("cli.helpers.other_options".into(), " -say, -print <text> พิมพ์ข้อความไปยัง stdout\n -image <path> to <fmt> แปลงภาพเป็นเอกสารสำหรับ AI (json|md|html|txt)\n -x, --explorer [PATH] เปิดตัวสำรวจไฟล์ NTC\n --clear ล้างหน้าจอเทอร์มินัล\n --version แสดงข้อมูลเวอร์ชัน\n --math <EXPR> ประเมินนิพจน์คณิตศาสตร์ (เช่น --math \"3+4*5\")\n --list, --fun แสดงรายการฟังก์ชันบรรทัดคำสั่งทั้งหมด\n --help แสดงข้อความช่วยเหลือนี้\n --generate-completions <SHELL> สร้างความสมบูรณ์ (bash|zsh|fish|powershell)\n".into());

    m.insert("cli.helpers.report_header".into(), "ตัวเลือกรายงาน:".into());

    m.insert("cli.helpers.report_options".into(), " -i, --input <path> ประมวลผลไฟล์หรือไดเรกทอรี\n -o, --output <file> บันทึกผลลัพธ์ไปยังไฟล์ที่ระบุ\n -f, --format <FORMAT> รูปแบบผลลัพธ์: txt, html, json, md, pdf, docx, xlsx (ค่าเริ่มต้น: txt)\n --cp คัดลอกรายงานไปยังคลิปบอร์ดแทนการบันทึกเป็นไฟล์\n --size แสดงขนาดไดเรกทอรีปัจจุบัน\n --view ดูโครงสร้างไดเรกทอรีปัจจุบันอย่างรวดเร็ว\n --view --size ดูโครงสร้างอย่างรวดเร็วพร้อมขนาดไดเรกทอรี\n".into());

    m.insert("cli.helpers.shell_commands".into(), " ntc pathcp คัดลอกเส้นทางไปยังคลิปบอร์ด\n ntc say \"hello\" --loop 3 พิมพ์ข้อความพร้อมลูป\n ntc tl dir . นับบรรทัดในไดเรกทอรี\n ntc ne เปิดตัวแก้ไขข้อความ\n ntc size แสดงขนาดไดเรกทอรี\n ntc view แสดงโครงสร้างไดเรกทอรี\n ntc serve files --port 8080 เริ่มเซิร์ฟเวอร์ file-drive บนพอร์ต 8080\n ntc dl https://example.com/file.zip ดาวน์โหลดพร้อมความคืบหน้า\n ntc encode b64 hello เข้ารหัส Base64 สตริง\n ntc qr \"text\" สร้างรหัส QR ในเทอร์มินัล\n ntc math 3+4*5 ประเมินนิพจน์\n ntc ral add btr \"cargo build --release\" เพิ่ม alias จาก CLI\n".into());

    m.insert(
        "cli.helpers.shell_header".into(),
        "คำสั่งเชลล์ (ใช้งานจาก CLI ได้เช่นกัน):".into(),
    );

    m.insert(
        "cli.helpers.tagline".into(),
        "การรวมของ Navigation, Project Toolkit Center hub.\n".into(),
    );

    m.insert("cli.helpers.tp_header".into(), "จุดบันทึกเทเลพอร์ต:".into());

    m.insert("cli.helpers.tp_options".into(), " --tp-add <name> บันทึกไดเรกทอรีปัจจุบันเป็นจุดเทเลพอร์ต\n --tp-list แสดงรายการจุดเทเลพอร์ตทั้งหมด\n --tp-rm <name> ลบจุดเทเลพอร์ต\n".into());

    m.insert("cli.helpers.usage_header".into(), "การใช้งาน:".into());

    m.insert("cli.new.usage_header".into(), "การใช้งาน:".into());

    m.insert(
        "cli.new.usage_shell".into(),
        "  ntc                       เปิดเชลล์แบบโต้ตอบ".into(),
    );

    m.insert(
        "cli.new.usage_cmd".into(),
        "  ntc <command> [args...]   รันคำสั่งเชลล์แบบไม่โต้ตอบ".into(),
    );

    m.insert(
        "cli.new.usage_command".into(),
        "  ntc -c, --command <line>  รันหนึ่งบรรทัดคำสั่งตามที่พิมพ์ โดยไม่ประกอบ argv ใหม่".into(),
    );

    m.insert(
        "cli.command.missing".into(),
        "ไม่มีค่าสำหรับ -c/--command".into(),
    );

    m.insert(
        "cli.command.unexpected".into(),
        "-c/--command รับได้เพียงหนึ่งบรรทัดคำสั่งที่ใส่เครื่องหมายคำพูด".into(),
    );

    m.insert(
        "cli.new.usage_new".into(),
        "  ntc -n, --new [command]   เปิดเทอร์มินัลใหม่ (รันคำสั่งแล้วค้างแบบโต้ตอบ)".into(),
    );

    m.insert(
        "cli.new.usage_upgrade".into(),
        "  ntc --upgrade             อัปเกรด ntc เป็นเวอร์ชันล่าสุด".into(),
    );

    m.insert(
        "cli.new.usage_version".into(),
        "  ntc --version, -v         แสดงข้อมูลเวอร์ชัน".into(),
    );

    m.insert(
        "cli.new.usage_help".into(),
        "  ntc --help, -h            แสดงความช่วยเหลือนี้".into(),
    );

    m.insert("cli.new.examples_header".into(), "ตัวอย่าง:".into());

    m.insert(
        "cli.new.ex_help".into(),
        "  ntc help                  แสดงความช่วยเหลือของเชลล์".into(),
    );

    m.insert(
        "cli.new.ex_version".into(),
        "  ntc version               แสดงเวอร์ชันผ่านเชลล์".into(),
    );

    m.insert(
        "cli.new.ex_alias".into(),
        "  ntc t                     รัน ral alias 't' (เช่น taskmgr)".into(),
    );

    m.insert(
        "cli.new.ex_new".into(),
        "  ntc -n                    เปิดเทอร์มินัลแบบโต้ตอบใหม่".into(),
    );

    m.insert(
        "cli.new.ex_new_cmd".into(),
        "  ntc -n t                  เปิดเทอร์มินัลใหม่ รัน 't' แล้วค้างแบบโต้ตอบ".into(),
    );

    m.insert(
        "cli.new.ex_command".into(),
        "  ntc -c 'git commit -m \"fix [skip ci]\"'  รันบรรทัดนั้นตามที่เขียน".into(),
    );

    m.insert("cli.new.opened".into(), "เปิดเทอร์มินัลใหม่แล้ว".into());

    m.insert(
        "cli.new.no_terminal".into(),
        "ไม่พบเทอร์มินัล (ลองแล้ว: {})".into(),
    );

    m.insert(
        "cli.new.unsupported".into(),
        "ntc -n/--new รองรับเฉพาะ Windows, Linux และ macOS".into(),
    );

    m.insert(
        "cli.interactive.navigation".into(),
        " การนำทาง: cd, back, gos, gosc".into(),
    );

    m.insert(
        "cli.interactive.teleport".into(),
        " เทเลพอร์ต: tp jump, tp to, @name".into(),
    );

    m.insert(
        "cli.interactive.tutorial".into(),
        " บทเรียน: tutorial \u{2014} เริ่มบทเรียนแบบทีละขั้นตอน\n".into(),
    );

    m.insert(
        "cli.known_flag.cared".into(),
        "--cared <name> หยุดการละเว้นไดเรกทอรี".into(),
    );

    m.insert(
        "cli.known_flag.caref".into(),
        "--caref <ext> สนใจนามสกุลไฟล์".into(),
    );

    m.insert(
        "cli.known_flag.caren".into(),
        "--caren <file> สนใจไฟล์เฉพาะ".into(),
    );

    m.insert(
        "cli.known_flag.clear".into(),
        "--clear ล้างหน้าจอเทอร์มินัล".into(),
    );

    m.insert(
        "cli.known_flag.cp".into(),
        "--cp คัดลอกรายงานไปยังคลิปบอร์ด".into(),
    );

    m.insert(
        "cli.known_flag.explorer".into(),
        "-x, --explorer [PATH] เปิดตัวสำรวจไฟล์ NTC".into(),
    );

    m.insert(
        "cli.known_flag.generate_completions".into(),
        "--generate-completions <SHELL> สร้างความสมบูรณ์ของเชลล์ (bash|zsh|fish|powershell)".into(),
    );

    m.insert(
        "cli.known_flag.help_flag".into(),
        "--help แสดงความช่วยเหลือ".into(),
    );

    m.insert(
        "cli.known_flag.igcare_export_all".into(),
        "--igcare-export-all <name> ส่งออกการตั้งค่า ignore/care ทั้งหมดไปยัง <name>.ntc.igcare".into(),
    );

    m.insert(
        "cli.known_flag.igcare_export_select".into(),
        "--igcare-export-select <name> เลือกหมวดหมู่เพื่อส่งออกไปยัง <name>.ntc.igcare".into(),
    );

    m.insert(
        "cli.known_flag.igcare_import".into(),
        "--igcare-import <file> นำเข้าการตั้งค่า ignore/care จากไฟล์ .ntc.igcare / .ntc_igcare".into(),
    );

    m.insert(
        "cli.known_flag.ignore".into(),
        "--ignore <name> ละเว้นชื่อไดเรกทอรี".into(),
    );

    m.insert(
        "cli.known_flag.ignored".into(),
        "--ignored แสดงรายการที่ถูกละเว้น".into(),
    );

    m.insert(
        "cli.known_flag.ignoref".into(),
        "--ignoref <ext> ละเว้นนามสกุลไฟล์".into(),
    );

    m.insert(
        "cli.known_flag.ignoren".into(),
        "--ignoren <file> ละเว้นไฟล์เฉพาะ".into(),
    );

    m.insert(
        "cli.known_flag.input".into(),
        "-i, --input <path> ไฟล์หรือไดเรกทอรีอินพุต".into(),
    );

    m.insert(
        "cli.known_flag.list".into(),
        "--list, --fun แสดงรายการฟังก์ชันบรรทัดคำสั่งทั้งหมด".into(),
    );

    m.insert(
        "cli.known_flag.math".into(),
        "--math <EXPR> ประเมินนิพจน์คณิตศาสตร์ (เช่น --math \"3+4*5\")".into(),
    );

    m.insert(
        "cli.known_flag.no_args".into(),
        "(ไม่มีอาร์กิวเมนต์) เปิดโหมดโต้ตอบ".into(),
    );

    m.insert(
        "cli.known_flag.output".into(),
        "-o, --output <file> ชื่อไฟล์ผลลัพธ์".into(),
    );

    m.insert(
        "cli.known_flag.ral_export_all".into(),
        "--ral-export-all <name> ส่งออก run alias ทั้งหมดไปยัง <name>.ntc.ral".into(),
    );

    m.insert(
        "cli.known_flag.ral_export_select".into(),
        "--ral-export-select <name> เลือก run alias เพื่อส่งออกไปยัง <name>.ntc.ral".into(),
    );

    m.insert(
        "cli.known_flag.ral_import".into(),
        "--ral-import <file> นำเข้า run alias จากไฟล์ .ntc.ral / .ntc_ral".into(),
    );

    m.insert(
        "cli.known_flag.say".into(),
        "-say, -print <text> พิมพ์ข้อความไปยัง stdout".into(),
    );

    m.insert(
        "cli.known_flag.setC".into(),
        "--setC [ON|OFF] แสดงหรือตั้งค่าสีผลลัพธ์".into(),
    );

    m.insert(
        "cli.known_flag.setD".into(),
        "--setD [depth] แสดงหรือตั้งค่าความลึกสูงสุด (1-20)".into(),
    );

    m.insert(
        "cli.known_flag.setH".into(),
        "--setH [path|ON|OFF] แสดงหรือตั้งค่าเส้นทาง/สถานะประวัติ".into(),
    );

    m.insert(
        "cli.known_flag.setL".into(),
        "--setL [ON|OFF] แสดงหรือตั้งค่าหมายเลขบรรทัด".into(),
    );

    m.insert(
        "cli.known_flag.setO".into(),
        "--setO [path] แสดงหรือตั้งค่าไดเรกทอรีผลลัพธ์".into(),
    );

    m.insert(
        "cli.known_flag.setT".into(),
        "--setT [threads] แสดงหรือตั้งค่าจำนวนเธรด".into(),
    );

    m.insert(
        "cli.known_flag.showcg".into(),
        "--showcg แสดงภาพรวมการกำหนดค่าปัจจุบัน".into(),
    );

    m.insert(
        "cli.known_flag.size".into(),
        "--size แสดงขนาดไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "cli.known_flag.path".into(),
        "--path <path|@tp> เส้นทางเป้าหมายหรือจุดบันทึก (ใช้กับ --size หรือ --view)".into(),
    );

    m.insert(
        "cli.known_flag.teleport_at".into(),
        "ntc @<name> เปิดและเทเลพอร์ตไปยังจุดบันทึก".into(),
    );

    m.insert(
        "cli.known_flag.tp_add".into(),
        "--tp-add <name> บันทึกไดเรกทอรีปัจจุบันเป็นจุดเทเลพอร์ต".into(),
    );

    m.insert(
        "cli.known_flag.tp_list".into(),
        "--tp-list แสดงรายการจุดเทเลพอร์ตทั้งหมด".into(),
    );

    m.insert(
        "cli.known_flag.tp_rm".into(),
        "--tp-rm <name> ลบจุดเทเลพอร์ต".into(),
    );

    m.insert(
        "cli.known_flag.upgrade".into(),
        "--upgrade ตรวจสอบอัปเดตและอัปเกรด ntc".into(),
    );

    m.insert(
        "cli.known_flag.version".into(),
        "--version แสดงข้อมูลเวอร์ชัน".into(),
    );

    m.insert(
        "cli.known_flag.view".into(),
        "--view ดูโครงสร้างไดเรกทอรีปัจจุบันอย่างรวดเร็ว".into(),
    );

    m.insert(
        "cli.known_flag.view_size".into(),
        "--view --size ดูโครงสร้างอย่างรวดเร็วพร้อมขนาดไดเรกทอรี".into(),
    );

    m.insert(
        "cli.known_flag.watch".into(),
        "--watch [ON|OFF] แสดงหรือตั้งค่าสถานะตัวเฝ้าดูไฟล์".into(),
    );

    m.insert(
        "cli.known_flag.where".into(),
        "--where แสดงตำแหน่งไฟล์ปฏิบัติการและการกำหนดค่า ntc".into(),
    );

    m.insert("cli.logo.c".into(), "C".into());

    m.insert("cli.logo.center".into(), "Center".into());

    m.insert("cli.logo.letters_format".into(), " {} {} {}".into());

    m.insert("cli.logo.n".into(), "N".into());

    m.insert("cli.logo.navigate".into(), "Navigate".into());

    m.insert("cli.logo.subtitle_format".into(), " {} {} {}".into());

    m.insert("cli.logo.t".into(), "T".into());

    m.insert("cli.logo.toolkit".into(), "Toolkit".into());

    m.insert(
        "cli.run.about".into(),
        "Navigate, Tree, Cat - ตัวแสดงโครงสร้างไดเรกทอรีและตัวเชื่อมไฟล์".into(),
    );

    m.insert("cli.run.help_cared".into(), "cared".into());

    m.insert("cli.run.help_caref".into(), "caref".into());

    m.insert("cli.run.help_caren".into(), "caren".into());

    m.insert("cli.run.help_clear".into(), "ล้างหน้าจอเทอร์มินัล".into());

    m.insert(
        "cli.run.help_copy".into(),
        "คัดลอกรายงานไปยังคลิปบอร์ดแทนการบันทึกเป็นไฟล์".into(),
    );

    m.insert(
        "cli.run.help_edit".into(),
        "เปิดไฟล์ในตัวแก้ไขข้อความในตัว".into(),
    );

    m.insert(
        "cli.run.help_explorer".into(),
        "เปิดตัวสำรวจไฟล์ NTC (เส้นทางเริ่มต้นไม่บังคับ)".into(),
    );

    m.insert(
        "cli.run.help_format".into(),
        "รูปแบบผลลัพธ์: txt, html, json, md".into(),
    );

    m.insert(
        "cli.run.help_generate_completions".into(),
        "สร้างสคริปต์ความสมบูรณ์ของเชลล์ (bash|zsh|fish|powershell)".into(),
    );

    m.insert(
        "cli.run.help_helpextra".into(),
        "แสดงความช่วยเหลือเพิ่มเติมสำหรับคำสั่งย่อย".into(),
    );

    m.insert(
        "cli.run.help_hyper".into(),
        "สร้างโครงสร้างโปรเจกต์ hyper (ไลบรารี DSA)".into(),
    );

    m.insert(
        "cli.run.help_igcare_export_all".into(),
        "ส่งออกการตั้งค่า ignore/care ทั้งหมดไปยัง <name>.ntc.igcare".into(),
    );

    m.insert(
        "cli.run.help_igcare_export_select".into(),
        "เลือกหมวดหมู่เพื่อส่งออกไปยัง <name>.ntc.igcare".into(),
    );

    m.insert(
        "cli.run.help_igcare_import".into(),
        "นำเข้าการตั้งค่า ignore/care จากไฟล์ .ntc.igcare / .ntc_igcare".into(),
    );

    m.insert(
        "cli.run.help_ignore".into(),
        "แสดงตำแหน่งของไฟล์ปฏิบัติการ ntc".into(),
    );

    m.insert("cli.run.help_ignored".into(), "ignoren".into());

    m.insert("cli.run.help_ignoref".into(), "ignoref".into());

    m.insert("cli.run.help_ignoren".into(), "ignoren".into());

    m.insert(
        "cli.run.help_image".into(),
        "แปลงภาพเป็นเอกสาร (JSON, MD, HTML, TXT)".into(),
    );

    m.insert(
        "cli.run.help_image_to".into(),
        "รูปแบบผลลัพธ์สำหรับการแปลงภาพ: json, md, html, txt".into(),
    );

    m.insert(
        "cli.run.help_init".into(),
        "สร้างไฟล์เริ่มต้นจากเทมเพลตและเปิดในตัวแก้ไข".into(),
    );

    m.insert(
        "cli.run.help_input".into(),
        "เส้นทางไฟล์หรือไดเรกทอรีอินพุต".into(),
    );

    m.insert("cli.run.help_lang".into(), "ภาษาสำหรับโปรเจกต์ hyper".into());

    m.insert(
        "cli.run.help_list".into(),
        "แสดงรายการฟังก์ชันบรรทัดคำสั่งทั้งหมด".into(),
    );

    m.insert("cli.run.help_math".into(), "ประเมินนิพจน์คณิตศาสตร์".into());

    m.insert(
        "cli.run.help_mode".into(),
        "สลับระหว่างโหมดปกติและโหมดผู้ดูแล".into(),
    );

    m.insert("cli.run.help_modn".into(), "modn".into());

    m.insert("cli.run.help_output".into(), "ชื่อไฟล์ผลลัพธ์สำหรับรายงาน".into());

    m.insert(
        "cli.run.help_ral_export_all".into(),
        "ส่งออก run alias ทั้งหมดไปยัง <name>.ntc.ral".into(),
    );

    m.insert(
        "cli.run.help_ral_export_select".into(),
        "เลือก run alias เพื่อส่งออกไปยัง <name>.ntc.ral".into(),
    );

    m.insert(
        "cli.run.help_ral_import".into(),
        "นำเข้า run alias จากไฟล์ .ntc.ral / .ntc_ral".into(),
    );

    m.insert("cli.run.help_say".into(), "พิมพ์ข้อความไปยัง stdout".into());

    m.insert(
        "cli.run.help_seta".into(),
        "แสดงหรือตั้งค่า autosuggest (ข้อความเลือน) (ON/OFF)".into(),
    );

    m.insert(
        "cli.run.help_setc".into(),
        "แสดงหรือตั้งค่าสีผลลัพธ์ (ON/OFF)".into(),
    );

    m.insert(
        "cli.run.help_setd".into(),
        "แสดงหรือตั้งค่าความลึกการเรียกซ้ำสูงสุด".into(),
    );

    m.insert(
        "cli.run.help_seth".into(),
        "แสดงหรือตั้งค่าประวัติ (path/ON/OFF/default)".into(),
    );

    m.insert(
        "cli.run.help_setl".into(),
        "แสดงหรือตั้งค่าการแสดงหมายเลขบรรทัด (ON/OFF)".into(),
    );

    m.insert(
        "cli.run.help_seto".into(),
        "แสดงหรือตั้งค่าไดเรกทอรีผลลัพธ์เริ่มต้น".into(),
    );

    m.insert("cli.run.help_sett".into(), "แสดงหรือตั้งค่าจำนวนเธรด".into());

    m.insert(
        "cli.run.help_showcg".into(),
        "แสดงภาพรวมการกำหนดค่าปัจจุบัน".into(),
    );

    m.insert(
        "cli.run.help_size".into(),
        "แสดงขนาดของไฟล์หรือไดเรกทอรี".into(),
    );

    m.insert(
        "cli.run.help_path".into(),
        "เส้นทางเป้าหมายหรือจุดบันทึก (ใช้กับ --size หรือ --view)".into(),
    );

    m.insert(
        "cli.run.help_time".into(),
        "แสดงเวลาที่ใช้ (ใช้ร่วมกับ --size หรือ --view)".into(),
    );

    m.insert(
        "cli.run.help_tp_add".into(),
        "บันทึกไดเรกทอรีปัจจุบันเป็นจุดเทเลพอร์ต".into(),
    );

    m.insert(
        "cli.run.help_tp_list".into(),
        "แสดงรายการจุดเทเลพอร์ตทั้งหมด".into(),
    );

    m.insert("cli.run.help_tp_rm".into(), "ลบจุดเทเลพอร์ต".into());

    m.insert(
        "cli.run.help_upgrade".into(),
        "ตรวจสอบอัปเดตและอัปเกรด ntc เป็นเวอร์ชันล่าสุด".into(),
    );

    m.insert("cli.run.help_version".into(), "แสดงข้อมูลเวอร์ชัน".into());

    m.insert(
        "cli.run.help_view".into(),
        "ดูโครงสร้างไดเรกทอรีปัจจุบันอย่างรวดเร็ว".into(),
    );

    m.insert(
        "cli.run.help_watch".into(),
        "แสดงหรือตั้งค่าตัวเฝ้าดูไฟล์ (ON/OFF)".into(),
    );

    m.insert(
        "cli.run.help_where".into(),
        "แสดงตำแหน่งของไฟล์ปฏิบัติการ ntc".into(),
    );

    m.insert("cli.section.config".into(), "ตัวเลือกการกำหนดค่า:".into());

    m.insert("cli.section.editor".into(), "ตัวเลือกตัวแก้ไข:".into());

    m.insert("cli.section.examples".into(), "ตัวอย่าง:".into());

    m.insert(
        "cli.section.export".into(),
        "การส่งออก ALIAS / IGNORE/CARE:".into(),
    );

    m.insert("cli.section.igcare".into(), "ตัวเลือก IGNORE/CARE:".into());

    m.insert(
        "cli.section.interactive_only".into(),
        "เฉพาะแบบโต้ตอบ (รัน 'ntc' โดยไม่มีอาร์กิวเมนต์):".into(),
    );

    m.insert("cli.section.other".into(), "ตัวเลือกอื่นๆ:".into());

    m.insert("cli.section.report".into(), "ตัวเลือกรายงาน:".into());

    m.insert(
        "cli.section.shell_commands".into(),
        "คำสั่งเชลล์ (ใช้งานจาก CLI ได้เช่นกัน):".into(),
    );

    m.insert("cli.section.teleport".into(), "จุดบันทึกเทเลพอร์ต:".into());

    m.insert(
        "cli.shell_cmd.dl".into(),
        " ntc dl https://example.com/file.zip ดาวน์โหลดพร้อมความคืบหน้า".into(),
    );

    m.insert(
        "cli.shell_cmd.encode".into(),
        " ntc encode b64 hello เข้ารหัส Base64 สตริง".into(),
    );

    m.insert(
        "cli.shell_cmd.math".into(),
        " ntc math 3+4*5 ประเมินนิพจน์".into(),
    );

    m.insert("cli.shell_cmd.ne".into(), " ntc ne เปิดตัวแก้ไขข้อความ".into());

    m.insert(
        "cli.shell_cmd.pathcp".into(),
        " ntc pathcp คัดลอกเส้นทางไปยังคลิปบอร์ด".into(),
    );

    m.insert(
        "cli.shell_cmd.qr".into(),
        " ntc qr \"text\" สร้างรหัส QR ในเทอร์มินัล".into(),
    );

    m.insert(
        "cli.shell_cmd.ral_add".into(),
        " ntc ral add btr \"cargo build --release\" เพิ่ม alias จาก CLI\n".into(),
    );

    m.insert(
        "cli.shell_cmd.say_loop".into(),
        " ntc say \"hello\" --loop 3 พิมพ์ข้อความพร้อมลูป".into(),
    );

    m.insert(
        "cli.shell_cmd.serve".into(),
        " ntc serve files --port 8080 เริ่มเซิร์ฟเวอร์ file-drive บนพอร์ต 8080".into(),
    );

    m.insert(
        "cli.shell_cmd.size".into(),
        " ntc size แสดงขนาดไดเรกทอรี".into(),
    );

    m.insert(
        "cli.shell_cmd.tl".into(),
        " ntc tl dir . นับบรรทัดในไดเรกทอรี".into(),
    );

    m.insert(
        "cli.shell_cmd.view".into(),
        " ntc view แสดงโครงสร้างไดเรกทอรี".into(),
    );

    m.insert("cli.usage.basic".into(), " ntc [OPTIONS]".into());

    m.insert(
        "cli.usage.clipboard".into(),
        " ntc -i <path> --cp คัดลอกรายงานไปยังคลิปบอร์ด\n".into(),
    );

    m.insert("cli.usage.header".into(), "การใช้งาน:".into());

    m.insert(
        "cli.usage.input".into(),
        " ntc -i <path> [-o <output>]".into(),
    );

    m.insert(
        "cli.new.usage_here".into(),
        "  ntc --here                เริ่ม shell แบบโต้ตอบในโฟลเดอร์ปัจจุบัน".into(),
    );

    m.insert(
        "cli.new.usage_path".into(),
        "  ntc -p, --path <path>     เริ่ม shell แบบโต้ตอบใน <path>".into(),
    );

    m.insert(
        "cli.path.missing".into(),
        "ไม่พบค่าสำหรับ -p/--path".into(),
    );

    m.insert(
        "cli.path.not_a_directory".into(),
        "ไม่ใช่โฟลเดอร์: {}".into(),
    );

}
