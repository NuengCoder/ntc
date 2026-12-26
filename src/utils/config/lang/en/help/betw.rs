use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.betw.title".into(), "BETW COMMAND:".into());

    m.insert(
        "help.betw.usage".into(),
        "betw A[:B] [file] ## Print line A, or lines A to B (1-based inclusive). Endpoints: f|s|h first, l|g|e last, m mid, fm|mf 25%, ml|lm 75%, ffm/llm/fml/lmf eighths, Np percent".into(),
    );

    m.insert(
        "help.betw.example1".into(),
        "betw 10:20 app.log ## Print lines 10-20 of app.log".into(),
    );

    m.insert(
        "help.betw.example2".into(),
        "betw f:10p app.log ## First line through 10% of the file".into(),
    );
    m.insert("help.betw.example3".into(), "betw 10 app.log ## Print only line 10".into());
    m.insert("help.betw.example4".into(), "betw 25p:75p app.log ## Middle half of a file".into());
    m.insert("help.betw.example5".into(), "betw m:l app.log ## Midpoint through the last line".into());
    m.insert("help.betw.example6".into(), "gs error | betw 1:5 ## First 5 lines of a pipe".into());
}
