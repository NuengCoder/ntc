use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.ran.check".into(),
        "ntc ran check ## ตรวจสอบ NTCRANFILE.toml และบอกตำแหน่งปัญหา".into(),
    );

    m.insert(
        "help.ran.deinit".into(),
        "ntc ran deinit ## ลบ NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.example1".into(),
        "ntc ran ## เรียก target standalone เริ่มต้น".into(),
    );

    m.insert(
        "help.ran.example2".into(),
        "ntc ran build ## เรียก target 'build'".into(),
    );

    m.insert(
        "help.ran.example3".into(),
        "ntc ran list ## แสดง target ทั้งหมด".into(),
    );

    m.insert(
        "help.ran.dry_run".into(),
        "ntc ran --dry-run [target] ## แสดงคำสั่งที่จะรัน โดยไม่เรียกจริง".into(),
    );

    m.insert(
        "help.ran.fmt".into(),
        "ntc ran fmt <toml|json|yaml> ## แปลง ranfile เป็นรูปแบบอื่น (-o <ไฟล์>, -y)".into(),
    );

    m.insert(
        "help.ran.help".into(),
        "ntc ran help ## แสดงการใช้งาน ran".into(),
    );

    m.insert(
        "help.ran.init".into(),
        "ntc ran init ## สร้างเทมเพลต NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.info".into(),
        "ntc ran info <target> ## แสดง deps, คำสั่ง และลำดับการรันของ target".into(),
    );

    m.insert(
        "help.ran.list".into(),
        "ntc ran list ## แสดง target ทั้งหมดใน NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.run".into(),
        "ntc ran ## เรียก target 'standalone' (ค่าเริ่มต้น)".into(),
    );

    m.insert(
        "help.ran.target".into(),
        "ntc ran <target> ## เรียก target เฉพาะจาก NTCRANFILE.toml".into(),
    );

    m.insert(
        "help.ran.shell_note".into(),
        "ใน ntc shell ไม่ต้องพิมพ์ `ntc`: `ran ...` ใช้ได้เช่นกัน".into(),
    );

    m.insert(
        "help.ran.hooks".into(),
        "Targets may set good = \"…\" (after success) and bad = \"…\" (after failure or abort); only the target you run carries its hooks, never its dependencies.".into(),
    );

    m.insert("help.ran.title".into(), "คำสั่ง RAN / TASK RUNNER:".into());
}
