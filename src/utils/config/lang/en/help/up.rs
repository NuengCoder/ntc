use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.up.title".into(), "UP COMMAND:".into());

    m.insert(
        "help.up.usage".into(),
        "up <file> <url> ## Upload file (multipart POST; --put, --raw, -a, --bearer, -F, -H, -d)"
            .into(),
    );

    m.insert(
        "help.up.example1".into(),
        "up ./file.zip https://example.com/upload ## Upload a file".into(),
    );
    m.insert("help.up.example2".into(), "up ./file.zip https://example.com/upload --put ## Use PUT".into());
    m.insert("help.up.example3".into(), "up ./file.zip https://example.com/upload --raw ## Send raw file bytes".into());
    m.insert("help.up.example4".into(), "up ./file.zip https://example.com/upload -a user:pass ## Basic auth".into());
    m.insert("help.up.example5".into(), "up ./file.zip https://example.com/upload --bearer TOKEN ## Bearer token".into());
    m.insert("help.up.example6".into(), "up ./file.zip https://example.com/upload -F key=value ## Add a form field".into());
}
