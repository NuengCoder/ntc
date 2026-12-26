use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.decode.title".into(), "DECODE COMMAND:".into());

    m.insert(
        "help.decode.b2".into(),
        "decode b2 <target> [-o <file>] ## Binary decode".into(),
    );

    m.insert(
        "help.decode.b10".into(),
        "decode b10 <target> [-o <file>] ## Decimal decode".into(),
    );

    m.insert(
        "help.decode.b64".into(),
        "decode b64 <target> [-o <file>] ## Base64 decode".into(),
    );

    m.insert(
        "help.decode.hex".into(),
        "decode hex <target> [-o <file>] ## Hex decode".into(),
    );

    m.insert(
        "help.decode.url".into(),
        "decode url <target> [-o <file>] ## URL percent-decode".into(),
    );

    m.insert(
        "help.decode.utf8".into(),
        "decode utf8 <target> [-o <file>] ## Escaped bytes to UTF-8".into(),
    );

    m.insert(
        "help.decode.utf16".into(),
        "decode utf16 <target> [-o <file>] ## \\uNNNN escapes to text".into(),
    );

    m.insert(
        "help.decode.ascii".into(),
        "decode ascii <target> [-o <file>] ## Escaped text to ASCII bytes".into(),
    );

    m.insert(
        "help.decode.example1".into(),
        "decode b64 aGVsbG8= ## Base64 decode".into(),
    );
    m.insert("help.decode.note".into(), "A target that names an existing file is read as a file; otherwise it is raw text. -o writes output; '-' or no target reads a pipe.".into());
    m.insert("help.decode.example2".into(), "echo aGVsbG8= | decode b64 ## Decode Base64 from a pipe".into());
    m.insert("help.decode.example3".into(), "decode hex 68656c6c6f ## Decode hex to text".into());
    m.insert("help.decode.example4".into(), "decode url \"hello%20world\" ## URL percent-decode".into());
    m.insert("help.decode.example5".into(), "decode b2 01001000 ## Binary bits to bytes".into());
    m.insert("help.decode.example6".into(), "decode b10 \"65 66\" ## Decimal bytes to text".into());
    m.insert("help.decode.example7".into(), "decode utf8 \"\\xc3\\xa9\" ## Escaped UTF-8 bytes to a character".into());
    m.insert("help.decode.example8".into(), "decode utf16 \"\\u00e9\" ## Unicode escapes to text".into());
    m.insert("help.decode.example9".into(), "decode ascii \"\\x41\\x42\" ## Escaped text to ASCII bytes".into());
    m.insert("help.decode.example10".into(), "decode b64 aGVsbG8= -o hello.txt ## Save decoded bytes to a file".into());
}
