use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.ran.check".into(),
        "ntc ran check ## ตรวจสอบ NTCRANFILE.toml และบอกตำแหน่งปัญหา".into(),
    );

    m.insert(
        "help.ran.add".into(),
        "ntc ran add <target> -c \"…\" ## สร้างหรืออัปเดต target จากบรรทัดคำสั่ง".into(),
    );

    m.insert(
        "help.ran.edit".into(),
        "ntc ran edit <target> -c \"…\" ## แก้ target ที่มีอยู่; ช่องที่ไม่ส่งมาจะคงไว้".into(),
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
        "target ตั้ง good = \"…\" (หลังสำเร็จ) และ bad = \"…\" (หลังล้มเหลวหรือยกเลิก) ได้; เฉพาะ target ที่คุณรันมี hook, dependency ไม่มี".into(),
    );

    m.insert(
        "help.ran.platforms".into(),
        "target ตั้ง os = [\"windows\"] (windows, linux, mac, android, termux, wsl) หรือ os = [\"linux@arch\"] สำหรับดิสโทรเดียวได้; target หรือ dependency ของแพลตฟอร์มอื่นจะถูกข้าม".into(),
    );

    m.insert("help.ran.title".into(), "คำสั่ง RAN / TASK RUNNER:".into());
    m.insert("help.ran.example4".into(), "ran build --dry-run ## แสดงคำสั่งโดยไม่ต้องรัน".into());
    m.insert("help.ran.example5".into(), "ran add test -c \"cargo test\" -m \"Run unit tests\" ## เพิ่มเป้าหมาย".into());
    m.insert("help.ran.example6".into(), "ran edit test -c \"cargo test --all\" ## เปลี่ยนเฉพาะคำสั่ง".into());
    m.insert("help.ran.example7".into(), "ran init ## สร้าง NTCRANFILE.toml".into());
    m.insert("help.ran.example8".into(), "ran info build ## แสดงการขึ้นต่อกัน คำสั่ง และลำดับการรัน".into());
    m.insert("help.ran.example9".into(), "ran check ## ตรวจสอบ NTCRANFILE.toml".into());
    m.insert("help.ran.example10".into(), "ran fmt json -o NTCRANFILE.json ## แปลงเป็น JSON".into());
}
