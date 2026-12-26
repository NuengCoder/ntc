use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.decode.title".into(), "DECODE คำสั่ง:".into());

    m.insert(
        "help.decode.b2".into(),
        "decode b2 <target> [-o <file>] ## ถอดรหัสไบนารี".into(),
    );

    m.insert(
        "help.decode.b10".into(),
        "decode b10 <target> [-o <file>] ## ถอดรหัสทศนิยม".into(),
    );

    m.insert(
        "help.decode.b64".into(),
        "decode b64 <target> [-o <file>] ## ถอดรหัส Base64".into(),
    );

    m.insert(
        "help.decode.hex".into(),
        "decode hex <target> [-o <file>] ## ถอดรหัส Hex".into(),
    );

    m.insert(
        "help.decode.url".into(),
        "decode url <target> [-o <file>] ## ถอดรหัสเปอร์เซ็นต์ URL".into(),
    );

    m.insert(
        "help.decode.example1".into(),
        "decode b64 aGVsbG8= ## ถอดรหัส Base64".into(),
    );

    m.insert(
        "help.decode.utf8".into(),
        "decode utf8 <target> [-o <file>] ## ไบต์ escape เป็น UTF-8".into(),
    );

    m.insert(
        "help.decode.utf16".into(),
        "decode utf16 <target> [-o <file>] ## escape \\uNNNN เป็นข้อความ".into(),
    );

    m.insert(
        "help.decode.ascii".into(),
        "decode ascii <target> [-o <file>] ## ข้อความ escape เป็นไบต์ ASCII".into(),
    );
    m.insert("help.decode.note".into(), "เป้าหมายที่ตั้งชื่อไฟล์ที่มีอยู่จะถูกอ่านเป็นไฟล์ ไม่เช่นนั้นจะเป็นข้อความดิบ -o เขียนเอาต์พุต; '-' หรือไม่มีเป้าหมายอ่านไปป์".into());
    m.insert("help.decode.example2".into(), "echo aGVsbG8= | decode b64 ## ถอดรหัส Base64 จากไปป์".into());
    m.insert("help.decode.example3".into(), "decode hex 68656c6c6f ## ถอดรหัสเลขฐานสิบหกเป็นข้อความ".into());
    m.insert("help.decode.example4".into(), "decode url \"hello%20world\" ## URL เปอร์เซ็นต์ถอดรหัส".into());
    m.insert("help.decode.example5".into(), "decode b2 01001000 ## บิตไบนารีเป็นไบต์".into());
    m.insert("help.decode.example6".into(), "decode b10 \"65 66\" ## ไบต์ทศนิยมเป็นข้อความ".into());
    m.insert("help.decode.example7".into(), "decode utf8 \"\\xc3\\xa9\" ## หนีไบต์ UTF-8 ไปยังอักขระ".into());
    m.insert("help.decode.example8".into(), "decode utf16 \"\\u00e9\" ## Unicode หนีไปยังข้อความ".into());
    m.insert("help.decode.example9".into(), "decode ascii \"\\x41\\x42\" ## หนีข้อความเป็นไบต์ ASCII".into());
    m.insert("help.decode.example10".into(), "decode b64 aGVsbG8= -o hello.txt ## บันทึกไบต์ที่ถอดรหัสลงในไฟล์".into());
}
