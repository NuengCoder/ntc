use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cvcode.title".into(), "CVCODE คำสั่ง:".into());

    m.insert(
        "help.cvcode.usage".into(),
        "cvcode <จาก> <ข้อมูล> to <ถึง> ## แปลงระหว่างรูปแบบ".into(),
    );

    m.insert(
        "help.cvcode.example1".into(),
        "cvcode b64 \"aGVsbG8=\" to hex ## แปลงระหว่างรูปแบบ".into(),
    );

    m.insert(
        "help.cvcode.example2".into(),
        "cvcode b64 \"aGVsbG8=\" to plaintext ## ถอดรหัสเป็นข้อความ".into(),
    );
    m.insert("help.cvcode.note".into(), "รูปแบบ: b64, hex, url, b2, b10, utf8, utf16, ข้อความธรรมดา -o เขียนผลลัพธ์ลงในไฟล์".into());
    m.insert("help.cvcode.example3".into(), "cvcode plaintext \"hello\" to b64 ## ข้อความเป็น Base64".into());
    m.insert("help.cvcode.example4".into(), "cvcode hex \"68656c6c6f\" to b64 ## ฐานสิบหกถึง Base64".into());
    m.insert("help.cvcode.example5".into(), "cvcode url \"hello+world\" to b2 ## แบบฟอร์ม URL เป็นไบนารี".into());
    m.insert("help.cvcode.example6".into(), "cvcode b2 \"00101100\" to b10 ## ไบนารีเป็นทศนิยม".into());
    m.insert("help.cvcode.example7".into(), "cvcode utf16 \"\\u0068\\u0069\" to utf8 ## Unicode หนีไปยัง UTF-8".into());
}
