use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.sort.title".into(), "SORT คำสั่ง:".into());

    m.insert(
        "help.sort.usage".into(),
        "sort [-r] [-n] [-u] [-f] [file] ## เรียงบรรทัด (ย้อนกลับ/ตัวเลข/ไม่ซ้ำ/ไม่สนตัวพิมพ์)".into(),
    );

    m.insert(
        "help.sort.example1".into(),
        "gs error | sort -u | head 10 ## เรียงผลลัพธ์ที่ไม่ซ้ำ แล้วเอา 10 บรรทัดแรก".into(),
    );
    m.insert("help.sort.note".into(), "อ่านไฟล์ที่ชัดเจนหรืออินพุตไปป์/เปลี่ยนเส้นทาง".into());
    m.insert("help.sort.example2".into(), "sort names.txt ## จัดเรียงบรรทัดตามตัวอักษร".into());
    m.insert("help.sort.example3".into(), "sort -r names.txt ## เรียงลำดับย้อนกลับ".into());
    m.insert("help.sort.example4".into(), "sort -n numbers.txt ## การเรียงลำดับตัวเลข".into());
    m.insert("help.sort.example5".into(), "sort -u names.txt ## ลบบรรทัดที่ซ้ำกัน".into());
    m.insert("help.sort.example6".into(), "sort -f names.txt ## ละเว้นกรณีตัวอักษร".into());
}
