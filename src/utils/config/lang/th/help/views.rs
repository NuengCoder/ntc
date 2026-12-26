use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.views.title".into(),
        "คำสั่ง VIEWS (รายการแบนสั้น):".into(),
    );

    m.insert(
        "help.views.usage".into(),
        "views [<dir|@tp|@tp/dir/>] ## แสดงหนึ่งระดับของไดเรกทอรี แบบแบนเหมือน ls".into(),
    );

    m.insert(
        "help.views.size".into(),
        "views -s, --size [ขนาดขั้นต่ำ] ## แสดงขนาด; ใส่ค่าจะซ่อนรายการที่เล็กกว่า (1024, 10KB, 5MB)".into(),
    );

    m.insert(
        "help.views.sort".into(),
        "views --sort <name|ext|size> ## เรียงรายการ (ค่าเริ่มต้น: name)".into(),
    );

    m.insert(
        "help.views.newline".into(),
        "views -n ## หนึ่งรายการต่อบรรทัดแทนการจัดกลุ่มแบบไหลต่อเนื่อง".into(),
    );

    m.insert(
        "help.views.trim".into(),
        "views --trim <ข้อความ> ## ลบข้อความออกจากชื่อและตัวคั่นกลุ่ม ... (ใช้ซ้ำได้ คงสีไว้)".into(),
    );

    m.insert(
        "help.views.note".into(),
        "ไม่มีแท็ก [Dir]/[i] - สีบอกชนิดของรายการ ความลึกคงที่ที่ 1 และคำนวณขนาดด้วยความหมายของ --care เสมอ ใช้ --size เพื่อแสดงขนาด".into(),
    );

    m.insert(
        "help.views.example1".into(),
        "views ## แสดงรายการแบนของไดเรกทอรีปัจจุบัน".into(),
    );

    m.insert(
        "help.views.example2".into(),
        "views src --size 1KB --sort size ## รายการ >= 1KB ใหญ่สุดก่อน แสดงขนาด".into(),
    );

    m.insert(
        "help.views.ignore".into(),
        "views -i, --ignore <file|dir/> ## ซ่อนไฟล์ตามชื่อ/glob; / ต่อท้ายหมายถึงไดเรกทอรี".into(),
    );

    m.insert(
        "help.views.ignore_dir".into(),
        "views -id, --ignore-dir <name|glob,...> ## ซ่อนไดเรกทอรีตามชื่อหรือ glob (node_*, build/)".into(),
    );

    m.insert(
        "help.views.ignore_ext".into(),
        "views -ie, --ignore-ext <ext,...> ## ซ่อนไฟล์ตามนามสกุล (log, .tmp, *.bak)".into(),
    );

    m.insert(
        "help.views.ignore_file".into(),
        "views -if, --ignore-file <name|glob,...> ## ซ่อนไฟล์ตามชื่อหรือ glob (*.log, Makefile)".into(),
    );
    m.insert("help.views.example3".into(), "views -n --trim src/ ## หนึ่งรายการต่อบรรทัด ซ่อนคำนำหน้า src/".into());
}
