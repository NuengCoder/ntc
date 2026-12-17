use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.config.title".into(),
        "คำสั่งการกำหนดค่า (CONFIGURATION):".into(),
    );

    m.insert(
        "help.config.output".into(),
        "config output [path] ## แสดง/ตั้งค่าเส้นทางผลลัพธ์".into(),
    );

    m.insert(
        "help.config.depth".into(),
        "config depth [n] ## แสดง/ตั้งค่าความลึกสูงสุด (1-20)".into(),
    );

    m.insert(
        "help.config.linenumbers".into(),
        "config linenumbers ON|OFF ## แสดง/ตั้งค่าหมายเลขบรรทัด".into(),
    );

    m.insert(
        "help.config.color".into(),
        "config color ON|OFF ## แสดง/ตั้งค่าสีผลลัพธ์".into(),
    );

    m.insert(
        "help.config.threads".into(),
        "config threads [n] ## แสดง/ตั้งค่าจำนวนเธรด".into(),
    );

    m.insert(
        "help.config.history".into(),
        "config history [on|off|path] ## แสดง/ตั้งค่าประวัติ".into(),
    );

    m.insert(
        "help.config.autosuggest".into(),
        "config autosuggest ON|OFF ## แสดง/ตั้งค่าข้อความเลือน".into(),
    );

    m.insert(
        "help.config.idle".into(),
        "config idle ON|OFF ## แสดง/ตั้งค่าคำใบ้เมื่อหยุดพิมพ์".into(),
    );

    m.insert(
        "help.config.git".into(),
        "config git ON|OFF ## เปิด/ปิด git integration (prompt + สัญลักษณ์)".into(),
    );

    m.insert(
        "help.config.debug".into(),
        "config debug ON|OFF ## แสดงเวลาของแต่ละขั้นตอนการสร้าง tree ทาง stderr (หรือใช้ NTC_TREE_TIMING=1)".into(),
    );

    m.insert(
        "help.config.info".into(),
        "config info ON|OFF ## แสดง/ซ่อนข้อความ Executing, completed และ exit ระหว่างคำสั่ง".into(),
    );

    m.insert(
        "help.config.dir_view".into(),
        "config dir_view ON|OFF ## แสดง/ซ่อนแผนผังไดเรกทอรีใน shell".into(),
    );

    m.insert(
        "help.config.intro_view".into(),
        "config intro_view ON|OFF ## แสดง/ซ่อนโลโก้ตอนเริ่ม, ข้อมูล ntpkg และ watcher (alias: iv)".into(),
    );

    m.insert(
        "help.config.file_view".into(),
        "config file_view ON|OFF ## แสดงไฟล์ในแผนผังนำทางอัตโนมัติ (alias: fv)".into(),
    );

    m.insert(
        "help.config.auto_clear_screen".into(),
        "config auto_clear_screen ON|OFF ## ล้างหน้าจอเมื่อ cd/tp/tpb/gos (alias: acs)".into(),
    );

    m.insert(
        "help.config.todo".into(),
        "config todo format <txt|md|json|toml|yaml|html> ## ตั้งรูปแบบไฟล์ todo".into(),
    );

    m.insert(
        "help.config.snip_name".into(),
        "config snip_name [คำนำหน้า] ## คำนำหน้าชื่อภาพที่วาง (ค่าเริ่มต้น: image; เช่น ntcpng -> ntcpng_1.png)".into(),
    );

    m.insert(
        "help.config.size".into(),
        "config size all|file|dir ON|OFF ## คำนวณขนาดอัตโนมัติในแผนผังนำทาง; ใช้ --care (alias: s)"
            .into(),
    );

    m.insert(
        "help.config.watch".into(),
        "config watch ON|OFF ## เปิด/ปิดตัวเฝ้าดูไฟล์".into(),
    );

    m.insert(
        "help.config.watch_trigger".into(),
        "config watch trigger <a> ## เรียก alias อัตโนมัติเมื่อ watch ตรวจจับ".into(),
    );

    m.insert(
        "help.config.watch_trigger_off".into(),
        "config watch trigger off ## ปิดการทำงานอัตโนมัติ".into(),
    );

    m.insert(
        "help.config.watch_limit".into(),
        "config watch limit <n> ## จำนวนแถวที่แสดงในกล่อง watch".into(),
    );

    m.insert(
        "help.config.qsc".into(),
        "config qsc \"#c 0\" ## ตั้งค่าปุ่มลัด QSC".into(),
    );

    m.insert(
        "help.config.qsc_off".into(),
        "config qsc off ## ปิดการใช้งานปุ่มลัด QSC".into(),
    );

    m.insert(
        "help.config.lang".into(),
        "config lang [language] ## แสดง/ตั้งค่าภาษาอินเทอร์เฟซ".into(),
    );

    m.insert(
        "help.config.env".into(),
        "config env NAME value [-g|-l|-os|-osg] ## ตั้งตัวแปรสภาพแวดล้อม NTC (รองรับ NAME=value; ไม่ใส่ค่า: แสดงรายการ; ใส่ชื่อ: แสดงค่า)".into(),
    );

    m.insert(
        "help.config.env_os".into(),
        "  -g global | -l local | -os เซสชันนี้ | -osg บันทึกถาวรใน OS ## ค่าเริ่มต้น: local ถ้ามี ntconfig.toml ไม่เช่นนั้น global".into(),
    );

    m.insert(
        "help.config.rmenv".into(),
        "config rmenv NAME [-g|-l|-os|-osg|-all] ## ลบตัวแปรสภาพแวดล้อม NTC (-all: ทุกที่เก็บ + เซสชัน)"
            .into(),
    );

    m.insert(
        "help.config.serve".into(),
        "config serve [บริการ] [--port-default พอร์ต] [--bind-default ที่อยู่] ## ค่าเริ่มต้น serve รายบริการ (CLI; `serve config` คือ GUI ในเบราว์เซอร์)".into(),
    );

    m.insert(
        "help.config.update_check".into(),
        "config update_check ON|OFF ## แสดง/ซ่อนแจ้งเตือนเวอร์ชันใหม่รายวัน (alias: uc)".into(),
    );

    m.insert(
        "help.config.integration_shell".into(),
        "config integration_shell ON|OFF ## เติมชื่อเชลล์ที่ติดตั้ง (powershell บน Windows, bash บน Linux desktop, cmd, …), แฟล็กตัวเรียก และเปิดโหมด ntc ps บน Windows / ntc <distro> บน Linux (alias: is)".into(),
    );

    m.insert(
        "help.config.nfe".into(),
        "config nfe [layout half|wide|full] [thumb fill|16|24|32|48] [density auto|sextant|half] [hidden on|off] [sort name|size|date|type] ## ค่าเริ่มต้นของ nfe (alias: nf)".into(),
    );

    m.insert(
        "help.config.code_tools".into(),
        "config code_tools ON|OFF ## เติมเครื่องมือเขียนโปรแกรม/คอมไพเลอร์ที่ติดตั้ง (g++, python, java, cargo, …) และแฟล็ก (alias: ct)".into(),
    );

    m.insert(
        "help.config.example1".into(),
        "config output ~/Desktop ## ตั้งเส้นทางผลลัพธ์เป็น Desktop".into(),
    );

    m.insert(
        "help.config.example2".into(),
        "config depth 3 ## ตั้งความลึกสูงสุดเป็น 3".into(),
    );

    m.insert(
        "help.config.example3".into(),
        "config color ON ## เปิดการแสดงสี".into(),
    );

    m.insert(
        "help.config.example4".into(),
        "config threads 8 ## ตั้งจำนวนเธรดเป็น 8".into(),
    );
}
