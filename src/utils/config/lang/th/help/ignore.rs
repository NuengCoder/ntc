use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.ignore.title".into(), "IGNORE คำสั่ง:".into());

    m.insert(
        "help.ignore.dir".into(),
        "ignore dir <name>[, ...] ## ละเว้นไดเรกทอรีตามชื่อ".into(),
    );

    m.insert(
        "help.ignore.ext".into(),
        "ignore ext <ext>[, ...] ## ละเว้นนามสกุลไฟล์".into(),
    );

    m.insert(
        "help.ignore.file".into(),
        "ignore file <name>[, ...] ## ละเว้นไฟล์เฉพาะ".into(),
    );

    m.insert(
        "help.ignore.example1".into(),
        "ignore dir node_modules ## ละเว้น node_modules".into(),
    );

    m.insert(
        "help.ignore.example2".into(),
        "ignore ext .log ## ละเว้นไฟล์ .log".into(),
    );

    m.insert(
        "help.ignore.example3".into(),
        "ignore dir .release* ## เพิกเฉยโฟลเดอร์ .release* ใหม่ต่อไป".into(),
    );

    m.insert("help.ignore.show".into(), "ignore show [dir|ext|file] ## แสดงเฉพาะรายการ ignore (ส่วนกลางและในเครื่อง)".into());
    m.insert("help.ignore.example4".into(), "ignore show ## แสดงรายการละเว้นทั้งสองรายการ".into());
    m.insert("help.ignore.example5".into(), "ignore file Makefile,*.bak ## ละเว้นสองรูปแบบไฟล์".into());
}
