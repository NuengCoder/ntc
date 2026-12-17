//! `enhash <algorithm> <target>` — MD5 / SHA-1 / SHA-2 / SHA-3 / BLAKE2
//! digests, CRC-32 and POSIX `cksum` of text, files or piped input.
//!
//!   enhash sha256 notes.txt        -> hex digest of the file
//!   enhash md5 "hello"             -> hex digest of the text
//!   gs error | enhash sha512       -> hex digest of piped input
//!
//! Hashes print lowercase hex on one line; `crc` prints 8 hex digits and
//! `ck` prints `<crc> <bytes>`, so every form composes in pipelines.

pub(crate) mod completion;
pub(crate) mod help;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use super::super::support::codec::{handle_output, parse_out_flag, resolve_target};
use crate::navigator::Navigator;
use crate::output::print_error;
use crate::shell::stdin;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::Result;
// `digest` 0.10 covers sha1/sha2 and `digest` 0.11 covers sha3/blake2, so the
// two same-named `Digest` traits both need to be imported.
use blake2::{Blake2b512, Blake2s256, Digest as Blake2Digest};
use sha2::{Digest as Sha2Digest, Sha224, Sha256, Sha384, Sha512};
use sha3::{Sha3_224, Sha3_256, Sha3_384, Sha3_512};

/// Every accepted algorithm name, in help, completion and `serve calmath`
/// order.
pub(crate) const ALGORITHMS: &[&str] = &[
    "md5", "sha1", "sha224", "sha256", "sha384", "sha512", "sha3-224", "sha3-256", "sha3-384",
    "sha3-512", "blake2b", "blake2s", "ck", "crc",
];

/// Canonical algorithm name for a user token. Case is ignored, and the
/// dashed spellings plus bare `sha` (for SHA-256) are accepted.
pub(crate) fn canonical_algorithm(raw: &str) -> Option<&'static str> {
    let name = raw.to_ascii_lowercase();
    Some(match name.as_str() {
        "md5" => "md5",
        "sha1" | "sha-1" => "sha1",
        "sha224" | "sha-224" => "sha224",
        "sha" | "sha256" | "sha-256" => "sha256",
        "sha384" | "sha-384" => "sha384",
        "sha512" | "sha-512" => "sha512",
        "sha3-224" | "sha3_224" => "sha3-224",
        "sha3-256" | "sha3_256" => "sha3-256",
        "sha3-384" | "sha3_384" => "sha3-384",
        "sha3-512" | "sha3_512" => "sha3-512",
        "blake2b" | "blake2b512" => "blake2b",
        "blake2s" | "blake2s256" => "blake2s",
        "ck" | "cksum" => "ck",
        "crc" | "crc32" | "crc-32" => "crc",
        _ => return None,
    })
}

/// Lowercase hex digest of `data`, or `None` for an unknown algorithm.
pub(crate) fn digest(algorithm: &str, data: &[u8]) -> Option<String> {
    Some(match canonical_algorithm(algorithm)? {
        "md5" => format!("{:x}", md5::compute(data)),
        "sha1" => hex::encode(sha1::Sha1::digest(data)),
        "sha224" => hex::encode(Sha224::digest(data)),
        "sha256" => hex::encode(Sha256::digest(data)),
        "sha384" => hex::encode(Sha384::digest(data)),
        "sha512" => hex::encode(Sha512::digest(data)),
        "sha3-224" => hex::encode(Sha3_224::digest(data)),
        "sha3-256" => hex::encode(Sha3_256::digest(data)),
        "sha3-384" => hex::encode(Sha3_384::digest(data)),
        "sha3-512" => hex::encode(Sha3_512::digest(data)),
        "blake2b" => hex::encode(Blake2b512::digest(data)),
        "blake2s" => hex::encode(Blake2s256::digest(data)),
        "crc" => format!("{:08x}", crc32_ieee(data)),
        "ck" => format!("{} {}", posix_cksum(data), data.len()),
        _ => return None,
    })
}

/// CRC-32/IEEE (reflected, polynomial `0xEDB88320`), the checksum used by
/// zip/gzip/PNG. `"123456789"` gives `cbf43926`.
fn crc32_ieee(data: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut table = [0u32; 256];
        for (i, slot) in table.iter_mut().enumerate() {
            let mut value = i as u32;
            for _ in 0..8 {
                value = if value & 1 != 0 {
                    0xEDB8_8320 ^ (value >> 1)
                } else {
                    value >> 1
                };
            }
            *slot = value;
        }
        table
    });
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc = table[((crc ^ byte as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

/// POSIX `cksum`: CRC-32 with polynomial `0x04C11DB7`, initial value 0, the
/// byte length appended in little-endian, then the one's complement.
/// `"123456789"` gives `930766865` with length 9.
fn posix_cksum(data: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut table = [0u32; 256];
        for (i, slot) in table.iter_mut().enumerate() {
            let mut value = (i as u32) << 24;
            for _ in 0..8 {
                value = if value & 0x8000_0000 != 0 {
                    (value << 1) ^ 0x04C1_1DB7
                } else {
                    value << 1
                };
            }
            *slot = value;
        }
        table
    });
    let mut crc = 0u32;
    for &byte in data {
        crc = (crc << 8) ^ table[(((crc >> 24) ^ byte as u32) & 0xFF) as usize];
    }
    let mut len = data.len();
    while len > 0 {
        crc = (crc << 8) ^ table[(((crc >> 24) ^ (len as u32 & 0xFF)) & 0xFF) as usize];
        len >>= 8;
    }
    !crc
}

/// Strip one matching pair of surrounding quotes so a quoted target
/// (`enhash sha256 "my notes.txt"`) resolves the path instead of hashing the
/// quote characters.
fn unquote(raw: &str) -> &str {
    let raw = raw.trim();
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 {
        let (first, last) = (bytes[0], bytes[bytes.len() - 1]);
        if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
            return &raw[1..raw.len() - 1];
        }
    }
    raw
}

