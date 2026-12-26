use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.open.title".into(), "OPEN COMMAND:".into());

    m.insert(
        "help.open.usage".into(),
        "open [-e|--edit] <path> ## Open a file in the editor or with the right program".into(),
    );

    m.insert(
        "help.open.folder".into(),
        "A directory opens in nfe, ntc's file explorer (the OS file manager when there is no terminal)".into(),
    );

    m.insert(
        "help.open.text".into(),
        "Text, source and files with an unknown extension open in the ntc editor (ne)".into(),
    );

    m.insert(
        "help.open.other".into(),
        "Web pages, images, audio, video, PDFs, office files, archives and programs open in the OS default program"
            .into(),
    );

    m.insert(
        "help.open.plain".into(),
        "A file whose first bytes are binary (NUL bytes) opens in the OS default program, not the editor"
            .into(),
    );

    m.insert(
        "help.open.edit".into(),
        "-e / --edit opens any file in the ntc editor, even a web page or a media file".into(),
    );

    m.insert(
        "help.open.bare".into(),
        "A bare path works without the word: `index.html` and `src/` are opened directly".into(),
    );

    m.insert(
        "help.open.example1".into(),
        "open index.html ## Open the page in your browser".into(),
    );

    m.insert(
        "help.open.example2".into(),
        "open src/ ## Browse the folder in nfe".into(),
    );

    m.insert(
        "help.open.example3".into(),
        "open notes.md ## Edit notes.md in the ntc editor".into(),
    );

    m.insert(
        "help.open.example4".into(),
        "open -e index.html ## Edit the page in the ntc editor".into(),
    );
    m.insert("help.open.example5".into(), "open report.pdf ## Open with the OS default program".into());
    m.insert("help.open.example6".into(), "open data.bin ## Binary file opens with the OS program".into());
    m.insert("help.open.example7".into(), "index.html ## Bare paths work without 'open'".into());
}
