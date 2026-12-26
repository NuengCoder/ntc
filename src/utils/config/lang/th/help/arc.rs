use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    

    m.insert(
        "help.arc.example1".into(),
        "arc create backup.zip src Cargo.toml ## สร้าง zip".into(),
    );

    m.insert(
        "help.arc.example2".into(),
        "arc list backup.zip ## แสดงเนื้อหา".into(),
    );

    m.insert(
        "help.arc.example3".into(),
        "arc extract backup.zip restored ## แตกไฟล์".into(),
    );

    

    m.insert("help.arc.list".into(), "arc list <ไฟล์> ## แสดงเนื้อหา".into());

    m.insert("help.arc.title".into(), "คำสั่ง ARCHIVE:".into());
    m.insert("help.arc.create".into(), "arc create|zip <out.zip|tar.gz|tgz|tar> <files...> ## สร้างไฟล์เก็บถาวร (นามแฝง: zip)".into());
    m.insert("help.arc.extract".into(), "arc extract|unzip <archive> [dest] ## แยกไฟล์เก็บถาวร (นามแฝง: unzip)".into());
    m.insert("help.arc.note".into(), "รูปแบบมาจากส่วนขยายเอาต์พุต (.zip, .tar.gz/.tgz, .tar)".into());
    m.insert("help.arc.example4".into(), "arc create release.tar.gz dist/ README.md ## สร้าง tar.gz".into());
    m.insert("help.arc.example5".into(), "arc list release.tar.gz ## รายการเนื้อหา".into());
    m.insert("help.arc.example6".into(), "arc extract release.tar.gz out/ ## แยกออกเป็น out/".into());
    m.insert("help.arc.example7".into(), "arc zip backup.zip src ## นามแฝงของ create".into());
    m.insert("help.arc.example8".into(), "arc unzip backup.zip ## นามแฝงของ extract".into());
}
