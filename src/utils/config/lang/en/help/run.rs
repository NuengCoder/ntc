use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.run.title".into(), "RUN COMMAND:".into());

    m.insert(
        "help.run.usage".into(),
        "run <command line> ## Run an OS program first, else ntc builtins, aliases and pipelines"
            .into(),
    );
    m.insert(
        "help.run.note1".into(),
        "A single command whose program is on PATH is handed to the OS shell (cmd/sh) exactly as typed, so its quoting and argument rules apply. Anything else runs through `ntc -c`'s engine: ral aliases, `.ntc` scripts, builtins, `|`, `&&`, `||`, `;`, redirection and teleports. A name neither side knows is left to the OS shell, which prints its own command-not-found.".into(),
    );
    m.insert(
        "help.run.note2".into(),
        "The argument is one command line. Quote the whole line when it contains shell operators, for example run 'gs TODO | count'; the matching outer quotes are removed.".into(),
    );

    m.insert(
        "help.run.direct".into(),
        "<alias> ## Execute alias directly".into(),
    );

    m.insert(
        "help.run.param".into(),
        "<alias>(<arg>) ## Execute parameterised alias".into(),
    );

    m.insert(
        "help.run.example1".into(),
        "run 'build && test' ## Expand aliases and honour logical operators".into(),
    );
    m.insert(
        "help.run.example2".into(),
        "run \"gs TODO | qel '/urgent/ { n++ } END { print n + 0 }'\" ## Pipe a builtin into qel"
            .into(),
    );
    m.insert(
        "help.run.example3".into(),
        "run 'cd src && git status' ## Builtins and OS commands in one line".into(),
    );
    m.insert(
        "help.run.example4".into(),
        "run deploy.ntc prod ## Run an ntc script directly".into(),
    );
}
