use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("cmd.serve.db_title".into(), "ฐานข้อมูล:".into());

    m.insert(
        "cmd.serve.example_default".into(),
        "  serve files            HTTP บนพอร์ตเริ่มต้นของ files".into(),
    );

    m.insert(
        "cmd.serve.example_port".into(),
        "  serve files 3000       HTTP บนพอร์ต 3000".into(),
    );

    m.insert(
        "cmd.serve.example_spa".into(),
        "  serve files --spa      SPA fallback สำหรับ React Router".into(),
    );

    m.insert(
        "cmd.serve.example_tunnel".into(),
        "  serve files --tunnel   HTTP + อุโมงค์ cloudflared".into(),
    );

    m.insert("cmd.serve.examples_title".into(), "ตัวอย่าง:".into());

    m.insert("cmd.serve.files_stored_title".into(), "ไฟล์ที่เก็บใน:".into());

    m.insert(
        "cmd.serve.help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ bind (ค่าเริ่มต้น: 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.help_help".into(),
        "  --help, -h            แสดงความช่วยเหลือนี้".into(),
    );

    m.insert(
        "cmd.serve.help_port".into(),
        "  --port, -p <port>     พอร์ตที่รับฟัง (ค่าเริ่มต้น: ตามบริการ ดู `serve config`)".into(),
    );

    m.insert(
        "cmd.serve.help_spa".into(),
        "  --spa                 โหมด SPA (fallback ไปที่ index.html)".into(),
    );

    m.insert("cmd.serve.help_title".into(), "HTTP File Server".into());

    m.insert(
        "cmd.serve.help_tunnel".into(),
        "  --tunnel, -t          เปิดเผยผ่านอุโมงค์ cloudflared".into(),
    );

    m.insert(
        "cmd.serve.help_share".into(),
        "  --share [path]        ตรวจเน็ต แล้วแสดง LAN URL + QR สำหรับมือถือ".into(),
    );

    m.insert(
        "cmd.serve.help_qr".into(),
        "  --qr                  บังคับแสดง QR (รวม --share)".into(),
    );

    m.insert(
        "cmd.serve.help_no_qr".into(),
        "  --no-qr               ไม่แสดง QR".into(),
    );

    m.insert(
        "cmd.serve.help_quiet".into(),
        "  --quiet, --no-log     ปิดบันทึกการถ่ายโอน/จัดการไฟล์".into(),
    );

    m.insert(
        "cmd.serve.example_share".into(),
        "  serve files 8080 --share  ตรวจเน็ต แล้วพิมพ์ LAN URL + QR".into(),
    );

    m.insert(
        "cmd.serve.share_checking".into(),
        "กำลังตรวจสอบการเชื่อมต่ออินเทอร์เน็ต...".into(),
    );

    m.insert(
        "cmd.serve.share_online".into(),
        "อินเทอร์เน็ตปกติ — โหมดแชร์".into(),
    );

    m.insert(
        "cmd.serve.share_offline".into(),
        "ไม่มีอินเทอร์เน็ต — แสดงเฉพาะ localhost".into(),
    );

    m.insert("cmd.serve.share_lan_title".into(), "LAN:".into());

    m.insert("cmd.serve.share_path_title".into(), "แชร์:".into());

    m.insert(
        "cmd.serve.share_no_lan".into(),
        "ไม่พบที่อยู่ LAN — แสดงเฉพาะ localhost".into(),
    );

    m.insert(
        "cmd.serve.share_bound_loopback".into(),
        "bind ไว้ที่ loopback: อุปกรณ์ LAN เข้าไม่ถึง (ใช้ค่าเริ่มต้น 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.share_not_private".into(),
        "ที่อยู่ {} ไม่ใช่ช่วง LAN ส่วนตัว".into(),
    );

    m.insert(
        "cmd.serve.share_not_private_hint".into(),
        "การแชร์มือถือต้องใช้ 10.x.x.x, 172.16-31.x.x หรือ 192.168.x.x".into(),
    );

    m.insert(
        "cmd.serve.share_qr_fail".into(),
        "เรนเดอร์ QR ล้มเหลว: {}".into(),
    );

    m.insert(
        "cmd.serve.help_usage".into(),
        "serve files [port] [options]".into(),
    );

    m.insert(
        "cmd.serve.help_web_dir".into(),
        "  --web-dir, -w <dir>   เสิร์ฟไดเรกทอรี frontend ที่กำหนดเอง".into(),
    );

    m.insert(
        "cmd.serve.help_auth".into(),
        "  --auth <user:pass>     ต้องล็อกอินสำหรับ /api/* (เช่น --auth admin:secret)".into(),
    );

    m.insert(
        "cmd.serve.example_auth".into(),
        "  serve files 8080 --auth admin:secret   HTTP พอร์ต 8080, API ต้องล็อกอิน".into(),
    );

    m.insert(
        "cmd.serve.invalid_auth".into(),
        "--auth ไม่ถูกต้อง (ใช้ --auth <user:pass>)".into(),
    );

    m.insert("cmd.serve.missing_auth".into(), "ขาดค่าของ --auth".into());

    m.insert(
        "cmd.serve.auth_on".into(),
        "เปิดการยืนยันตัวตน API สำหรับผู้ใช้ '{}' แล้ว".into(),
    );

    m.insert(
        "cmd.serve.help_lock".into(),
        "  --lock                อ่านอย่างเดียว: ดาวน์โหลด/ดูได้ ห้ามอัปโหลด/แก้ไข/สร้าง/ลบ".into(),
    );

    m.insert(
        "cmd.serve.lock_on".into(),
        "โหมดอ่านอย่างเดียว (--lock): บล็อกอัปโหลด แก้ไข สร้าง และลบแล้ว".into(),
    );
    m.insert(
        "cmd.serve.url_web".into(),
        "หน้าเว็บ:      {}  (เรียกดู + ลากไฟล์มาอัปโหลด)".into(),
    );

    m.insert(
        "cmd.serve.url_upload".into(),
        "อัปโหลด:      {}  (POST multipart, ฟิลด์ 'file')".into(),
    );

    m.insert(
        "cmd.serve.url_download".into(),
        "ดาวน์โหลด:    {}  (ต่อด้วยเส้นทางไฟล์)".into(),
    );

    m.insert(
        "cmd.serve.url_info".into(),
        "ข้อมูล:       {}  (คืออะไร + ตัวอย่าง curl/wget/ntc)".into(),
    );

    m.insert("cmd.serve.invalid_port".into(), "พอร์ตไม่ถูกต้อง".into());

    m.insert("cmd.serve.missing_bind".into(), "ไม่พบ bind".into());

    m.insert("cmd.serve.missing_dir".into(), "ไม่พบไดเรกทอรี".into());

    m.insert("cmd.serve.missing_port".into(), "ไม่พบพอร์ต".into());

    m.insert("cmd.serve.options_title".into(), "ตัวเลือก:".into());

    m.insert("cmd.serve.stopped".into(), "หยุดเซิร์ฟเวอร์แล้ว.".into());

    m.insert("cmd.serve.unknown_option".into(), "ไม่รู้จัก: {}".into());

    m.insert("cmd.serve.usage_title".into(), "การใช้งาน:".into());

    m.insert(
        "cmd.serve.cloudflared_starting".into(),
        "กำลังเริ่มอุโมงค์ cloudflared (PID {})".into(),
    );

    m.insert(
        "cmd.serve.cloudflared_missing".into(),
        "ไม่พบ cloudflared: {}. ติดตั้ง: {}".into(),
    );

    m.insert(
        "cmd.serve.chess_soon".into(),
        "`serve chess` กำลังมา (หลายผู้เล่นออนไลน์)".into(),
    );

    m.insert(
        "cmd.serve.services_title".into(),
        "Serve — เลือกบริการ".into(),
    );

    m.insert(
        "cmd.serve.services_usage".into(),
        "serve <บริการ> [ตัวเลือก] (`serve` เปล่าๆ ไม่รันอะไร)".into(),
    );

    m.insert(
        "cmd.serve.services_help_usage".into(),
        "serve <บริการ> help  แสดงแฟล็กและตัวอย่างทั้งหมดของบริการนั้น".into(),
    );

    m.insert("cmd.serve.services_header".into(), "บริการ:".into());

    m.insert(
        "cmd.serve.services_row_files".into(),
        "  files         เว็บ file-drive (อัปโหลด/ดาวน์โหลดในเบราว์เซอร์)".into(),
    );

    m.insert(
        "cmd.serve.services_row_http".into(),
        "  http-server   เซิร์ฟเวอร์ไฟล์สถิตของไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "cmd.serve.services_row_chess".into(),
        "  chess         หมากรุก 2 คน hotseat ในเบราว์เซอร์".into(),
    );

    m.insert(
        "cmd.serve.services_row_git".into(),
        "  git           Git GUI: สถานะ, diff, stage, commit, branch, tag, stash, push/pull".into(),
    );

    m.insert(
        "cmd.serve.services_row_arc".into(),
        "  arc           Archive GUI: สร้าง, ดู/แตกไฟล์บีบอัด".into(),
    );

    m.insert(
        "cmd.serve.services_row_theme".into(),
        "  theme         Theme GUI: แก้ไข ดูตัวอย่าง บันทึก และใช้งานธีม".into(),
    );

    m.insert(
        "cmd.serve.services_row_config".into(),
        "  config        ดู/ตั้งค่าเริ่มต้นรายบริการ (พอร์ต, bind)".into(),
    );

    m.insert(
        "cmd.serve.services_example_files".into(),
        "  serve files --port 9000".into(),
    );

    m.insert(
        "cmd.serve.services_example_http".into(),
        "  serve http-server ./dist".into(),
    );

    m.insert(
        "cmd.serve.services_example_network".into(),
        "  serve network".into(),
    );

    m.insert(
        "cmd.serve.services_example_calmath".into(),
        "  serve calmath".into(),
    );

    m.insert(
        "cmd.serve.services_example_ndb".into(),
        "  serve ndb --write".into(),
    );

    m.insert(
        "cmd.serve.http_title".into(),
        "เซิร์ฟเวอร์ไฟล์สถิต HTTP (ไดเรกทอรีปัจจุบัน)".into(),
    );

    m.insert(
        "cmd.serve.http_usage".into(),
        "serve http-server [dir] [--port 8000] [options]".into(),
    );

    m.insert(
        "cmd.serve.example_http_default".into(),
        "  serve http-server            เสิร์ฟ CWD บนพอร์ตเริ่มต้นของ http-server".into(),
    );

    m.insert(
        "cmd.serve.example_http_dir".into(),
        "  serve http-server ./dist --port 8001   เสิร์ฟ ./dist พอร์ต 8001".into(),
    );

    m.insert(
        "cmd.serve.example_http_auth".into(),
        "  serve http-server --auth admin:secret  ต้องล็อกอิน".into(),
    );

    m.insert(
        "cmd.serve.help_auth_http".into(),
        "  --auth <user:pass>     ทุกเส้นทางต้องล็อกอิน (เช่น --auth admin:secret)".into(),
    );

    m.insert("cmd.serve.http_serving".into(), "กำลังเสิร์ฟ".into());

    m.insert("cmd.serve.http_no_dir".into(), "ไม่พบไดเรกทอรี '{}'".into());

    m.insert(
        "cmd.serve.current_defaults".into(),
        "ค่าเริ่มต้นที่ตั้งไว้ (serve config): พอร์ต {} bind {}".into(),
    );

    m.insert(
        "cmd.serve.chess_no_auth".into(),
        "`serve chess` ไม่รับ --auth (hotseat ไม่ต้องล็อกอิน)".into(),
    );

    m.insert("cmd.serve.chess_serving".into(), "เซิร์ฟเวอร์หมากรุกที่".into());

    m.insert(
        "cmd.serve.chess_title".into(),
        "หมากรุก (2 คน hotseat)".into(),
    );

    m.insert(
        "cmd.serve.chess_usage".into(),
        "serve chess [--port 8000] [options]".into(),
    );

    m.insert(
        "cmd.serve.example_chess_default".into(),
        "  serve chess              หมากรุกบนพอร์ตเริ่มต้นของ chess".into(),
    );

    m.insert(
        "cmd.serve.example_chess_port".into(),
        "  serve chess --port 9000  หมากรุกพอร์ต 9000".into(),
    );

    m.insert(
        "cmd.serve.help_online".into(),
        "  --online              เปิดล็อบบี้และห้องออนไลน์ (ผู้เยี่ยมชม, จับคู่เร็ว, ห้องโค้ช)".into(),
    );

    m.insert(
        "cmd.serve.example_chess_online".into(),
        "  serve chess --online -b 0.0.0.0 --share  หมากรุกออนไลน์ผ่าน LAN พร้อม QR".into(),
    );

    m.insert(
        "cmd.serve.git_serving".into(),
        "เซิร์ฟเวอร์ Git ทำงานที่ {} ({})".into(),
    );

    m.insert(
        "cmd.serve.git_title".into(),
        "Git (อินเทอร์เฟซเบราว์เซอร์)".into(),
    );

    m.insert(
        "cmd.serve.git_usage".into(),
        "serve git [ไดเรกทอรี] [--port 8000] [--bind ที่อยู่]".into(),
    );

    m.insert(
        "cmd.serve.git_help_port".into(),
        "  --port, -p <พอร์ต>    พอร์ตที่รับฟัง (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.git_help_bind".into(),
        "  --bind, -b <ที่อยู่>  ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.git_example".into(),
        "  serve git --port 9000  ให้บริการคลังปัจจุบันที่พอร์ต 9000".into(),
    );

    m.insert("cmd.serve.git_no_repo".into(), "ไม่ใช่คลัง Git: {}".into());

    m.insert(
        "cmd.serve.git_no_git".into(),
        "ไม่พบ git หรือไม่อยู่ใน PATH".into(),
    );

    m.insert(
        "cmd.serve.git_local_warning".into(),
        "ผูกกับ loopback: อุปกรณ์ใน LAN เข้าถึงไม่ได้ (ใช้ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.arc_serving".into(),
        "เซิร์ฟเวอร์ไฟล์บีบอัดทำงานที่ {} ({})".into(),
    );

    m.insert(
        "cmd.serve.arc_title".into(),
        "ไฟล์บีบอัด (อินเทอร์เฟซเบราว์เซอร์)".into(),
    );

    m.insert(
        "cmd.serve.arc_usage".into(),
        "serve arc [ไดเรกทอรี] [--port 8000] [--bind ที่อยู่]".into(),
    );

    m.insert(
        "cmd.serve.arc_help_port".into(),
        "  --port, -p <พอร์ต>    พอร์ตที่รับฟัง (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.arc_help_bind".into(),
        "  --bind, -b <ที่อยู่>  ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.arc_example".into(),
        "  serve arc --port 9000  ให้บริการไดเรกทอรีปัจจุบันที่พอร์ต 9000".into(),
    );

    m.insert("cmd.serve.arc_no_dir".into(), "ไม่พบไดเรกทอรี '{}'".into());

    m.insert(
        "cmd.serve.arc_local_warning".into(),
        "ผูกกับ loopback: อุปกรณ์ใน LAN เข้าถึงไม่ได้ (ใช้ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.theme_title".into(),
        "ธีม (อินเทอร์เฟซเบราว์เซอร์)".into(),
    );

    m.insert(
        "cmd.serve.theme_usage".into(),
        "serve theme [--port 8000] [--bind ที่อยู่]".into(),
    );

    m.insert(
        "cmd.serve.theme_help_port".into(),
        "  --port, -p <พอร์ต>    พอร์ตที่รับฟัง (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.theme_help_bind".into(),
        "  --bind, -b <ที่อยู่>  ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.theme_example".into(),
        "  serve theme --port 9000  แก้ไขธีมที่พอร์ต 9000".into(),
    );

    m.insert(
        "cmd.serve.theme_serving".into(),
        "เซิร์ฟเวอร์ธีมที่ {} ({})".into(),
    );

    m.insert(
        "cmd.serve.theme_local_warning".into(),
        "ผูกกับ loopback: อุปกรณ์ใน LAN เข้าถึงไม่ได้ (ใช้ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.services_row_ndb".into(),
        "  ndb           เรียกดู SQLite: เลือกฐานข้อมูลในโฟลเดอร์, ดูโครงสร้าง, เลือกใช้ --write".into(),
    );

    m.insert("cmd.serve.ndb_title".into(), "เบราว์เซอร์ฐานข้อมูล".into());

    m.insert(
        "cmd.serve.ndb_usage".into(),
        "serve ndb [--port 8000] [--bind ที่อยู่] [--auth user:pass] [--write]".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_port".into(),
        "  --port, -p <พอร์ต>    พอร์ตที่รับฟัง (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_bind".into(),
        "  --bind, -b <ที่อยู่>  ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.ndb_help_write".into(),
        "  --write              อนุญาต INSERT/UPDATE/DELETE/REPLACE; จะสร้างสำเนา <ชื่อ>.bak.<เวลา> ก่อนการเขียนครั้งแรก".into(),
    );

    m.insert(
        "cmd.serve.ndb_serving".into(),
        "ให้บริการฐานข้อมูลใน {} ที่ {}".into(),
    );

    m.insert(
        "cmd.serve.ndb_write_on".into(),
        "เปิดการเขียนแล้ว: ทีละหนึ่งคำสั่ง INSERT, UPDATE, DELETE หรือ REPLACE; สำเนา <ชื่อ>.bak.<เวลา> จะอยู่ข้างฐานข้อมูลก่อนการเขียนครั้งแรก".into(),
    );

    m.insert(
        "cmd.serve.ndb_readonly".into(),
        "อ่านเท่านั้น: อนุญาต SELECT, PRAGMA, EXPLAIN, WITH, VALUES และ TABLE; ใช้ --write เพื่อเปิดการเขียนระดับแถว".into(),
    );

    m.insert(
        "cmd.serve.ndb_local_warning".into(),
        "เฉพาะ loopback: อุปกรณ์ใน LAN เข้าถึงไม่ได้ (ใช้ --bind 0.0.0.0 พร้อม --auth เพื่อแชร์)".into(),
    );

    m.insert(
        "cmd.serve.ndb_no_db".into(),
        "ไม่พบฐานข้อมูล SQLite ที่อ่านได้ใน {} - คัดลอกไฟล์ .db, .sqlite หรือ .sqlite3 ไปไว้ที่นั่น".into(),
    );

    m.insert(
        "cmd.serve.ndb_flags_only".into(),
        "'{}' ไม่ใช่ตัวเลือก: `serve ndb` รับเฉพาะแฟล็ก - โปรดเลือกฐานข้อมูลในหน้าเว็บ".into(),
    );

    m.insert(
        "cmd.serve.ndb_requires_auth".into(),
        "ปฏิเสธการเปิดฐานข้อมูลบน {} โดยไม่มี --auth <user:pass>".into(),
    );

    m.insert(
        "cmd.serve.ndb_example".into(),
        "  serve ndb --port 9000  แสดงฐานข้อมูลในโฟลเดอร์นี้ที่พอร์ต 9000".into(),
    );

    m.insert(
        "cmd.serve.services_row_fake".into(),
        "  fake          UI ข้อมูลจำลอง: เลือกชนิดหรือกลุ่ม แล้วดูตัวอย่างแถว".into(),
    );

    m.insert(
        "cmd.serve.services_row_config".into(),
        "  config        UI การตั้งค่า: แก้ทุกค่าและค่าเริ่มต้นของ serve ในเบราว์เซอร์".into(),
    );

    m.insert(
        "cmd.serve.services_example_fake".into(),
        "  serve fake --port 9000".into(),
    );

    m.insert(
        "cmd.serve.fake_title".into(),
        "ข้อมูลจำลอง (เบราว์เซอร์)".into(),
    );

    m.insert(
        "cmd.serve.fake_usage".into(),
        "serve fake [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.fake_help_port".into(),
        "  --port, -p <port>     พอร์ตที่ฟัง (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.fake_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ผูก (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.fake_example".into(),
        "  serve fake --port 9000  เปิด UI ข้อมูลจำลองที่พอร์ต 9000".into(),
    );

    m.insert(
        "cmd.serve.fake_serving".into(),
        "เซิร์ฟเวอร์ข้อมูลจำลองที่ {}".into(),
    );

    m.insert(
        "cmd.serve.fake_local_warning".into(),
        "ผูกกับ loopback: อุปกรณ์ใน LAN เข้าถึงไม่ได้ (ใช้ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.config_title".into(),
        "การตั้งค่า NTC (เบราว์เซอร์)".into(),
    );

    m.insert(
        "cmd.serve.config_usage".into(),
        "serve config [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.config_help_port".into(),
        "  --port, -p <port>     พอร์ตที่ฟัง (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.config_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ผูก (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.config_example".into(),
        "  serve config --port 9000  เปิด UI การตั้งค่าที่พอร์ต 9000".into(),
    );

    m.insert(
        "cmd.serve.config_serving".into(),
        "เซิร์ฟเวอร์การตั้งค่าที่ {}".into(),
    );

    m.insert(
        "cmd.serve.config_local_warning".into(),
        "ผูกกับ loopback: อุปกรณ์ใน LAN เข้าถึงไม่ได้ (ใช้ --bind 0.0.0.0)".into(),
    );

    m.insert(
        "cmd.serve.services_row_backup".into(),
        "  backup        UI สำรองข้อมูล: สร้าง, diff, กู้คืน, ย้อนกลับ, ล้างของโฟลเดอร์นี้".into(),
    );

    m.insert(
        "cmd.serve.services_example_backup".into(),
        "  serve backup --port 9000".into(),
    );

    m.insert(
        "cmd.serve.backup_title".into(),
        "สำรองข้อมูล (เบราว์เซอร์)".into(),
    );

    m.insert(
        "cmd.serve.backup_usage".into(),
        "serve backup [path] [--port 8000] [--bind addr]".into(),
    );

    m.insert(
        "cmd.serve.backup_help_port".into(),
        "  --port, -p <port>     พอร์ตที่ฟัง (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.backup_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ผูก (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.backup_example".into(),
        "  serve backup --port 9000  จัดการสำรองข้อมูลของโฟลเดอร์นี้ที่พอร์ต 9000".into(),
    );

    m.insert(
        "cmd.serve.backup_serving".into(),
        "เซิร์ฟเวอร์สำรองข้อมูลที่ {} ({})".into(),
    );

    m.insert(
        "cmd.serve.backup_local_warning".into(),
        "ผูกกับ loopback: อุปกรณ์ใน LAN เข้าถึงไม่ได้ (ใช้ --bind 0.0.0.0)".into(),
    );

    m.insert("cmd.serve.backup_no_dir".into(), "ไม่พบโฟลเดอร์: {}".into());

    m.insert(
        "cmd.serve.services_row_mdview".into(),
        "  mdview        โปรแกรมแก้ไข Markdown พร้อมตัวอย่างสด (เขียนไฟล์ .md)".into(),
    );

    m.insert(
        "cmd.serve.mdview_title".into(),
        "โปรแกรมแก้ไข Markdown (เบราว์เซอร์)".into(),
    );

    m.insert(
        "cmd.serve.mdview_usage".into(),
        "serve mdview [โฟลเดอร์] [--port 8000] [--bind ที่อยู่]".into(),
    );

    m.insert(
        "cmd.serve.mdview_help_port".into(),
        "  --port, -p <พอร์ต>     พอร์ตที่รับฟัง (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.mdview_help_bind".into(),
        "  --bind, -b <ที่อยู่>     ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );

    m.insert(
        "cmd.serve.mdview_example".into(),
        "  serve mdview docs --port 9000  แก้ไข markdown ใน docs/ ที่พอร์ต 9000".into(),
    );

    m.insert(
        "cmd.serve.mdview_serving".into(),
        "โปรแกรมแก้ไข Markdown สำหรับ {} ที่ {}".into(),
    );

    m.insert("cmd.serve.mdview_no_dir".into(), "ไม่ใช่โฟลเดอร์: {}".into());

    m.insert(
        "cmd.serve.mdview_local_warning".into(),
        "ผูกกับ loopback: เฉพาะเครื่องนี้เท่านั้นที่แก้ไขไฟล์ได้ (ใช้ --bind 0.0.0.0 เพื่อแชร์)".into(),
    );

    m.insert(
        "cmd.serve.services_row_ral".into(),
        "  ral           Alias studio: list aliases, inspect hints, preview expansions".into(),
    );

    m.insert(
        "cmd.serve.services_row_ran".into(),
        "  ran           Task dashboard: inspect NTCRANFILE targets, deps and dry-run plans".into(),
    );

    m.insert(
        "cmd.serve.ral_title".into(),
        "Run aliases (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.ral_usage".into(),
        "serve ral [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.ral_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.ral_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.ral_example".into(),
        "  serve ral --port 9000  Open the alias inspector on port 9000".into(),
    );
    m.insert(
        "cmd.serve.ral_serving".into(),
        "Alias inspector on {}".into(),
    );
    m.insert(
        "cmd.serve.ral_local_warning".into(),
        "Bound to loopback: only this machine can inspect aliases (use --bind 0.0.0.0 to share)"
            .into(),
    );
    m.insert(
        "cmd.serve.ral_read_only_warning".into(),
        "Non-loopback bind: edits are disabled; restart on 127.0.0.1 to change aliases".into(),
    );

    m.insert(
        "cmd.serve.ran_title".into(),
        "Task dashboard (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.ran_usage".into(),
        "serve ran [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.ran_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.ran_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.ran_help_allow_run".into(),
        "  --allow-run, -r       Enable running targets from the dashboard (loopback only)".into(),
    );
    m.insert(
        "cmd.serve.ran_example".into(),
        "  serve ran --port 9000  Open the task dashboard on port 9000".into(),
    );
    m.insert(
        "cmd.serve.ran_example_run".into(),
        "  serve ran --allow-run  Open the dashboard with target execution enabled".into(),
    );
    m.insert(
        "cmd.serve.ran_run_enabled".into(),
        "Target execution is enabled (loopback only); runs are unauthenticated — keep the tab private"
            .into(),
    );
    m.insert(
        "cmd.serve.ran_run_loopback".into(),
        "--allow-run requires a loopback bind (127.0.0.1, localhost or ::1)".into(),
    );
    m.insert(
        "cmd.serve.ran_serving".into(),
        "Task dashboard on {}".into(),
    );
    m.insert(
        "cmd.serve.ran_local_warning".into(),
        "Bound to loopback: only this machine can inspect the ranfile (use --bind 0.0.0.0 to share)".into(),
    );

    m.insert(
        "cmd.serve.services_row_mycom".into(),
        "  mycom         Machine dashboard: CPU, memory, disks, processes, spec and env".into(),
    );

    m.insert(
        "cmd.serve.mycom_title".into(),
        "Machine dashboard (browser UI)".into(),
    );
    m.insert(
        "cmd.serve.mycom_usage".into(),
        "serve mycom [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_port".into(),
        "  --port, -p <port>     Port to listen on (default: {})".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_bind".into(),
        "  --bind, -b <addr>     Bind address (default: {})".into(),
    );
    m.insert(
        "cmd.serve.mycom_example".into(),
        "  serve mycom --port 9000  Open the machine dashboard on port 9000".into(),
    );
    m.insert(
        "cmd.serve.mycom_serving".into(),
        "Machine dashboard on {}".into(),
    );
    m.insert(
        "cmd.serve.mycom_local_warning".into(),
        "Bound to a non-loopback address: anyone who can reach it sees this machine's processes and environment".into(),
    );

    m.insert(
        "cmd.serve.mycom_help_all".into(),
        "  --all                 ตรวจสอบฮาร์ดแวร์ GPU และ Wi-Fi เพิ่มด้วย".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_allow_edit".into(),
        "  --allow-edit, -e      เปิดใช้ตัวแก้ไข PATH และรายการเริ่มต้น".into(),
    );
    m.insert(
        "cmd.serve.mycom_edit_disabled".into(),
        "ปิดการแก้ไข: เริ่มแดชบอร์ดใหม่ด้วย --allow-edit".into(),
    );
    m.insert(
        "cmd.serve.mycom_edit_needs_admin".into(),
        "การแก้ไข PATH ต้องใช้สิทธิ์ผู้ดูแลระบบ (administrator หรือ root)".into(),
    );
    m.insert(
        "cmd.serve.mycom_bad_level".into(),
        "ระดับ PATH ไม่รู้จัก: {}".into(),
    );
    m.insert(
        "cmd.serve.mycom_unknown_action".into(),
        "การกระทำไม่รู้จัก: {}".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_entry_required".into(),
        "ต้องระบุโฟลเดอร์".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_entry_invalid".into(),
        "โฟลเดอร์ยาวเกินไปหรือมีอักขระขึ้นบรรทัดใหม่".into(),
    );
    m.insert(
        "cmd.serve.mycom_path_index_required".into(),
        "ต้องระบุตำแหน่งของพาธ".into(),
    );
    m.insert(
        "cmd.serve.mycom_startup_name_required".into(),
        "ต้องระบุชื่อรายการเริ่มต้น (สูงสุด 128 ตัวอักษร)".into(),
    );
    m.insert(
        "cmd.serve.mycom_startup_command_invalid".into(),
        "คำสั่งเริ่มต้นยาวเกินไปหรือมีอักขระขึ้นบรรทัดใหม่".into(),
    );

    m.insert(
        "cmd.serve.services_row_calmath".into(),
        "  calmath       Calculator: math, encode, decode and convert".into(),
    );
    m.insert(
        "cmd.serve.calmath_title".into(),
        "เครื่องคิดเลข (หน้าเว็บ)".into(),
    );
    m.insert(
        "cmd.serve.calmath_usage".into(),
        "serve calmath [--port 8000] [--bind addr]".into(),
    );
    m.insert(
        "cmd.serve.calmath_help_port".into(),
        "  --port, -p <port>     พอร์ตที่จะใช้ (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.calmath_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ที่จะผูก (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.calmath_example".into(),
        "  serve calmath --port 9000  เปิดเครื่องคิดเลขที่พอร์ต 9000".into(),
    );
    m.insert(
        "cmd.serve.calmath_serving".into(),
        "เครื่องคิดเลขทำงานที่ {}".into(),
    );
    m.insert(
        "cmd.serve.calmath_empty_expression".into(),
        "ต้องระบุนิพจน์".into(),
    );
    m.insert(
        "cmd.serve.calmath_expression_too_long".into(),
        "นิพจน์ยาวเกินไป (สูงสุด {} ตัวอักษร)".into(),
    );
    m.insert(
        "cmd.serve.calmath_unknown_mode".into(),
        "โหมดไม่รู้จัก: {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_igcare".into(),
        "  igcare        รายการ ignore/care: ที่เก็บส่วนกลางและในโปรเจกต์ แก้ไขได้ในเบราว์เซอร์".into(),
    );
    m.insert(
        "cmd.serve.igcare_title".into(),
        "รายการ ignore/care (หน้าเว็บ)".into(),
    );
    m.insert(
        "cmd.serve.igcare_usage".into(),
        "serve igcare [--port 8000] [--bind addr] [--allow-edit]".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_port".into(),
        "  --port, -p <port>     พอร์ตที่จะฟัง (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.igcare_help_allow_edit".into(),
        "  --allow-edit, -e      อนุญาตให้เพิ่มและลบรายการ (เฉพาะ loopback)".into(),
    );
    m.insert(
        "cmd.serve.igcare_example".into(),
        "  serve igcare --allow-edit  เปิดแดชบอร์ดพร้อมตัวแก้ไขรายการ".into(),
    );
    m.insert(
        "cmd.serve.igcare_serving".into(),
        "แดชบอร์ด ignore/care ที่ {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_loopback_warning".into(),
        "--allow-edit ต้องผูกกับ loopback: ที่อยู่นี้จะแก้ไขรายการไม่ได้".into(),
    );
    m.insert(
        "cmd.serve.igcare_edit_disabled".into(),
        "ปิดการแก้ไขอยู่: เริ่มแดชบอร์ดใหม่ด้วย --allow-edit บน loopback".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_store".into(),
        "ที่เก็บไม่รู้จัก: {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_list".into(),
        "รายการไม่รู้จัก: {}".into(),
    );
    m.insert(
        "cmd.serve.igcare_unknown_action".into(),
        "คำสั่งไม่รู้จัก: {}".into(),
    );
    m.insert("cmd.serve.igcare_value_required".into(), "ต้องใส่ค่า".into());
    m.insert(
        "cmd.serve.igcare_value_invalid".into(),
        "ค่ายาวเกินไป (สูงสุด {} ตัวอักษร) หรือมีขึ้นบรรทัดใหม่".into(),
    );
    m.insert(
        "cmd.serve.igcare_no_local_config".into(),
        "โฟลเดอร์นี้ไม่มี ntconfig.toml: รัน `local init` เพื่อสร้างที่เก็บในโปรเจกต์".into(),
    );
    m.insert("cmd.serve.igcare_import_empty".into(), "ไฟล์ว่างเปล่า".into());
    m.insert(
        "cmd.serve.igcare_import_too_large".into(),
        "ไฟล์ใหญ่เกินไป (สูงสุด {} KiB)".into(),
    );
    m.insert(
        "cmd.serve.igcare_import_failed".into(),
        "อ่านไฟล์ .ntc.igcare ไม่ได้: {}".into(),
    );
    m.insert(
        "cmd.serve.services_row_deadlock".into(),
        "  deadlock      ตู้รหัสผ่านแบบเข้ารหัส ปลดล็อกด้วยรหัสหลัก".into(),
    );
    m.insert("cmd.serve.deadlock_title".into(), "ตู้รหัสผ่าน (หน้าเว็บ)".into());
    m.insert(
        "cmd.serve.deadlock_usage".into(),
        "serve deadlock [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.deadlock_help_port".into(),
        "  --port, -p <port>     พอร์ตที่จะฟัง (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.deadlock_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ที่ผูก; เฉพาะ loopback (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.deadlock_example".into(),
        "  serve deadlock  เปิดตู้รหัสผ่านและปลดล็อกด้วยรหัสหลัก".into(),
    );
    m.insert("cmd.serve.deadlock_serving".into(), "ตู้รหัสผ่านที่ {}".into());
    m.insert(
        "cmd.serve.deadlock_loopback_only".into(),
        "--bind ต้องเป็นที่อยู่ loopback (127.0.0.1, localhost หรือ ::1): API ของตู้เก็บความลับ".into(),
    );
    m.insert(
        "cmd.serve.deadlock_master_required".into(),
        "ต้องใส่รหัสหลัก".into(),
    );
    m.insert(
        "cmd.serve.deadlock_wrong_master".into(),
        "รหัสหลักไม่ถูกต้อง".into(),
    );
    m.insert(
        "cmd.serve.deadlock_no_vault".into(),
        "ยังไม่มีตู้: รัน `deadlock` ในเทอร์มินัลหนึ่งครั้งเพื่อสร้าง".into(),
    );
    m.insert(
        "cmd.serve.deadlock_vault_error".into(),
        "อ่านตู้ไม่ได้: {}".into(),
    );
    m.insert(
        "cmd.serve.deadlock_name_required".into(),
        "ต้องใส่ชื่อ pass-env".into(),
    );
    m.insert(
        "cmd.serve.deadlock_name_invalid".into(),
        "ชื่อใช้ได้เฉพาะตัวอักษร ตัวเลข `_` `-` และ `.` (สูงสุด 64 ตัวอักษร)".into(),
    );
    m.insert(
        "cmd.serve.deadlock_password_required".into(),
        "ต้องใส่รหัสผ่าน".into(),
    );
    m.insert(
        "cmd.serve.deadlock_password_invalid".into(),
        "รหัสผ่านยาวเกินไป (สูงสุด {} ตัวอักษร) หรือมีขึ้นบรรทัดใหม่".into(),
    );
    m.insert(
        "cmd.serve.deadlock_secret_missing".into(),
        "ไม่มีความลับชื่อ {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_tutorial".into(),
        "  tutorial      บทเรียนแบบแนะนำ: อ่านเป้าหมาย คำใบ้ และคำสั่งได้ที่นี่".into(),
    );
    m.insert("cmd.serve.tutorial_title".into(), "บทเรียน (หน้าเว็บ)".into());
    m.insert(
        "cmd.serve.tutorial_usage".into(),
        "serve tutorial [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.tutorial_help_port".into(),
        "  --port, -p <port>     พอร์ตที่ใช้ฟัง (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.tutorial_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.tutorial_example".into(),
        "  serve tutorial  อ่านบทเรียนที่นี่ แล้วรัน `tutorial <lesson>` เพื่อฝึก".into(),
    );
    m.insert("cmd.serve.tutorial_serving".into(), "บทเรียนที่ {}".into());
    m.insert(
        "cmd.serve.tutorial_workspace_error".into(),
        "เตรียมพื้นที่ทำงานของบทเรียนไม่สำเร็จ: {}".into(),
    );

    m.insert(
        "cmd.serve.services_row_network".into(),
        "  network       HTTP, DNS, สแกนพอร์ตและเว็บ, ping/trace, ถ่ายโอน, อีเมล, เครื่องมือภายนอก".into(),
    );
    m.insert(
        "cmd.serve.network_title".into(),
        "แท่นทดลองเครือข่าย (หน้าเว็บ)".into(),
    );
    m.insert(
        "cmd.serve.network_usage".into(),
        "serve network [--port 8000] [--bind 127.0.0.1]".into(),
    );
    m.insert(
        "cmd.serve.network_help_port".into(),
        "  --port, -p <port>     พอร์ตที่ใช้ฟัง (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.network_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.network_example".into(),
        "  serve network  สร้างคำขอ สแกน ตรวจสอบ ถ่ายโอน และส่งอีเมลจากเบราว์เซอร์".into(),
    );
    m.insert(
        "cmd.serve.network_serving".into(),
        "แท่นทดลองเครือข่ายที่ {}".into(),
    );
    m.insert(
        "cmd.serve.network_invalid_payload".into(),
        "เนื้อหาคำขอต้องเป็น JSON".into(),
    );
    m.insert(
        "cmd.serve.network_bad_method".into(),
        "ไม่รองรับเมธอด: {}".into(),
    );
    m.insert("cmd.serve.network_url_required".into(), "ต้องระบุ URL".into());
    m.insert(
        "cmd.serve.network_url_too_long".into(),
        "URL ยาวเกินไป (สูงสุด {} ไบต์)".into(),
    );
    m.insert(
        "cmd.serve.network_url_scheme".into(),
        "รองรับเฉพาะ URL แบบ http:// และ https://".into(),
    );
    m.insert(
        "cmd.serve.network_body_too_large".into(),
        "เนื้อหาคำขอใหญ่เกินไป (สูงสุด {} ไบต์)".into(),
    );
    m.insert(
        "cmd.serve.network_headers_invalid".into(),
        "เฮดเดอร์ต้องเป็นคู่ชื่อ/ค่าแบบธรรมดา (ไม่เกิน 100 รายการ รายการละ 8 KB และห้ามขึ้นบรรทัดใหม่)".into(),
    );
    m.insert(
        "cmd.serve.network_token_required".into(),
        "ต้องระบุโทเคน Bearer".into(),
    );
    m.insert(
        "cmd.serve.network_user_required".into(),
        "การยืนยันตัวตนแบบ Basic ต้องระบุชื่อผู้ใช้".into(),
    );
    m.insert(
        "cmd.serve.network_request_failed".into(),
        "คำขอล้มเหลว: {}".into(),
    );
    m.insert(
        "cmd.serve.network_host_required".into(),
        "ต้องระบุโฮสต์".into(),
    );
    m.insert(
        "cmd.serve.network_bad_record".into(),
        "ไม่รองรับชนิดเรกคอร์ด: {}".into(),
    );
    m.insert(
        "cmd.serve.network_bad_ports".into(),
        "ช่วงพอร์ตไม่ถูกต้อง: {}".into(),
    );
    m.insert(
        "cmd.serve.network_too_many_ports".into(),
        "พอร์ตมากเกินไปในการสแกนครั้งเดียว (สูงสุด {})".into(),
    );
    m.insert(
        "cmd.serve.network_resolve_failed".into(),
        "แก้ชื่อโฮสต์ไม่สำเร็จ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_local_only".into(),
        "เครื่องมือนี้ทำงานบนเครื่องนี้: เริ่มบริการบนที่อยู่ loopback ก่อน".into(),
    );
    m.insert(
        "cmd.serve.network_local_off".into(),
        "ผูกกับที่อยู่เครือข่าย: ปิดการตรวจสอบ เครื่องมือถ่ายโอน และเครื่องมือภายนอกแล้ว".into(),
    );
    m.insert(
        "cmd.serve.network_target_required".into(),
        "ต้องระบุเป้าหมาย".into(),
    );
    m.insert(
        "cmd.serve.network_bad_target".into(),
        "เป้าหมายไม่ถูกต้อง: {}".into(),
    );
    m.insert(
        "cmd.serve.network_path_required".into(),
        "ต้องระบุพาธปลายทาง".into(),
    );
    m.insert(
        "cmd.serve.network_path_is_dir".into(),
        "{} เป็นโฟลเดอร์: ระบุชื่อไฟล์".into(),
    );
    m.insert(
        "cmd.serve.network_file_required".into(),
        "เลือกไฟล์ที่จะอัปโหลด".into(),
    );
    m.insert(
        "cmd.serve.network_file_missing".into(),
        "ไม่พบไฟล์: {}".into(),
    );
    m.insert(
        "cmd.serve.network_write_failed".into(),
        "เขียน {} ไม่ได้: {}".into(),
    );
    m.insert(
        "cmd.serve.network_transfer_failed".into(),
        "การถ่ายโอนล้มเหลว: {}".into(),
    );
    m.insert(
        "cmd.serve.network_transfer_status".into(),
        "เซิร์ฟเวอร์ตอบ {} สำหรับ {}".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_server".into(),
        "ต้องระบุเซิร์ฟเวอร์ SMTP".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_user".into(),
        "ต้องระบุชื่อผู้ใช้ (ที่อยู่ผู้ส่ง)".into(),
    );
    m.insert(
        "cmd.serve.network_smtp_to".into(),
        "ต้องมีผู้รับอย่างน้อยหนึ่งคน".into(),
    );
    m.insert("cmd.serve.network_smtp_subject".into(), "ต้องระบุหัวข้อ".into());
    m.insert(
        "cmd.serve.network_smtp_failed".into(),
        "ส่งไม่สำเร็จ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_unknown".into(),
        "ไม่รู้จักเครื่องมือ: {}".into(),
    );
    m.insert(
        "cmd.serve.network_tool_args".into(),
        "อาร์กิวเมนต์มากเกินไป (สูงสุด {} ไบต์)".into(),
    );
    m.insert(
        "cmd.serve.network_tool_target".into(),
        "ระบุเป้าหมายหรืออาร์กิวเมนต์".into(),
    );
    m.insert(
        "cmd.serve.network_tool_missing".into(),
        "ไม่ได้ติดตั้ง {} บนเครื่องนี้".into(),
    );
    m.insert(
        "cmd.serve.network_tool_failed".into(),
        "เรียก {} ไม่ได้: {}".into(),
    );

    m.insert(
        "cmd.serve.tutorial_help_full".into(),
        "  --full                รันคำสั่งของแต่ละขั้นใน lab บนเบราว์เซอร์ (เฉพาะ loopback)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_example_full".into(),
        "  serve tutorial --full  ฝึกแต่ละขั้นได้ในหน้าเว็บเลย".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_on".into(),
        "เปิดโหมด lab แล้ว: หน้าเว็บจะรันคำสั่งของแต่ละขั้นในพื้นที่ทำงานของบทเรียน".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_loopback".into(),
        "--full รันคำสั่งบนเครื่องนี้ ที่อยู่ --bind จึงต้องเป็น loopback (127.0.0.1, localhost หรือ ::1)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_full_off".into(),
        "lab บนเบราว์เซอร์ปิดอยู่: เริ่มบริการใหม่ด้วย `serve tutorial --full`".into(),
    );
    m.insert(
        "cmd.serve.tutorial_unknown_lesson".into(),
        "ไม่พบบทเรียน: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_line_required".into(),
        "พิมพ์คำสั่งก่อน".into(),
    );
    m.insert(
        "cmd.serve.tutorial_line_too_long".into(),
        "บรรทัดยาวเกินไป (สูงสุด {} ตัวอักษร)".into(),
    );
    m.insert(
        "cmd.serve.tutorial_no_lesson".into(),
        "เปิดบทเรียนใน lab ก่อน".into(),
    );
    m.insert(
        "cmd.serve.tutorial_lesson_done".into(),
        "บทเรียนนี้เสร็จแล้ว".into(),
    );
    m.insert(
        "cmd.serve.tutorial_blocked".into(),
        "`{}` ใช้ไม่ได้ใน lab ของบทเรียน".into(),
    );
    m.insert(
        "cmd.serve.tutorial_terminal_only".into(),
        "`{}` ต้องใช้เทอร์มินัล: ให้รันใน ntc".into(),
    );
    m.insert(
        "cmd.serve.tutorial_timeout".into(),
        "หมดเวลา {} วินาที".into(),
    );
    m.insert("cmd.serve.tutorial_no_output".into(), "(ไม่มีผลลัพธ์)".into());
    m.insert(
        "cmd.serve.tutorial_reset_failed".into(),
        "รีเซ็ตไฟล์ของบทเรียนไม่สำเร็จ: {}".into(),
    );
    m.insert("cmd.serve.tutorial_no_dir".into(), "ไม่พบโฟลเดอร์: {}".into());
    m.insert(
        "cmd.serve.tutorial_outside".into(),
        "lab ต้องอยู่ภายในพื้นที่ทำงานของบทเรียน".into(),
    );
    m.insert("cmd.serve.tutorial_skipped".into(), "ข้ามไปหนึ่งขั้นแล้ว".into());
    m.insert(
        "cmd.serve.tutorial_shell_failed".into(),
        "เริ่มเชลล์ของห้องทดลองไม่ได้: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_gone".into(),
        "เชลล์ของห้องทดลองปิดแล้ว: เริ่มบทเรียนใหม่อีกครั้ง".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_gone_err".into(),
        "เชลล์ของห้องทดลองหยุดอ่านอินพุต: {}".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_confused".into(),
        "เชลล์ของห้องทดลองไม่พบบทเรียนแล้ว: เริ่มบทเรียนใหม่อีกครั้ง".into(),
    );
    m.insert(
        "cmd.serve.tutorial_shell_kept".into(),
        "`{}` จะปิดเชลล์ของห้องทดลอง: เปิดบทเรียนอื่นแทน".into(),
    );

    m.insert(
        "cmd.serve.help_title".into(),
        "เซิร์ฟเวอร์ไฟล์ HTTP".into(),
    );
    m.insert(
        "cmd.serve.mycom_example".into(),
        "  serve mycom --port 9000  เปิดแดชบอร์ดเครื่องที่พอร์ต 9000".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.mycom_help_port".into(),
        "  --port, -p <port>     พอร์ตที่รับฟัง (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.mycom_local_warning".into(),
        "ผูกกับที่อยู่ที่ไม่ใช่ loopback: ใครที่เข้าถึงได้จะเห็นโปรเซสและสภาพแวดล้อมของเครื่องนี้".into(),
    );
    m.insert("cmd.serve.mycom_serving".into(), "แดชบอร์ดเครื่องที่ {}".into());
    m.insert(
        "cmd.serve.mycom_title".into(),
        "แดชบอร์ดเครื่อง (UI ในเบราว์เซอร์)".into(),
    );
    m.insert(
        "cmd.serve.ral_example".into(),
        "  serve ral --port 9000  เปิดตัวตรวจสอบนามแฝงที่พอร์ต 9000".into(),
    );
    m.insert(
        "cmd.serve.ral_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.ral_help_port".into(),
        "  --port, -p <port>     พอร์ตที่รับฟัง (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.ral_local_warning".into(),
        "ผูกกับ loopback: เฉพาะเครื่องนี้ตรวจสอบนามแฝงได้ (ใช้ --bind 0.0.0.0 เพื่อแชร์)".into(),
    );
    m.insert(
        "cmd.serve.ral_read_only_warning".into(),
        "ผูกกับ non-loopback: ปิดการแก้ไข; เริ่มใหม่บน 127.0.0.1 เพื่อเปลี่ยนนามแฝง".into(),
    );
    m.insert(
        "cmd.serve.ral_serving".into(),
        "ตัวตรวจสอบนามแฝงที่ {}".into(),
    );
    m.insert(
        "cmd.serve.ral_title".into(),
        "นามแฝง run (UI ในเบราว์เซอร์)".into(),
    );
    m.insert(
        "cmd.serve.ran_example".into(),
        "  serve ran --port 9000  เปิดแดชบอร์ดงานที่พอร์ต 9000".into(),
    );
    m.insert(
        "cmd.serve.ran_example_run".into(),
        "  serve ran --allow-run  เปิดแดชบอร์ดพร้อมการรันเป้าหมาย".into(),
    );
    m.insert(
        "cmd.serve.ran_help_allow_run".into(),
        "  --allow-run, -r       เปิดให้รันเป้าหมายจากแดชบอร์ด (เฉพาะ loopback)".into(),
    );
    m.insert(
        "cmd.serve.ran_help_bind".into(),
        "  --bind, -b <addr>     ที่อยู่ที่ผูก (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.ran_help_port".into(),
        "  --port, -p <port>     พอร์ตที่รับฟัง (ค่าเริ่มต้น: {})".into(),
    );
    m.insert(
        "cmd.serve.ran_local_warning".into(),
        "ผูกกับ loopback: เฉพาะเครื่องนี้ตรวจสอบ ranfile ได้ (ใช้ --bind 0.0.0.0 เพื่อแชร์)".into(),
    );
    m.insert(
        "cmd.serve.ran_run_enabled".into(),
        "เปิดการรันเป้าหมายแล้ว (เฉพาะ loopback); การรันไม่มีการยืนยันตัวตน — เก็บแท็บไว้เป็นส่วนตัว".into(),
    );
    m.insert(
        "cmd.serve.ran_run_loopback".into(),
        "--allow-run ต้องผูกกับ loopback (127.0.0.1, localhost หรือ ::1)".into(),
    );
    m.insert("cmd.serve.ran_serving".into(), "แดชบอร์ดงานที่ {}".into());
    m.insert(
        "cmd.serve.ran_title".into(),
        "แดชบอร์ดงาน (UI ในเบราว์เซอร์)".into(),
    );
    m.insert(
        "cmd.serve.services_row_calmath".into(),
        "  calmath       เครื่องคิดเลข: คณิต เข้ารหัส ถอดรหัส และแปลงหน่วย".into(),
    );
    m.insert(
        "cmd.serve.services_row_mycom".into(),
        "  mycom         แดชบอร์ดเครื่อง: CPU, หน่วยความจำ, ดิสก์, โปรเซส, สเปก และ env".into(),
    );
    m.insert(
        "cmd.serve.services_row_ral".into(),
        "  ral           สตูดิโอนามแฝง: แสดงนามแฝง ดูคำแนะนำ ดูตัวอย่างการขยาย".into(),
    );
    m.insert(
        "cmd.serve.services_row_ran".into(),
        "  ran           แดชบอร์ดงาน: ดูเป้าหมาย NTCRANFILE, การพึ่งพา และแผน dry-run".into(),
    );
}
