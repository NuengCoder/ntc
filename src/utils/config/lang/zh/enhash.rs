use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("enhash.usage_title".into(), "用法：".into());

    m.insert(
        "enhash.usage_cmd".into(),
        "  enhash <算法> <目标> [-o <文件>]".into(),
    );

    m.insert(
        "enhash.algorithm_list".into(),
        "  算法：md5, sha1, sha224, sha256, sha384, sha512, sha3-224, sha3-256, sha3-384, sha3-512, blake2b, blake2s, ck, crc".into(),
    );

    m.insert(
        "enhash.unknown_algorithm".into(),
        "未知哈希算法 '{}'。请使用 md5, sha1, sha224, sha256, sha384, sha512, sha3-224, sha3-256, sha3-384, sha3-512, blake2b, blake2s, ck, crc。".into(),
    );

    m.insert(
        "enhash.missing_target".into(),
        "用法：enhash <算法> <目标> [-o <文件>]".into(),
    );

    m.insert("enhash.usage_examples".into(), "示例：".into());

    m.insert("enhash.example1".into(), "  enhash sha256 file.txt".into());

    m.insert("enhash.example2".into(), "  gs error | enhash md5".into());
}
