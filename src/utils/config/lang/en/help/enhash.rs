use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.enhash.title".into(), "ENHASH COMMAND:".into());

    m.insert(
        "help.enhash.usage".into(),
        "enhash <algo> <target> [-o <file>] ## Digest (md5, sha1, sha2, sha3, blake2, ck, crc)"
            .into(),
    );

    m.insert(
        "help.enhash.algorithms".into(),
        "  algorithms: md5, sha1, sha224, sha256, sha384, sha512, sha3-224, sha3-256, sha3-384, sha3-512, blake2b, blake2s, ck, crc".into(),
    );

    m.insert(
        "help.enhash.target".into(),
        "  target: a file path, raw text, or '-' for piped input".into(),
    );

    m.insert(
        "help.enhash.example1".into(),
        "enhash sha256 file.txt ## SHA-256 of a file".into(),
    );

    m.insert(
        "help.enhash.example2".into(),
        "gs error | enhash md5 ## Hash piped input".into(),
    );
}