fn print_usage_enhash() {
    println!("{}", t!("enhash.usage_title").cyan().bold());
    println!("{}", t!("enhash.usage_cmd"));
    println!("{}", t!("enhash.algorithm_list"));
    println!();
    println!("{}", t!("enhash.usage_examples").green());
    println!("{}", t!("enhash.example1"));
    println!("{}", t!("enhash.example2"));
}

pub fn cmd_enhash(args: &str, nav: &mut Navigator) -> Result<bool> {
    let cwd = nav.current_path().to_path_buf();
    let trimmed = args.trim();
    if trimmed.is_empty() {
        print_usage_enhash();
        return Ok(false);
    }

    let (algorithm, rest) = match trimmed.split_once(|c: char| c.is_whitespace()) {
        Some((algorithm, rest)) => (algorithm, rest.trim()),
        None => (trimmed, ""),
    };
    let Some(algorithm) = canonical_algorithm(algorithm) else {
        print_error(&t!("enhash.unknown_algorithm", algorithm));
        return Ok(false);
    };

    let (target, out) = parse_out_flag(rest);
    let target = unquote(target);
    if target.is_empty() && !stdin::has_any_input() {
        print_error(&t!("enhash.missing_target"));
        return Ok(false);
    }

    let data = resolve_target(target, &cwd);
    let Some(hex_digest) = digest(algorithm, &data) else {
        print_error(&t!("enhash.unknown_algorithm", algorithm));
        return Ok(false);
    };
    handle_output(hex_digest.into_bytes(), out.map(unquote), &cwd)?;
    Ok(false)
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "enhash",
    aliases: &[],
    help_topic: Some("enhash"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: true,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_enhash),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digests_match_known_vectors() {
        assert_eq!(
            digest("md5", b"abc").unwrap(),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert_eq!(
            digest("sha1", b"abc").unwrap(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            digest("sha224", b"abc").unwrap(),
            "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7"
        );
        assert_eq!(
            digest("sha256", b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            digest("sha384", b"abc").unwrap(),
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"
        );
        assert_eq!(
            digest("sha512", b"abc").unwrap(),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
    }

    #[test]
    fn algorithm_names_are_case_insensitive_and_aliased() {
        assert_eq!(canonical_algorithm("SHA256"), Some("sha256"));
        assert_eq!(canonical_algorithm("sha-256"), Some("sha256"));
        assert_eq!(canonical_algorithm("sha"), Some("sha256"));
        assert_eq!(canonical_algorithm("sha512"), Some("sha512"));
        assert_eq!(canonical_algorithm("SHA3-256"), Some("sha3-256"));
        assert_eq!(canonical_algorithm("sha3_512"), Some("sha3-512"));
        assert_eq!(canonical_algorithm("blake2b512"), Some("blake2b"));
        assert_eq!(canonical_algorithm("blake2s256"), Some("blake2s"));
        assert_eq!(canonical_algorithm("sha3-999"), None);
        assert_eq!(canonical_algorithm("nope"), None);
        assert!(digest("nope", b"abc").is_none());
    }

    #[test]
    fn sha3_and_blake2_match_known_vectors() {
        assert_eq!(
            digest("sha3-256", b"abc").unwrap(),
            "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
        );
        assert_eq!(
            digest("sha3-512", b"abc").unwrap(),
            "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0"
        );
        assert_eq!(
            digest("blake2s", b"abc").unwrap(),
            "508c5e8c327c14e2e1a72ba34eeb452f37458b209ed63a294d999b4c86675982"
        );
        assert_eq!(
            digest("blake2b", b"abc").unwrap(),
            "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923"
        );
    }

    #[test]
    fn crc_and_cksum_match_the_reference_values() {
        assert_eq!(digest("crc", b"123456789").unwrap(), "cbf43926");
        assert_eq!(digest("crc32", b"123456789").unwrap(), "cbf43926");
        assert_eq!(digest("ck", b"123456789").unwrap(), "930766865 9");
        assert_eq!(digest("cksum", b"").unwrap(), "4294967295 0");
        assert_eq!(canonical_algorithm("CRC"), Some("crc"));
        assert_eq!(canonical_algorithm("cksum"), Some("ck"));
    }

    #[test]
    fn unquote_strips_one_matching_pair() {
        assert_eq!(unquote("\"my notes.txt\""), "my notes.txt");
        assert_eq!(unquote("'a b'"), "a b");
        assert_eq!(unquote("plain"), "plain");
        assert_eq!(unquote("\"unbalanced"), "\"unbalanced");
        assert_eq!(unquote("\"a'"), "\"a'");
    }
}
