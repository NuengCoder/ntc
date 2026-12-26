use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.dl.title".into(), "DL คำสั่ง:".into());

    m.insert(
        "help.dl.usage".into(),
        "dl <url> [-o <file>] ## ดาวน์โหลดไฟล์พร้อมแสดงความคืบหน้า".into(),
    );

    m.insert(
        "help.dl.example1".into(),
        "dl https://example.com/file.zip ## ดาวน์โหลดพร้อมความคืบหน้า".into(),
    );
    m.insert("help.dl.usage_resume".into(), "dl <url> --resume ## เริ่มต้นและดำเนินการดาวน์โหลดแบบทีละขั้นต่อ".into());
    m.insert("help.dl.usage_resume_pick".into(), "dl --resume ## เลือกการดาวน์โหลดที่ยังสร้างไม่เสร็จเพื่อดำเนินการต่อ".into());
    m.insert("help.dl.usage_stop".into(), "dl --stop ## เลือกการดาวน์โหลดที่ทำงานอยู่และหยุดมัน".into());
    m.insert("help.dl.usage_history".into(), "dl --history ## แสดงประวัติการดาวน์โหลด".into());
    m.insert("help.dl.usage_cancel".into(), "dl --cancel <number|url> ## ลบบันทึกประวัติศาสตร์".into());
    m.insert("help.dl.example2".into(), "dl https://example.com/file.zip -o myfile.zip ## ดาวน์โหลดด้วยชื่อที่กำหนดเอง".into());
    m.insert("help.dl.example3".into(), "dl https://example.com/big.iso --resume ## เริ่มการดาวน์โหลดต่อ".into());
    m.insert("help.dl.example4".into(), "dl --resume ## ดาวน์โหลดต่อที่ยังไม่เสร็จ".into());
    m.insert("help.dl.example5".into(), "dl --stop ## หยุดการดาวน์โหลดที่ทำงานอยู่".into());
    m.insert("help.dl.example6".into(), "dl --history ## แสดงการดาวน์โหลดที่ผ่านมา".into());
    m.insert("help.dl.example7".into(), "dl --cancel 2 ## ลบบันทึกหมายเลข 2".into());
}
