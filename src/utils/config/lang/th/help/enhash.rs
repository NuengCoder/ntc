use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.enhash.title".into(), "ENHASH คำสั่ง:".into());

    m.insert(
        "help.enhash.usage".into(),
        "enhash <algo> <target> [-o <file>] ## สรุปค่าแฮช (md5, sha1, sha2, sha3, blake2, ck, crc)"
            .into(),
    );

    m.insert(
        "help.enhash.algorithms".into(),
        "  อัลกอริทึม: md5, sha1, sha224, sha256, sha384, sha512, sha3-224, sha3-256, sha3-384, sha3-512, blake2b, blake2s, ck, crc".into(),
    );

    m.insert(
        "help.enhash.target".into(),
        "  เป้าหมาย: เส้นทางไฟล์, ข้อความ, หรือ '-' สำหรับข้อมูลจากไปป์".into(),
    );

    m.insert(
        "help.enhash.example1".into(),
        "enhash sha256 file.txt ## แฮช SHA-256 ของไฟล์".into(),
    );

    m.insert(
        "help.enhash.example2".into(),
        "gs error | enhash md5 ## แฮชข้อมูลจากไปป์".into(),
    );
}
