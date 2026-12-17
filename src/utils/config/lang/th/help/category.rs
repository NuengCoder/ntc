use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.category.title".into(), "กลุ่มคำสั่ง".into());
    m.insert(
        "help.category.footer".into(),
        "พิมพ์ 'help <คำสั่ง>' เพื่อดูรายละเอียด, 'help --all' เพื่อดูทั้งหมด.".into(),
    );
    m.insert("help.category.network".into(), "เครือข่ายและเว็บ:".into());
    m.insert("help.category.navigation".into(), "นำทางและพาธ:".into());
    m.insert("help.category.files".into(), "ไฟล์และไดเรกทอรี:".into());
    m.insert("help.category.search".into(), "ค้นหาและสอบถาม:".into());
    m.insert("help.category.text".into(), "ข้อความและข้อมูล:".into());
    m.insert("help.category.project".into(), "โปรเจกต์และเครื่องมือพัฒนา:".into());
    m.insert("help.category.system".into(), "ระบบและการตั้งค่า:".into());
    m.insert("help.category.security".into(), "ความปลอดภัยและตู้เก็บรหัส:".into());
    m.insert("help.category.shell".into(), "เชลล์และความช่วยเหลือ:".into());
}
