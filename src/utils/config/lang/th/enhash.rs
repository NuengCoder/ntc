use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("enhash.usage_title".into(), "การใช้งาน:".into());

    m.insert(
        "enhash.usage_cmd".into(),
        "  enhash <อัลกอริทึม> <เป้าหมาย> [-o <ไฟล์>]".into(),
    );

    m.insert(
        "enhash.algorithm_list".into(),
        "  อัลกอริทึม: md5, sha1, sha224, sha256, sha384, sha512, sha3-224, sha3-256, sha3-384, sha3-512, blake2b, blake2s, ck, crc".into(),
    );

    m.insert(
        "enhash.unknown_algorithm".into(),
        "ไม่รู้จักอัลกอริทึมแฮช '{}'. ใช้ md5, sha1, sha224, sha256, sha384, sha512, sha3-224, sha3-256, sha3-384, sha3-512, blake2b, blake2s, ck, crc.".into(),
    );

    m.insert(
        "enhash.missing_target".into(),
        "การใช้งาน: enhash <อัลกอริทึม> <เป้าหมาย> [-o <ไฟล์>]".into(),
    );

    m.insert("enhash.usage_examples".into(), "ตัวอย่าง:".into());

    m.insert("enhash.example1".into(), "  enhash sha256 file.txt".into());

    m.insert("enhash.example2".into(), "  gs error | enhash md5".into());
}
