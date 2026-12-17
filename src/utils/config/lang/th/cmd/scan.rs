use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.scan.depth_usage".into(),
        "การใช้งาน: scan ext <นามสกุล...> [-d|--depth <n>] [-s|--size] [--care]".into(),
    );

    m.insert("cmd.scan.examples_title".into(), "ตัวอย่าง:".into());

    m.insert(
        "cmd.scan.ext_usage".into(),
        "การใช้งาน: scan ext <นามสกุล...> [-d|--depth <n>] [-s|--size] [--care]".into(),
    );

    m.insert("cmd.scan.help_ext".into(), "  scan ext <นามสกุล...> [-d|--depth <n>] [-s|--size] [--care]  แสดงไฟล์ตามนามสกุล (ไม่นับบรรทัด)".into());

    m.insert(
        "cmd.scan.help_files".into(),
        "  scan files [แบบ] [-d|--depth <n>] [-s|--size] [--care]  แสดงไฟล์ตามชื่อ (* = ทั้งหมด)".into(),
    );

    m.insert(
        "cmd.scan.help_dir".into(),
        "  scan dir [แบบ] [-d|--depth <n>] [-s|--size] [--care]  แสดงไดเรกทอรีตามชื่อ (* = ทั้งหมด)"
            .into(),
    );

    m.insert("cmd.scan.help_port".into(), "  scan port [host] [--top N | --ports <spec> | --all] [--timeout MS]  สแกนพอร์ต TCP (ค่าเริ่มต้น localhost, ทุกพอร์ต)".into());

    m.insert(
        "cmd.scan.missing_ports".into(),
        "ไม่พบค่าหลัง '--ports'.".into(),
    );

    m.insert(
        "cmd.scan.missing_timeout".into(),
        "ไม่พบค่าหลัง '--timeout'.".into(),
    );

    m.insert("cmd.scan.missing_top".into(), "ไม่พบค่าหลัง '--top'.".into());

    m.insert("cmd.scan.invalid_depth".into(), "ความลึกไม่ถูกต้อง: {}".into());

    m.insert(
        "cmd.scan.invalid_timeout".into(),
        "ค่า --timeout ไม่ถูกต้อง: '{}'".into(),
    );

    m.insert(
        "cmd.scan.invalid_top".into(),
        "ค่า --top ไม่ถูกต้อง: '{}'".into(),
    );

    m.insert("cmd.scan.list_title".into(), "ผลสแกน: {}".into());

    m.insert("cmd.scan.no_files".into(), "ไม่พบไฟล์ {}".into());

    m.insert("cmd.scan.port_done".into(), "เปิด: {} จาก {} ที่สแกน".into());

    m.insert(
        "cmd.scan.files_usage".into(),
        "การใช้งาน: scan files [แบบ] [-d|--depth <n>] [-s|--size] [--care]".into(),
    );

    m.insert(
        "cmd.scan.dir_usage".into(),
        "การใช้งาน: scan dir [แบบ] [-d|--depth <n>] [-s|--size] [--care]".into(),
    );

    m.insert("cmd.scan.no_dirs".into(), "ไม่พบไดเรกทอรี {}".into());

    m.insert("cmd.scan.total_dirs".into(), "ทั้งหมด: {} ไดเรกทอรี".into());

    m.insert(
        "cmd.scan.total_dirs_size".into(),
        "ทั้งหมด: {} ไดเรกทอรี ({})".into(),
    );

    m.insert("cmd.scan.port_none".into(), "ไม่มีพอร์ตเปิดบน {}".into());

    m.insert(
        "cmd.scan.port_start".into(),
        "กำลังสแกน {} ({} ports)...".into(),
    );

    m.insert("cmd.scan.port_title".into(), "พอร์ตที่เปิดบน {}:".into());

    m.insert(
        "cmd.scan.progress".into(),
        "กำลังสแกน {} … {}/{} ({}%) · เปิด {}".into(),
    );

    m.insert("cmd.scan.total_files".into(), "ทั้งหมด: {} ไฟล์".into());

    m.insert(
        "cmd.scan.total_files_size".into(),
        "ทั้งหมด: {} ไฟล์ ({})".into(),
    );

    m.insert(
        "cmd.scan.unknown_option".into(),
        "ตัวเลือก scan ไม่รู้จัก: {}".into(),
    );

    m.insert(
        "cmd.scan.unknown_sub".into(),
        "ไม่รู้จักคำสั่งย่อยของ scan: '{}'".into(),
    );

    m.insert(
        "cmd.scan.unexpected_arg".into(),
        "อาร์กิวเมนต์ไม่คาดคิด: '{}'".into(),
    );

    m.insert("cmd.scan.usage_title".into(), "การใช้งาน:".into());

    m.insert(
        "cmd.scan.help_waep".into(),
        "  scan waep <โฮสต์|URL>   ค้นหาเส้นทางบนเว็บ (endpoint discovery)".into(),
    );

    m.insert(
        "cmd.scan.waep_usage".into(),
        "วิธีใช้: scan waep <โฮสต์|โฮสต์:พอร์ต|URL[/base]> [ตัวเลือก] (ดู: scan help)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_target".into(),
        "เป้าหมายไม่ถูกต้อง: {}".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_method".into(),
        "เมธอดไม่ถูกต้อง: {} (ใช้ GET หรือ HEAD)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_status".into(),
        "รายการสถานะไม่ถูกต้อง: {}".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_depth".into(),
        "ความลึกไม่ถูกต้อง: {} (1-4)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_concurrency".into(),
        "จำนวนพร้อมกันไม่ถูกต้อง: {} (1-64)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_timeout".into(),
        "เวลาหมดไม่ถูกต้อง: {} (>=50 ms)".into(),
    );

    m.insert(
        "cmd.scan.waep_bad_header".into(),
        "เฮดเดอร์ไม่ถูกต้อง: {} (รูปแบบ 'Name: value')".into(),
    );

    m.insert(
        "cmd.scan.waep_start".into(),
        "กำลังตรวจสอบ {} ด้วย {} เส้นทาง...".into(),
    );

    m.insert(
        "cmd.scan.waep_none".into(),
        "ไม่มีเส้นทางใดตอบสนองบน {}".into(),
    );

    m.insert("cmd.scan.waep_summary".into(), "พบ {} รายการ".into());

    m.insert("cmd.scan.waep_elapsed".into(), "ใช้เวลา: {} ms".into());

    m.insert("cmd.scan.waep_saved".into(), "บันทึกแล้ว: {}".into());

    m.insert(
        "cmd.scan.waep_save_failed".into(),
        "บันทึก {} ไม่ได้: {}".into(),
    );

    m.insert(
        "cmd.scan.waep_wordlist_failed".into(),
        "อ่าน wordlist {} ไม่ได้: {}".into(),
    );

    m.insert(
        "cmd.scan.waep_empty_wordlist".into(),
        "wordlist {} ไม่มีรายการที่ใช้ได้".into(),
    );

    m.insert("cmd.scan.waep_flags_title".into(), "แฟล็ก:".into());

    m.insert(
        "cmd.scan.waep_flags".into(),
        "-w, --wordlist <ไฟล์>      ใช้ wordlist ของตัวเอง (หนึ่งพาธต่อบรรทัด)\n  -x, --ext <นามสกุล,...>    ทดสอบ word.ext สำหรับแต่ละนามสกุลด้วย\n  -m, --method GET|HEAD      HTTP method (ค่าเริ่มต้น GET)\n  -s, --status <รหัส,...>    รหัสสถานะที่ถือว่าพบ คั่นด้วยจุลภาค\n      --all                  แสดงทุกสถานะ รวม 404\n  -r, --recursive            ไล่ลงไปในพาธที่พบ\n  -d, --depth <1-4>          ความลึกของการไล่ (ค่าเริ่มต้น 1)\n  -c, --concurrency <1-64>   จำนวน probe พร้อมกัน (ค่าเริ่มต้น 16)\n      --timeout <ms>         เวลารอต่อ probe (ค่าเริ่มต้น 4000)\n  -H, --header ชื่อ:ค่า      เพิ่ม header (ใช้ซ้ำได้)\n  -A, --user-agent <ua>      User-Agent header\n  -o, --output <ไฟล์>        บันทึกผลลงไฟล์\n  -q, --quiet                แสดงเฉพาะสรุป\n  -h, --help                 แสดงความช่วยเหลือนี้".into(),
    );

    m.insert("cmd.scan.waep_options_title".into(), "ตัวเลือก:".into());

    m.insert(
        "cmd.scan.waep_options".into(),
        "target        host, host:port, url หรือ url/base (scheme เริ่มต้น http)\n  paths         เส้นทางเต็มที่เปิดในเบราว์เซอร์ได้: .../api จะแสดง /api/files\n  สถานะ 405    ถือว่าพบ (พาธมีอยู่ แต่ method นี้ไม่รองรับ)\n  recursion     ไล่ลงเฉพาะพาธที่ดูเป็นโฟลเดอร์ (ไม่มีจุด)".into(),
    );

    m.insert(
        "cmd.scan.waep_unreachable".into(),
        "ไม่มีการตอบกลับจาก {} - ตรวจสอบโฮสต์ พอร์ต และ scheme (DNS/การเชื่อมต่อ/TLS ล้มเหลว)".into(),
    );

    m.insert(
        "cmd.scan.waep_some_failed".into(),
        "{} จาก {} probe ไม่มีการตอบกลับ (หมดเวลาหรือถูกปฏิเสธการเชื่อมต่อ)".into(),
    );

    m.insert(
        "cmd.scan.help_pid".into(),
        "  scan pid [localhost] [--sort memory|pid|name] [--filter <text>] [--min-memory <size>] [--max-memory <size>] [--offset <n>] [--limit <n>]  แสดงโปรเซสของเครื่องนี้".into(),
    );

    m.insert(
        "cmd.scan.listen_unavailable".into(),
        "อ่านซ็อกเก็ตที่รอรับของเครื่องนี้ไม่ได้ ({}); รายงานเฉพาะผลการเชื่อมต่อ TCP".into(),
    );

    m.insert(
        "cmd.scan.pid_auth_no_tty".into(),
        "SSH ยืนยันตัวตนกับ {} ไม่สำเร็จ; ไม่มีเทอร์มินัลให้ใส่รหัสผ่าน (ใช้ --key หรือ --pass-env)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_filter".into(),
        "ข้อความกรองว่างไม่ได้".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_host".into(),
        "โฮสต์ไม่ถูกต้อง: '{}'".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_limit".into(),
        "ค่า --limit ไม่ถูกต้อง: '{}' (ใช้จำนวนเต็มบวก)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_max_memory".into(),
        "ค่า --max-memory ไม่ถูกต้อง: '{}' (เช่น 512K, 100MB, 1.5GB)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_min_memory".into(),
        "ค่า --min-memory ไม่ถูกต้อง: '{}' (เช่น 512K, 100MB, 1.5GB)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_offset".into(),
        "ค่า --offset ไม่ถูกต้อง: '{}' (ใช้จำนวนเต็มไม่ติดลบ)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_port".into(),
        "พอร์ตไม่ถูกต้อง: '{}'".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_range".into(),
        "--min-memory ต้องไม่มากกว่า --max-memory".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_sort".into(),
        "ค่า --sort ไม่ถูกต้อง: '{}' (ใช้ memory, pid หรือ name)".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_timeout".into(),
        "ค่า --timeout ไม่ถูกต้อง: '{}'".into(),
    );

    m.insert(
        "cmd.scan.pid_bad_user".into(),
        "ชื่อผู้ใช้ SSH ว่างไม่ได้".into(),
    );

    m.insert(
        "cmd.scan.pid_connecting".into(),
        "กำลังเชื่อมต่อ {} ผ่าน SSH...".into(),
    );

    m.insert("cmd.scan.pid_done".into(), "รวม {} โปรเซส".into());

    m.insert(
        "cmd.scan.pid_done_limited".into(),
        "แสดง {} จาก {} โปรเซส".into(),
    );

    m.insert(
        "cmd.scan.pid_header".into(),
        "      PID  ชื่อ                               หน่วยความจำ".into(),
    );

    m.insert(
        "cmd.scan.pid_local_only".into(),
        "scan pid แสดงเฉพาะเครื่องนี้; '{}' เป็นเป้าหมายระยะไกล (ใช้ ps บนโฮสต์นั้น)".into(),
    );

    m.insert(
        "cmd.scan.pid_missing".into(),
        "ไม่มีค่าหลัง '{}'".into(),
    );

    m.insert(
        "cmd.scan.pid_no_match".into(),
        "ไม่พบโปรเซสที่ตรงกับ '{}' บน {}".into(),
    );

    m.insert(
        "cmd.scan.pid_no_match_range".into(),
        "ไม่พบโปรเซสที่ใช้ {} บน {}".into(),
    );

    m.insert(
        "cmd.scan.pid_no_match_range_filter".into(),
        "ไม่พบโปรเซสที่ตรงกับ '{}' และใช้หน่วยความจำ {} บน {}".into(),
    );

    m.insert("cmd.scan.pid_none".into(), "ไม่พบโปรเซสบน {}".into());

    m.insert(
        "cmd.scan.pid_offset_empty".into(),
        "ไม่มีโปรเซสที่ตำแหน่ง {} (ตรงเพียง {} รายการ)".into(),
    );

    m.insert(
        "cmd.scan.pid_password_prompt".into(),
        "รหัสผ่านสำหรับ {}: ".into(),
    );

    m.insert(
        "cmd.scan.pid_profile_bad".into(),
        "โปรไฟล์ nssh '{}' มีโฮสต์หรือพอร์ตไม่ถูกต้อง".into(),
    );

    m.insert(
        "cmd.scan.pid_profile_error".into(),
        "อ่านโปรไฟล์ nssh ไม่ได้: {}".into(),
    );

    m.insert(
        "cmd.scan.pid_ps_empty".into(),
        "'{}' ไม่คืนแถวโปรเซส".into(),
    );

    m.insert(
        "cmd.scan.pid_ps_failed".into(),
        "แสดงโปรเซสบน {} ไม่ได้ (ลอง POSIX ps และ PowerShell แล้ว): {}".into(),
    );

    m.insert(
        "cmd.scan.pid_ps_status".into(),
        "'{}' ออกด้วยสถานะ {}".into(),
    );

    m.insert(
        "cmd.scan.pid_ps_status_msg".into(),
        "'{}' ออกด้วยสถานะ {}: {}".into(),
    );

    m.insert(
        "cmd.scan.pid_range_between".into(),
        "ระหว่าง {} ถึง {}".into(),
    );

    m.insert("cmd.scan.pid_range_max".into(), "ไม่เกิน {}".into());

    m.insert("cmd.scan.pid_range_min".into(), "อย่างน้อย {}".into());

    m.insert(
        "cmd.scan.pid_remote_failed".into(),
        "ค้นหาโปรเซสบน {} ผ่าน SSH ล้มเหลว: {}".into(),
    );

    m.insert("cmd.scan.pid_title".into(), "โปรเซสบน {}:".into());

    m.insert(
        "cmd.scan.pid_title_remote".into(),
        "โปรเซสบน {} (ผ่าน SSH):".into(),
    );

    m.insert(
        "cmd.scan.pid_usage".into(),
        "วิธีใช้: scan pid [localhost] [--sort memory|pid|name] [--desc] [--filter <text>] [--min-memory <size>] [--max-memory <size>] [--offset <n>] [--limit <n>]".into(),
    );
}
