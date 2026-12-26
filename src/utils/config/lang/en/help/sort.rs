use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.sort.title".into(), "SORT COMMAND:".into());

    m.insert(
        "help.sort.usage".into(),
        "sort [-r] [-n] [-u] [-f] [file] ## Sort lines (reverse/numeric/unique/ignore-case)".into(),
    );

    m.insert(
        "help.sort.example1".into(),
        "gs error | sort -u | head 10 ## Unique sorted matches, first 10".into(),
    );
    m.insert("help.sort.note".into(), "Reads an explicit file or piped/redirected input.".into());
    m.insert("help.sort.example2".into(), "sort names.txt ## Sort lines alphabetically".into());
    m.insert("help.sort.example3".into(), "sort -r names.txt ## Reverse sort".into());
    m.insert("help.sort.example4".into(), "sort -n numbers.txt ## Numeric sort".into());
    m.insert("help.sort.example5".into(), "sort -u names.txt ## Remove duplicate lines".into());
    m.insert("help.sort.example6".into(), "sort -f names.txt ## Ignore letter case".into());
}
