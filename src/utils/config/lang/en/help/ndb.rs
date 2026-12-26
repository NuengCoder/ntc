use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.ndb.db_backup".into(),
        "backup ## Copy the .db file next to itself (inside ndb)".into(),
    );

    m.insert(
        "help.ndb.db_edit".into(),
        "edit on|off ## Allow or block writes (inside ndb)".into(),
    );

    m.insert(
        "help.ndb.db_exit".into(),
        "exit ## Close the database and return to ndb [cwd]>".into(),
    );

    m.insert(
        "help.ndb.db_schema".into(),
        "schema <table> ## Show CREATE TABLE SQL and column details".into(),
    );

    m.insert(
        "help.ndb.db_er".into(),
        "er ## Write a self-contained HTML ER diagram of the open database".into(),
    );

    m.insert(
        "help.ndb.db_tablef".into(),
        "tablef <table> ## Display a table's rows (like txtf)".into(),
    );

    m.insert(
        "help.ndb.db_tables".into(),
        "tables | t ## List table and view names".into(),
    );

    m.insert(
        "help.ndb.db_viewf".into(),
        "viewf | v ## Show the schema tree of tables and columns".into(),
    );

    m.insert(
        "help.ndb.db_write".into(),
        "write YES <stmt> ## Run one write, needs edit on (inside ndb)".into(),
    );

    m.insert(
        "help.ndb.dbal".into(),
        "dbal ## Manage saved read-only queries: add|run|list|rm (inside ndb)".into(),
    );

    m.insert(
        "help.ndb.example1".into(),
        "ndb ## then: interface users.db".into(),
    );

    m.insert(
        "help.ndb.example2".into(),
        "ndb ## then: tablef users --all".into(),
    );

    m.insert(
        "help.ndb.example3".into(),
        "ntc ndb mysql://user:pass@localhost:3306/ ## Open a local MySQL database read-only".into(),
    );

    m.insert(
        "help.ndb.example4".into(),
        "ndb ## then: connect postgres://user:pass@localhost:5432/".into(),
    );

    m.insert(
        "help.ndb.indexes".into(),
        "indexes [table] ## List indexes (inside ndb)".into(),
    );

    m.insert(
        "help.ndb.info".into(),
        "info ## Show database file, engine and object counts (inside ndb)".into(),
    );

    m.insert(
        "help.ndb.launch".into(),
        "ndb [spec] ## Open the ndb shell; spec is a .db file or localhost URL (mysql://user:pass@localhost:3306/)".into(),
    );

    m.insert(
        "help.ndb.more".into(),
        "more ## Show the next page of the last query (inside ndb)".into(),
    );

    m.insert(
        "help.ndb.readonly".into(),
        "read-only ## writes are blocked".into(),
    );

    m.insert(
        "help.ndb.root_exit".into(),
        "exit ## Close the database, then leave ndb".into(),
    );

    m.insert(
        "help.ndb.root_help".into(),
        "help ## Show every ndb command (inside ndb)".into(),
    );

    m.insert(
        "help.ndb.root_interface".into(),
        "interface <file.db | url> ## Open a .db file or localhost server: prompt becomes ndb [name]>".into(),
    );

    m.insert(
        "help.ndb.connect".into(),
        "connect <url> ## Open localhost MySQL (3306), SQL Server (1433), Oracle (1521), PostgreSQL (5432) or Db2 (50000), read-only; database/service is optional (e.g. postgres://user:pass@localhost:5432/)".into(),
    );

    m.insert(
        "help.ndb.root_sql".into(),
        "sql <query> ## Run a read-only query once a database is open (-l N rows, --all)".into(),
    );

    m.insert(
        "help.ndb.root_view".into(),
        "view | ls ## List available .db files (inside ndb)".into(),
    );

    m.insert("help.ndb.title".into(), "NDB (DATABASE) COMMANDS:".into());
    m.insert("help.ndb.example5".into(), "ntc ndb users.db ## Open a SQLite file directly".into());
    m.insert("help.ndb.example6".into(), "tables ## List tables and views".into());
    m.insert("help.ndb.example7".into(), "schema users ## Show CREATE TABLE SQL and columns".into());
    m.insert("help.ndb.example8".into(), "tablef users --all ## Show every row".into());
    m.insert("help.ndb.example9".into(), "sql \"SELECT * FROM users\" -l 20 ## Limit rows".into());
    m.insert("help.ndb.example10".into(), "indexes users ## List indexes on one table".into());
    m.insert("help.ndb.example11".into(), "edit on ## Allow writes for this session".into());
    m.insert("help.ndb.example12".into(), "write YES \"UPDATE users SET active=1 WHERE id=5\" ## Run one write".into());
    m.insert("help.ndb.example13".into(), "dbal add recent \"SELECT * FROM users LIMIT 5\" ## Save a query".into());
    m.insert("help.ndb.example14".into(), "dbal run recent ## Run a saved query".into());
}
