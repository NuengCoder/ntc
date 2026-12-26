use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.enhash.title".into(), "ENHASH COMMAND:".into());

    m.insert(
        "help.enhash.usage".into(),
        "enhash <algo> <target> [-o <file>] ## digest (md5, sha1, sha2, sha3, blake2, ck, crc)"
            .into(),
    );

    m.insert(
        "help.enhash.algorithms".into(),
        "  algorithms: md5, sha1, sha224, sha256, sha384, sha512, sha3-224, sha3-256, sha3-384, sha3-512, blake2b, blake2s, ck, crc".into(),
    );

    m.insert(
        "help.enhash.target".into(),
        "  target: file path, raw text, or '-' for piped input".into(),
    );

    m.insert(
        "help.enhash.example1".into(),
        "enhash sha256 file.txt ## SHA-256 ຂອງໄຟລ໌".into(),
    );

    m.insert(
        "help.enhash.example2".into(),
        "gs error | enhash md5 ## ແຮຊ input ຈາກ pipe".into(),
    );
    m.insert("help.enhash.example3".into(), "enhash md5 \"hello\" ## MD5 ຂອງຂໍ້ຄວາມດິບ".into());
    m.insert("help.enhash.example4".into(), "gs error | enhash sha512 ## ແຮຊຂໍ້ມູນທີ່ສົ່ງຜ່ານທໍ່".into());
    m.insert("help.enhash.example5".into(), "enhash sha3-256 notes.txt -o notes.sha3 ## ບັນທຶກການຍ່ອຍ".into());
    m.insert("help.enhash.example6".into(), "enhash ck archive.tar ## CRC + ການນັບ byte".into());
}
