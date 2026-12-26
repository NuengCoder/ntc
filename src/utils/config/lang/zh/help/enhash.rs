use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.enhash.title".into(), "ENHASH 命令：".into());

    m.insert(
        "help.enhash.usage".into(),
        "enhash <算法> <目标> [-o <文件>] ## 摘要（md5、sha1、sha2、sha3、blake2、ck、crc）".into(),
    );

    m.insert(
        "help.enhash.algorithms".into(),
        "  算法：md5, sha1, sha224, sha256, sha384, sha512, sha3-224, sha3-256, sha3-384, sha3-512, blake2b, blake2s, ck, crc".into(),
    );

    m.insert(
        "help.enhash.target".into(),
        "  目标：文件路径、原始文本，或 '-' 表示管道输入".into(),
    );

    m.insert(
        "help.enhash.example1".into(),
        "enhash sha256 file.txt ## 计算文件的 SHA-256".into(),
    );

    m.insert(
        "help.enhash.example2".into(),
        "gs error | enhash md5 ## 计算管道输入的哈希".into(),
    );
    m.insert("help.enhash.example3".into(), "enhash md5 \"hello\" ## 原始文本的MD5".into());
    m.insert("help.enhash.example4".into(), "gs error | enhash sha512 ## 对管道输入计算哈希".into());
    m.insert("help.enhash.example5".into(), "enhash sha3-256 notes.txt -o notes.sha3 ## 保存摘要".into());
    m.insert("help.enhash.example6".into(), "enhash ck archive.tar ## CRC + 字节数".into());
}
