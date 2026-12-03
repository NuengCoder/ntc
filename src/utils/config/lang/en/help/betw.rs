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
}
