use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.qur.title".into(), "QUR คำสั่ง:".into());

    m.insert(
        "help.qur.usage".into(),
        "qur [glob] [-s \"pattern\"] [-rp \"new\"] [-dp] [-d <n>] [-x] [-z] [-h|-g|-w] ## ค้นหาไฟล์ (glob เริ่มต้น *.*) เลือกเนื้อหา แทนที่".into(),
    );

    m.insert(
        "help.qur.example1".into(),
        "qur *.rs -sxzg \"TODO|FIXME\" -dp ## ตรงตัว แยกตัวพิมพ์ ลงท้าย (รวมแฟล็ก)".into(),
    );

    m.insert(
        "help.context.qur.ignore_value".into(),
        "-if/-ie/-id/-i ต้องมีรายการชื่อหรือไวลด์การ์ด (เช่น \"*.log,Makefile\", \"node_modules/\")".into(),
    );

    m.insert("help.qur.usage_list".into(), "qur <glob> ## แสดงรายการไฟล์ที่ตรงกัน (ไฟล์เดียวพิมพ์เนื้อหา)".into());
    m.insert("help.qur.usage_summary".into(), "qur <glob> -s \"<pat>\" ## สรุปผลการแข่งขันต่อไฟล์".into());
    m.insert("help.qur.usage_detail".into(), "qur <glob> -s \"<pat>\" -dp ## เส้นจับคู่โดยละเอียด".into());
    m.insert("help.qur.usage_replace".into(), "qur <glob> -s \"<old>\" -rp \"<new>\" ## ดูตัวอย่าง ยืนยัน แทนที่".into());
    m.insert("help.qur.note".into(), "-s a|b ตรงกับคำใดคำหนึ่ง; -x แบบตัวอักษร; -z แยกตัวพิมพ์เล็ก/ใหญ่; -h/-g/-w ต้น/ท้าย/ทั้งคำ; ใช้แฟล็กหลายตัวร่วมกันได้ (-sxzg) อินพุตจากไปป์ทำงานกับ -s".into());
    m.insert("help.qur.example2".into(), "qur *.rs ## แสดงรายการไฟล์ที่ตรงกัน".into());
    m.insert("help.qur.example3".into(), "qur *.rs -s \"TODO|FIXME\" ## สรุปการจับคู่ต่อไฟล์".into());
    m.insert("help.qur.example4".into(), "qur *.rs -s \"TODO|FIXME\" -dp ## เส้นจับคู่โดยละเอียด".into());
    m.insert("help.qur.example5".into(), "qur *.md -s \"old\" -rp \"new\" ## ดูตัวอย่าง ยืนยัน แทนที่".into());
    m.insert("help.qur.example6".into(), "qur *.rs -s \"TODO\" -d 2 -l 20 ## จำกัดความลึกและการนับผลลัพธ์".into());
    m.insert("help.qur.example7".into(), "qur *.rs -s \"TODO\" -if \"*.min.js\" -ie \"log\" -id \"build/\" ## ข้ามรายการ".into());
    m.insert("help.qur.example8".into(), "gs error | qur -s \"timeout\" ## ค้นหาข้อความไปป์".into());
}
