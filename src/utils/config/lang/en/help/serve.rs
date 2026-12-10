use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert("help.serve.title".into(), "SERVE COMMAND:".into());

    m.insert(
        "help.serve.service".into(),
        "serve <service> ## Pick a service (bare `serve` lists them)".into(),
    );

    m.insert(
        "help.serve.service_help".into(),
        "serve <service> help ## Show every flag and example for one service".into(),
    );

    m.insert(
        "help.serve.chess".into(),
        "serve chess [--online] ## Hotseat/AI/coach chess UI (--online: lobby + rooms)".into(),
    );

    m.insert(
        "help.serve.git".into(),
        "serve git [dir] ## Git GUI: status, diff, stage, commit, branches, tags, stash, push/pull"
            .into(),
    );

    m.insert(
        "help.serve.arc".into(),
        "serve arc [dir] ## Archive GUI: create, inspect and extract archives".into(),
    );

    m.insert(
        "help.serve.ndb".into(),
        "serve ndb ## SQLite browser: pick a database in this folder, browse schema/rows, ER diagram, optional --write".into(),
    );

    m.insert(
        "help.serve.theme".into(),
        "serve theme ## Theme GUI: edit, preview, save and apply themes".into(),
    );

    m.insert(
        "help.serve.fake".into(),
        "serve fake ## Fake-data GUI: types or saved groups, preview txt/json/csv/sql".into(),
    );

    m.insert(
        "help.serve.config".into(),
        "serve config ## Configuration GUI: settings and serve defaults (CLI editor stays at config serve)".into(),
    );

    m.insert(
        "help.serve.backup".into(),
        "serve backup [path] ## Backup GUI: create, diff, restore, undo, clear this folder".into(),
    );

    m.insert(
        "help.serve.ral".into(),
        "serve ral ## Inspect run aliases, hints and expansion previews (read-only)".into(),
    );

    m.insert(
        "help.serve.ran".into(),
        "serve ran ## Inspect NTCRANFILE targets, dependencies and dry-run plans".into(),
    );

    m.insert(
        "help.serve.files".into(),
        "serve files [--share] ## File drive: browser upload/download, LAN URL + QR with --share"
            .into(),
    );

    m.insert(
        "help.serve.http_server".into(),
        "serve http-server [dir] ## Static server for a folder (CWD by default)".into(),
    );

    m.insert(
        "help.serve.mdview".into(),
        "serve mdview [dir] ## Markdown viewer that saves next to the file".into(),
    );

    m.insert(
        "help.serve.mycom".into(),
        "serve mycom [--all] ## Processes, ports and system panels (--all: wifi + GPU)".into(),
    );

    m.insert(
        "help.serve.calmath".into(),
        "serve calmath ## Calculator: math, units and hashes in the browser".into(),
    );

    m.insert(
        "help.serve.igcare".into(),
        "serve igcare ## Ignore/care rules editor with JSON export/import".into(),
    );

    m.insert(
        "help.serve.deadlock".into(),
        "serve deadlock ## Encrypted notes vault (unlock with your passphrase)".into(),
    );

    m.insert(
        "help.serve.tutorial".into(),
        "serve tutorial ## Interactive lesson catalogue and lab".into(),
    );

    m.insert(
        "help.serve.network".into(),
        "serve network ## HTTP request workbench (tools, builder, mail, web)".into(),
    );

    m.insert(
        "help.serve.example1".into(),
        "serve files --share ## File drive on the files default port with LAN QR".into(),
    );

    m.insert(
        "help.serve.example2".into(),
        "serve backup . ## Diff and restore this folder".into(),
    );

    m.insert(
        "help.serve.example3".into(),
        "serve git ## Git GUI for the current repository".into(),
    );

    m.insert(
        "help.serve.example4".into(),
        "serve config ## Settings and per-service ports/binds".into(),
    );
}
