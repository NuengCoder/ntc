use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.serve.title".into(), "SERVE คำสั่ง:".into());

    m.insert(
        "help.serve.service".into(),
        "serve <service> ## เลือกบริการ (`serve` เดี่ยวจะแสดงรายการ)".into(),
    );

    m.insert(
        "help.serve.service_help".into(),
        "serve <service> help ## แสดงแฟล็กและตัวอย่างทั้งหมดของบริการนั้น".into(),
    );

    m.insert(
        "help.serve.chess".into(),
        "serve chess [--online] ## หมากรุก hotseat/AI/โค้ช (--online: ล็อบบี้ + ห้อง)".into(),
    );

    m.insert(
        "help.serve.xo".into(),
        "serve xo [--online] ## XO ธีมอวกาศ: Simple/Complex/SComplex, บอท, ห้องออนไลน์ 2-4 คน".into(),
    );

    m.insert(
        "help.serve.git".into(),
        "serve git [โฟลเดอร์] ## Git GUI: สถานะ, diff, stage, commit, branch, tag, stash, push/pull"
            .into(),
    );

    m.insert(
        "help.serve.arc".into(),
        "serve arc [โฟลเดอร์] ## Archive GUI: สร้าง, ดู และแตกไฟล์บีบอัด".into(),
    );

    m.insert(
        "help.serve.ndb".into(),
        "serve ndb ## เรียกดู SQLite และฐานข้อมูล localhost: เลือกฐานข้อมูลในโฟลเดอร์นี้หรือ --connect ระยะไกล, ดูโครงสร้าง/ข้อมูล, แผนภาพ ER, เลือกใช้ --write".into(),
    );

    m.insert(
        "help.serve.theme".into(),
        "serve theme ## Theme GUI: แก้ไข ดูตัวอย่าง บันทึก และใช้งานธีม".into(),
    );

    m.insert(
        "help.serve.fake".into(),
        "serve fake ## UI ข้อมูลจำลอง: ชนิดหรือกลุ่มที่บันทึกไว้, ดูตัวอย่าง txt/json/csv/sql".into(),
    );

    m.insert(
        "help.serve.config".into(),
        "serve config ## UI การตั้งค่า: ค่าต่างๆ และค่าเริ่มต้นของ serve (CLI ยังอยู่ที่ config serve)".into(),
    );

    m.insert(
        "help.serve.backup".into(),
        "serve backup [path] ## UI สำรองข้อมูล: สร้าง, diff, กู้คืน, ย้อนกลับ, ล้างของโฟลเดอร์นี้".into(),
    );

    m.insert(
        "help.serve.ral".into(),
        "serve ral ## Inspect run aliases, hints and expansion previews (read-only)".into(),
    );

    m.insert(
        "help.serve.ran".into(),
        "serve ran ## Inspect NTCRANFILE targets, dependencies and dry-run plans".into(),
    );

    m.insert(
        "help.serve.files".into(),
        "serve files [--share] ## ไดรฟ์ไฟล์: อัป/ดาวน์โหลดในเบราว์เซอร์, --share แสดง LAN URL + QR"
            .into(),
    );

    m.insert(
        "help.serve.http_server".into(),
        "serve http-server [dir] ## เสิร์ฟโฟลเดอร์แบบ static (ค่าเริ่มต้น CWD)".into(),
    );

    m.insert(
        "help.serve.mdview".into(),
        "serve mdview [dir] ## ดู/แก้ไข Markdown แล้วบันทึกข้างไฟล์".into(),
    );

    m.insert(
        "help.serve.mycom".into(),
        "serve mycom [--all] ## กระบวนการ พอร์ต และแผงระบบ (--all: Wi-Fi + GPU)".into(),
    );

    m.insert(
        "help.serve.calmath".into(),
        "serve calmath ## เครื่องคิดเลขในเบราว์เซอร์: คณิต หน่วย และแฮช".into(),
    );

    m.insert(
        "help.serve.igcare".into(),
        "serve igcare ## แก้กฎ ignore/care พร้อมนำเข้า/ส่งออก JSON".into(),
    );

    m.insert(
        "help.serve.deadlock".into(),
        "serve deadlock ## คลังโน้ตเข้ารหัส (ปลดล็อกด้วยรหัสผ่าน)".into(),
    );

    m.insert(
        "help.serve.tutorial".into(),
        "serve tutorial ## แคตตาล็อกบทเรียนและห้องแล็บ".into(),
    );

    m.insert(
        "help.serve.network".into(),
        "serve network ## เวิร์กเบนช์คำขอ HTTP".into(),
    );

    m.insert(
        "help.serve.editor".into(),
        "serve editor [dir] ## เว็บเอดิเตอร์: ตัวสำรวจ nfe, แท็บ, เทอร์มินัล, Monaco และทุกโหมด"
            .into(),
    );

    m.insert(
        "help.serve.example1".into(),
        "serve files --share ## ไดรฟ์ไฟล์บนพอร์ตเริ่มต้น พร้อม QR ใน LAN".into(),
    );

    m.insert(
        "help.serve.example2".into(),
        "serve backup . ## เทียบและกู้คืนโฟลเดอร์นี้".into(),
    );

    m.insert(
        "help.serve.example3".into(),
        "serve git ## GUI ของ Git สำหรับรีโปนี้".into(),
    );

    m.insert(
        "help.serve.example4".into(),
        "serve config ## ตั้งค่าและพอร์ต/ไบน์ของแต่ละบริการ".into(),
    );

    m.insert(
        "help.serve.ral".into(),
        "serve ral ## ดูนามแฝง run, คำแนะนำ และตัวอย่างการขยาย (อ่านอย่างเดียว)".into(),
    );

    m.insert(
        "help.serve.ran".into(),
        "serve ran ## ดูเป้าหมาย NTCRANFILE, การพึ่งพา และแผน dry-run".into(),
    );
    m.insert("help.serve.nsheet".into(), "serve nsheet [ไดเรกทอรี] [--allow-write] ## เว็บสเปรดชีต: เปิด/สร้าง CSV/TSV/JSON/XLSX/XLS, แก้ไข/เรียง/กรอง/ส่งออก (แก้ไขต้องใช้ --allow-write)".into());
    m.insert("help.serve.ndoc".into(), "serve ndoc [ไดเรกทอรี] [--allow-write] ## เว็บตัวแก้ไขเอกสาร: เปิด/สร้าง DOCX/DOC/HTML/Markdown/TXT, จัดรูปแบบข้อความ, รายการ, ตาราง และรูปภาพ (แก้ไขต้องใช้ --allow-write)".into());
    m.insert("help.serve.nppt".into(), "serve nppt [ไดเรกทอรี] ## เว็บตัวดูงานนำเสนอ: เปิด PPTX พร้อมภาพย่อ ซูม และนำเสนอ (อ่านอย่างเดียว)".into());
    m.insert("help.serve.example5".into(), "serve http-server ./dist ## เซิร์ฟเวอร์ไฟล์แบบคงที่สำหรับ dist".into());
    m.insert("help.serve.example6".into(), "serve nsheet . --allow-write ## สเปรดชีตที่แก้ไขได้ UI".into());
    m.insert("help.serve.example7".into(), "serve ndoc . --allow-write ## โปรแกรมแก้ไขเอกสาร UI".into());
    m.insert("help.serve.example8".into(), "serve ndb --write ## เบราว์เซอร์ฐานข้อมูลพร้อมการเขียน".into());
    m.insert("help.serve.example9".into(), "serve editor . ## โปรแกรมแก้ไขเว็บสำหรับโฟลเดอร์นี้".into());
    m.insert("help.serve.example10".into(), "serve mdview docs ## โปรแกรมดูมาร์กดาวน์".into());
    m.insert("help.serve.example11".into(), "serve theme ## ดูตัวอย่างและแก้ไขธีม".into());
    m.insert("help.serve.example12".into(), "serve arc ## ตัวเรียกดูไฟล์เก็บถาวร".into());
    m.insert("help.serve.example13".into(), "serve nppt . ## ผู้ดูการนำเสนอ".into());
    m.insert("help.serve.example14".into(), "serve <service> help ## แฟล็กและตัวอย่างแบบเต็มสำหรับบริการเดียว".into());
}
