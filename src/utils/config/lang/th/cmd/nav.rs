use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "cmd.godrive.unknown".into(),
        "ไม่พบไดรฟ์หรือเมานต์ชื่อ '{}'".into(),
    );

    m.insert(
        "cmd.nav.back.invalid_number".into(),
        "ตัวเลขไม่ถูกต้อง: {}. การใช้งาน: back [n]".into(),
    );

    m.insert(
        "cmd.nav.back.invalid_step".into(),
        "ไม่มีไดเรกทอรีหลักที่ขั้นตอน {} - ไม่มีที่ไปต่อ".into(),
    );

    m.insert("cmd.nav.cd.example1".into(), "ตัวอย่าง: cd C:\\Users".into());

    m.insert("cmd.nav.cd.example2".into(), "  cd subdir".into());

    m.insert(
        "cmd.nav.cd.example3".into(),
        "  cd to work # เทเลพอร์ตไปยังจุดบันทึก 'work'".into(),
    );

    m.insert("cmd.nav.cd.navigated".into(), "นำทางไปที่: {}".into());

    m.insert(
        "cmd.nav.cd.file_parent".into(),
        "'{}' เป็นไฟล์; กำลังไปยังไดเรกทอรี: {}".into(),
    );

    m.insert(
        "cmd.nav.cd.home_unavailable".into(),
        "ไม่สามารถกำหนดโฮมไดเรกทอรีได้ (ไม่ได้ตั้ง HOME / USERPROFILE)".into(),
    );

    m.insert(
        "cmd.nav.cd.tp_list".into(),
        "ใช้ 'tp list' เพื่อดูจุดบันทึกทั้งหมด.".into(),
    );

    m.insert(
        "cmd.nav.cd.tp_not_found".into(),
        "ไม่พบจุดเทเลพอร์ต: '{}'".into(),
    );

    m.insert(
        "cmd.nav.cd.usage1".into(),
        "การใช้งาน: cd <เส้นทางไดเรกทอรี|เส้นทางไฟล์>".into(),
    );

    m.insert(
        "cmd.nav.cd.usage2".into(),
        "  cd to <ชื่อ_tp> เทเลพอร์ตไปยังจุดบันทึก".into(),
    );

    m.insert(
        "cmd.nav.drive_windows_only".into(),
        "การนำทางไดรฟ์รองรับเฉพาะบน Windows.".into(),
    );

    m.insert("cmd.nav.fgo.cancel".into(), "0. ยกเลิก".into());

    m.insert("cmd.nav.fgo.cancelled".into(), "ยกเลิกแล้ว.".into());

    m.insert(
        "cmd.nav.fgo.example1".into(),
        "  fgo main.rs # ค้นหาแล้วเลือกไฟล์เพื่อไปยังไดเรกทอรีหลัก".into(),
    );

    m.insert(
        "cmd.nav.fgo.example2".into(),
        "  fgo main.rs -c # ค้นหาพาธที่ถูกละเว้นด้วย".into(),
    );

    m.insert("cmd.nav.fgo.found".into(), "พบ {} ไฟล์สำหรับ \"{}\":".into());

    m.insert(
        "cmd.nav.fgo.select".into(),
        "เลือกไฟล์เพื่อไปยังไดเรกทอรีหลัก: ".into(),
    );

    m.insert(
        "cmd.nav.fgo_usage".into(),
        "การใช้งาน: fgo <รูปแบบ> [-d <ความลึก>] [-c|--care] [--no-fuzzy|-no-fz]".into(),
    );

    m.insert("cmd.nav.gos.empty".into(), "(ไม่มีไดเรกทอรีย่อย)".into());

    m.insert("cmd.nav.gos.exit".into(), "exit".into());

    m.insert("cmd.nav.gos.staying".into(), "อยู่ที่นี่ต่อไป.".into());

    m.insert("cmd.nav.invalid_drive".into(), "หมายเลขไดรฟ์ไม่ถูกต้อง.".into());

    m.insert("cmd.nav.invalid_input".into(), "ข้อมูลนำเข้าไม่ถูกต้อง.".into());

    m.insert("cmd.nav.invalid_number".into(), "ตัวเลขไม่ถูกต้อง.".into());

    m.insert("cmd.nav.invalid_selection".into(), "การเลือกไม่ถูกต้อง.".into());

    m.insert("cmd.nav.where.config_file".into(), "ไฟล์การกำหนดค่า:".into());

    m.insert(
        "cmd.nav.where.config_missing".into(),
        "ไม่พบไฟล์การกำหนดค่า (จะสร้างขึ้นเมื่อบันทึกครั้งแรก)".into(),
    );

    m.insert("cmd.nav.where.config_size".into(), "ขนาดการกำหนดค่า:".into());

    m.insert("cmd.nav.where.current_dir".into(), "ไดเรกทอรีปัจจุบัน:".into());

    m.insert("cmd.nav.where.executable".into(), "ไฟล์ปฏิบัติการ:".into());

    m.insert("cmd.nav.where.not_found".into(), "ไม่พบ '{}' ใน PATH".into());

    m.insert(
        "cmd.nav.where.path_title".into(),
        "ตำแหน่งของ '{}' ใน PATH:".into(),
    );

    m.insert("cmd.nav.where.deadlock".into(), "Deadlock vault:".into());

    m.insert("cmd.nav.where.disabled".into(), "ปิดใช้งาน".into());

    m.insert(
        "cmd.nav.where.editor_config".into(),
        "ไฟล์กำหนดค่าเอดิเตอร์:".into(),
    );

    m.insert("cmd.nav.where.history".into(), "ประวัติ:".into());

    m.insert("cmd.nav.where.home".into(), "NTC home:".into());

    m.insert("cmd.nav.where.nssh".into(), "โปรไฟล์ SSH:".into());

    m.insert("cmd.nav.where.packages".into(), "แพ็กเกจ:".into());

    m.insert("cmd.nav.where.recovery".into(), "กู้คืนหลังแครช:".into());

    m.insert("cmd.nav.where.sessions".into(), "เซสชัน:".into());

    m.insert("cmd.nav.where.skills".into(), "สกิล:".into());

    m.insert("cmd.nav.where.themes".into(), "ธีม:".into());

    m.insert("cmd.nav.where.title".into(), "ข้อมูลตำแหน่งของ ntc".into());

    m.insert("cmd.nav.where.tutorial".into(), "บทเรียน:".into());

    m.insert("cmd.nav.where.deadlock".into(), "ตู้เซฟ Deadlock:".into());

    m.insert("cmd.nav.where.home".into(), "บ้าน NTC:".into());
}
