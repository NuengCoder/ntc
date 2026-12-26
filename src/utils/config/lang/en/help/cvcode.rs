use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.cvcode.title".into(), "CVCODE COMMAND:".into());

    m.insert(
        "help.cvcode.usage".into(),
        "cvcode <from> <data> to <to> ## Convert between formats".into(),
    );

    m.insert(
        "help.cvcode.example1".into(),
        "cvcode b64 \"aGVsbG8=\" to hex ## Convert between formats".into(),
    );

    m.insert(
        "help.cvcode.example2".into(),
        "cvcode b64 \"aGVsbG8=\" to plaintext ## Decode to readable text".into(),
    );
    m.insert("help.cvcode.note".into(), "Formats: b64, hex, url, b2, b10, utf8, utf16, plaintext. -o writes the result to a file.".into());
    m.insert("help.cvcode.example3".into(), "cvcode plaintext \"hello\" to b64 ## Text to Base64".into());
    m.insert("help.cvcode.example4".into(), "cvcode hex \"68656c6c6f\" to b64 ## Hex to Base64".into());
    m.insert("help.cvcode.example5".into(), "cvcode url \"hello+world\" to b2 ## URL form to binary".into());
    m.insert("help.cvcode.example6".into(), "cvcode b2 \"00101100\" to b10 ## Binary to decimal".into());
    m.insert("help.cvcode.example7".into(), "cvcode utf16 \"\\u0068\\u0069\" to utf8 ## Unicode escapes to UTF-8".into());
}
