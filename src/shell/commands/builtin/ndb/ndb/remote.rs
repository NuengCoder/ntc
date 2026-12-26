//! Read-only remote database connections for `ndb` and `serve ndb`.
//!
//! Supports loopback servers on the common local ports:
//! MySQL/MariaDB (3306), SQL Server (1433), Oracle (1521),
//! PostgreSQL (5432) and IBM Db2 (50000). URLs look like
//! `mysql://user:pass@localhost:3306/app`; without a scheme the port selects
//! the engine (`user:pass@localhost:3306/app`). The database/service path is
//! optional when the engine has a default: `mysql://root:pass@localhost:3306/`
//! connects to the `mysql` database.
//!
//! Every connection is read-only: writes, backups and `edit on` are refused
//! by the `Database` wrapper in [`super::db`].

use super::db::{ColumnInfo, DbInfo, ForeignKeyInfo, IndexInfo, QueryResult, TableInfo};
use anyhow::{anyhow, bail, Context, Result};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    MySql,
    Postgres,
    MsSql,
    Oracle,
    Db2,
}

impl Engine {
    pub fn from_port(port: u16) -> Option<Self> {
        match port {
            3306 => Some(Self::MySql),
            5432 => Some(Self::Postgres),
            1433 => Some(Self::MsSql),
            1521 => Some(Self::Oracle),
            50000 => Some(Self::Db2),
            _ => None,
        }
    }

    pub fn from_scheme(scheme: &str) -> Option<Self> {
        match scheme.to_ascii_lowercase().as_str() {
            "mysql" | "mariadb" => Some(Self::MySql),
            "postgres" | "postgresql" | "pg" => Some(Self::Postgres),
            "mssql" | "sqlserver" | "tds" => Some(Self::MsSql),
            "oracle" => Some(Self::Oracle),
            "db2" => Some(Self::Db2),
            _ => None,
        }
    }

    pub fn scheme(self) -> &'static str {
        match self {
            Self::MySql => "mysql",
            Self::Postgres => "postgres",
            Self::MsSql => "mssql",
            Self::Oracle => "oracle",
            Self::Db2 => "db2",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::MySql => "MySQL",
            Self::Postgres => "PostgreSQL",
            Self::MsSql => "SQL Server",
            Self::Oracle => "Oracle",
            Self::Db2 => "Db2",
        }
    }

    pub fn default_port(self) -> u16 {
        match self {
            Self::MySql => 3306,
            Self::Postgres => 5432,
            Self::MsSql => 1433,
            Self::Oracle => 1521,
            Self::Db2 => 50000,
        }
    }

    pub fn quote_ident(self, name: &str) -> String {
        match self {
            Self::MySql => format!("`{}`", name.replace('`', "``")),
            Self::MsSql => format!("[{}]", name.replace(']', "]]")),
            Self::Oracle | Self::Db2 => {
                // Unquoted catalog identifiers are stored upper-case.
                let upper = name.to_uppercase();
                format!("\"{}\"", upper.replace('"', "\"\""))
            }
            Self::Postgres => format!("\"{}\"", name.replace('"', "\"\"")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RemoteSpec {
    pub engine: Engine,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
}

impl RemoteSpec {
    /// Stable id shown in pickers and accepted as `db=<id>` by `serve ndb`.
    /// The password never appears here.
    pub fn id(&self) -> String {
        format!(
            "{}://{}@{}:{}/{}",
            self.engine.scheme(),
            self.user,
            self.host,
            self.port,
            self.database
        )
    }

    pub fn display_host(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

fn is_loopback_host(host: &str) -> bool {
    matches!(
        host.to_ascii_lowercase().as_str(),
        "localhost" | "127.0.0.1" | "::1" | "0:0:0:0:0:0:0:1"
    )
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(&value[i + 1..i + 3], 16) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    })
}

/// Parse a connection spec. Host must be loopback (`localhost`, `127.0.0.1`
/// or `::1`). Examples:
///
/// - `mysql://root:pass@localhost:3306/app`
/// - `mysql://root:pass@localhost:3306/` (empty path uses the engine default)
/// - `user:pass@localhost:5432/app` (port picks PostgreSQL)
/// - `oracle://user:pass@localhost:1521/FREEPDB1`
/// - `db2://user:pass@localhost:50000/TESTDB`
pub fn parse_spec(raw: &str) -> Result<RemoteSpec> {
    let raw = raw.trim();
    if raw.is_empty() {
        bail!("empty connection string");
    }

    let (scheme_engine, rest) = match raw.split_once("://") {
        Some((scheme, rest)) => {
            let engine = Engine::from_scheme(scheme)
                .ok_or_else(|| anyhow!("unknown database scheme '{}'", scheme))?;
            (Some(engine), rest)
        }
        None => (None, raw),
    };

    // Drop any `?query` suffix and split `userinfo@host:port/database`.
    let rest = rest.split('?').next().unwrap_or(rest);
    let (userinfo, hostpath) = match rest.rsplit_once('@') {
        Some((info, host)) => (Some(info), host),
        None => (None, rest),
    };
    let (hostport, db) = match hostpath.split_once('/') {
        Some((hp, db)) => (hp, db.trim()),
        None => (hostpath, ""),
    };
    let (host, port_text) = if let Some(after_bracket) = hostport.strip_prefix('[') {
        let end = after_bracket
            .find(']')
            .ok_or_else(|| anyhow!("missing ']' in host"))?;
        let host = &after_bracket[..end];
        let port = after_bracket[end + 1..]
            .strip_prefix(':')
            .ok_or_else(|| anyhow!("missing port after host"))?;
        (host.to_string(), port)
    } else if let Some((h, p)) = hostport.rsplit_once(':') {
        (h.to_string(), p)
    } else {
        (hostport.to_string(), "")
    };
    let host = host.trim().to_string();
    if host.is_empty() {
        bail!("missing host");
    }
    if !is_loopback_host(&host) {
        bail!(
            "only localhost connections are allowed (got '{}'); use localhost, 127.0.0.1 or ::1",
            host
        );
    }
    let port: u16 = if port_text.is_empty() {
        let Some(engine) = scheme_engine else {
            bail!("missing port; use e.g. localhost:3306 or a scheme like mysql://");
        };
        engine.default_port()
    } else {
        port_text
            .parse()
            .map_err(|_| anyhow!("invalid port '{}'", port_text))?
    };
    let engine = scheme_engine.or_else(|| Engine::from_port(port)).ok_or_else(|| {
        anyhow!(
            "unsupported database port {}; use 3306 (MySQL), 1433 (SQL Server), 1521 (Oracle), 5432 (PostgreSQL) or 50000 (Db2)",
            port
        )
    })?;

    let (mut user, mut password) = match userinfo {
        Some(info) => match info.split_once(':') {
            Some((u, p)) => (percent_decode(u), percent_decode(p)),
            None => (percent_decode(info), String::new()),
        },
        None => (String::new(), String::new()),
    };
    if user.is_empty() {
        let os_user = env_first(&["NDB_USER", "USER", "USERNAME"]).unwrap_or_default();
        user = match engine {
            Engine::MySql => {
                if os_user.is_empty() {
                    "root".to_string()
                } else {
                    os_user
                }
            }
            Engine::MsSql => "sa".to_string(),
            _ => os_user,
        };
    }
    if password.is_empty() {
        let env_pass = match engine {
            Engine::MySql => env_first(&["NDB_PASSWORD", "MYSQL_PWD"]),
            Engine::Postgres => env_first(&["NDB_PASSWORD", "PGPASSWORD"]),
            Engine::MsSql => env_first(&["NDB_PASSWORD", "MSSQL_PASSWORD"]),
            Engine::Oracle => env_first(&["NDB_PASSWORD", "ORACLE_PASSWORD"]),
            Engine::Db2 => env_first(&["NDB_PASSWORD", "DB2_PASSWORD"]),
        };
        password = env_pass.unwrap_or_default();
    }

    let database = if db.is_empty() {
        match engine {
            Engine::MySql => "mysql".to_string(),
            Engine::Postgres => {
                if user.is_empty() {
                    "postgres".to_string()
                } else {
                    user.clone()
                }
            }
            Engine::MsSql => "master".to_string(),
            Engine::Oracle => bail!(
                "Oracle needs a service name: oracle://user:pass@localhost:1521/FREEPDB1"
            ),
            Engine::Db2 => {
                bail!("Db2 needs a database name: db2://user:pass@localhost:50000/TESTDB")
            }
        }
    } else {
        percent_decode(db)
    };
    if matches!(engine, Engine::Oracle | Engine::Db2) && user.is_empty() {
        bail!(
            "{} needs a user: {}://user:pass@localhost:{}/{}",
            engine.label(),
            engine.scheme(),
            port,
            database
        );
    }

    Ok(RemoteSpec {
        engine,
        host,
        port,
        user,
        password,
        database,
    })
}

enum Conn {
    MySql(mysql::Conn),
    Postgres(postgres::Client),
    MsSql {
        client: tiberius::Client<tokio_util::compat::Compat<tokio::net::TcpStream>>,
        rt: tokio::runtime::Runtime,
    },
    Oracle {
        conn: oracle_rs::Connection,
        rt: tokio::runtime::Runtime,
    },
    Db2 {
        session: justybase_db2::Db2Session,
        rt: tokio::runtime::Runtime,
    },
}

fn async_runtime() -> Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("failed to start async runtime for remote database")
}

pub struct RemoteDb {
    pub spec: RemoteSpec,
    conn: Mutex<Conn>,
}

impl RemoteDb {
    pub fn open(spec: RemoteSpec) -> Result<Self> {
        let conn = match spec.engine {
            Engine::MySql => {
                let opts = mysql::OptsBuilder::new()
                    .ip_or_hostname(Some(spec.host.clone()))
                    .tcp_port(spec.port)
                    .user(Some(spec.user.clone()))
                    .pass(Some(spec.password.clone()))
                    .db_name(Some(spec.database.clone()))
                    .tcp_connect_timeout(Some(Duration::from_secs(5)));
                let conn = mysql::Conn::new(opts)
                    .map_err(|e| anyhow!("MySQL connect failed: {}", e))?;
                Conn::MySql(conn)
            }
            Engine::Postgres => {
                let mut cfg = postgres::Config::new();
                cfg.host(&spec.host)
                    .port(spec.port)
                    .user(&spec.user)
                    .dbname(&spec.database)
                    .connect_timeout(Duration::from_secs(5));
                if !spec.password.is_empty() {
                    cfg.password(&spec.password);
                }
                let client = cfg
                    .connect(postgres::NoTls)
                    .map_err(|e| anyhow!("PostgreSQL connect failed: {}", e))?;
                Conn::Postgres(client)
            }
            Engine::MsSql => {
                use tokio_util::compat::TokioAsyncWriteCompatExt;
                let rt = async_runtime()?;
                let client = rt.block_on(async {
                    let mut config = tiberius::Config::new();
                    config.host(&spec.host);
                    config.port(spec.port);
                    config.database(&spec.database);
                    config.authentication(tiberius::AuthMethod::sql_server(
                        &spec.user,
                        &spec.password,
                    ));
                    config.encryption(tiberius::EncryptionLevel::Off);
                    config.trust_cert();
                    let tcp = tokio::net::TcpStream::connect(config.get_addr()).await?;
                    tcp.set_nodelay(true)?;
                    tiberius::Client::connect(config, tcp.compat_write()).await
                });
                let client = client.map_err(|e| anyhow!("SQL Server connect failed: {}", e))?;
                Conn::MsSql { client, rt }
            }
            Engine::Oracle => {
                let rt = async_runtime()?;
                let config = oracle_rs::Config::new(
                    &spec.host,
                    spec.port,
                    &spec.database,
                    &spec.user,
                    &spec.password,
                );
                let conn = rt
                    .block_on(oracle_rs::Connection::connect_with_config(config))
                    .map_err(|e| anyhow!("Oracle connect failed: {}", e))?;
                Conn::Oracle { conn, rt }
            }
            Engine::Db2 => {
                let rt = async_runtime()?;
                let dsn = format!(
                    "db2://{}:{}@{}:{}/{}",
                    percent_encode(&spec.user),
                    percent_encode(&spec.password),
                    spec.host,
                    spec.port,
                    percent_encode(&spec.database)
                );
                let session = rt
                    .block_on(justybase_db2::Db2Session::connect_dsn(&dsn))
                    .map_err(|e| anyhow!("Db2 connect failed: {}", e))?;
                Conn::Db2 { session, rt }
            }
        };
        Ok(Self {
            spec,
            conn: Mutex::new(conn),
        })
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, Conn> {
        self.conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Run `sql` and collect every row (the caller truncates to its limit).
    fn raw_query(&self, sql: &str) -> Result<QueryResult> {
        let started = Instant::now();
        let mut guard = self.locked();
        let mut result = match &mut *guard {
            Conn::MySql(conn) => {
                use mysql::prelude::Queryable;
                let mut qr = conn
                    .query_iter(sql)
                    .map_err(|e| anyhow!("MySQL query failed: {}", e))?;
                let columns: Vec<String> = qr
                    .columns()
                    .as_ref()
                    .iter()
                    .map(|c| c.name_str().to_string())
                    .collect();
                let mut rows = Vec::new();
                for row in qr.by_ref() {
                    let row = row.map_err(|e| anyhow!("MySQL row read failed: {}", e))?;
                    let vals = (0..row.len())
                        .map(|i| mysql_value(row.as_ref(i)))
                        .collect();
                    rows.push(vals);
                }
                QueryResult {
                    columns,
                    rows,
                    truncated: false,
                    elapsed_ms: 0,
                }
            }
            Conn::Postgres(client) => {
                let messages = client
                    .simple_query(sql)
                    .map_err(|e| anyhow!("PostgreSQL query failed: {}", e))?;
                let mut columns: Vec<String> = Vec::new();
                let mut rows: Vec<Vec<Option<String>>> = Vec::new();
                for message in messages {
                    match message {
                        postgres::SimpleQueryMessage::RowDescription(cols) => {
                            columns = cols.iter().map(|c| c.name().to_string()).collect();
                        }
                        postgres::SimpleQueryMessage::Row(row) => {
                            if columns.is_empty() {
                                columns = row
                                    .columns()
                                    .iter()
                                    .map(|c| c.name().to_string())
                                    .collect();
                            }
                            rows.push(
                                (0..row.len())
                                    .map(|i| row.get(i).map(|s| s.to_string()))
                                    .collect(),
                            );
                        }
                        _ => {}
                    }
                }
                QueryResult {
                    columns,
                    rows,
                    truncated: false,
                    elapsed_ms: 0,
                }
            }
            Conn::MsSql { client, rt } => {
                let outcome = rt.block_on(async {
                    let mut stream = client
                        .simple_query(sql)
                        .await
                        .map_err(|e| anyhow!("SQL Server query failed: {}", e))?;
                    let columns: Vec<String> = stream
                        .columns()
                        .await
                        .map_err(|e| anyhow!("SQL Server metadata failed: {}", e))?
                        .map(|cols| cols.iter().map(|c| c.name().to_string()).collect())
                        .unwrap_or_default();
                    let rows = stream
                        .into_first_result()
                        .await
                        .map_err(|e| anyhow!("SQL Server row read failed: {}", e))?;
                    let out: Vec<Vec<Option<String>>> = rows
                        .into_iter()
                        .map(|row| row.into_iter().map(mssql_value).collect())
                        .collect();
                    Ok::<_, anyhow::Error>((columns, out))
                })?;
                QueryResult {
                    columns: outcome.0,
                    rows: outcome.1,
                    truncated: false,
                    elapsed_ms: 0,
                }
            }
            Conn::Oracle { conn, rt } => {
                let res = rt
                    .block_on(conn.query(sql, &[]))
                    .map_err(|e| anyhow!("Oracle query failed: {}", e))?;
                let columns: Vec<String> = res.columns.iter().map(|c| c.name.clone()).collect();
                let rows: Vec<Vec<Option<String>>> = res
                    .rows
                    .iter()
                    .map(|row| {
                        row.values()
                            .iter()
                            .map(|v| {
                                if v.is_null() {
                                    None
                                } else {
                                    Some(v.to_string())
                                }
                            })
                            .collect()
                    })
                    .collect();
                QueryResult {
                    columns,
                    rows,
                    truncated: false,
                    elapsed_ms: 0,
                }
            }
            Conn::Db2 { session, rt } => {
                let res = rt
                    .block_on(session.query(sql))
                    .map_err(|e| anyhow!("Db2 query failed: {}", e))?;
                let columns: Vec<String> = res.columns.iter().map(|c| c.name.clone()).collect();
                let rows: Vec<Vec<Option<String>>> = res
                    .rows
                    .iter()
                    .map(|row| row.iter().map(db2_value).collect())
                    .collect();
                QueryResult {
                    columns,
                    rows,
                    truncated: false,
                    elapsed_ms: 0,
                }
            }
        };
        result.elapsed_ms = started.elapsed().as_millis();
        Ok(result)
    }

    pub fn query(&self, sql: &str, limit: usize) -> Result<QueryResult> {
        let started = Instant::now();
        let mut result = self.raw_query(sql)?;
        if result.rows.len() > limit {
            result.rows.truncate(limit);
            result.truncated = true;
        }
        result.elapsed_ms = started.elapsed().as_millis();
        Ok(result)
    }

    fn fetch(&self, sql: &str) -> Result<Vec<Vec<Option<String>>>> {
        Ok(self.raw_query(sql)?.rows)
    }

    fn fetch_one(&self, sql: &str) -> Result<Option<Vec<Option<String>>>> {
        Ok(self.raw_query(sql)?.rows.into_iter().next())
    }

    fn engine(&self) -> Engine {
        self.spec.engine
    }

    pub fn tables(&self) -> Result<Vec<TableInfo>> {
        let sql = match self.engine() {
            Engine::MySql => {
                "SELECT TABLE_NAME, TABLE_TYPE FROM information_schema.TABLES \
                 WHERE TABLE_SCHEMA = DATABASE() ORDER BY TABLE_NAME"
                    .to_string()
            }
            Engine::Postgres => {
                "SELECT table_name, table_type FROM information_schema.tables \
                 WHERE table_schema = current_schema() ORDER BY table_name"
                    .to_string()
            }
            Engine::MsSql => {
                "SELECT TABLE_NAME, TABLE_TYPE FROM INFORMATION_SCHEMA.TABLES \
                 WHERE TABLE_SCHEMA = SCHEMA_NAME() ORDER BY TABLE_NAME"
                    .to_string()
            }
            Engine::Oracle => {
                "SELECT TABLE_NAME, 'TABLE' FROM USER_TABLES \
                 UNION ALL SELECT VIEW_NAME, 'VIEW' FROM USER_VIEWS ORDER BY 1"
                    .to_string()
            }
            Engine::Db2 => {
                "SELECT TABNAME, TYPE FROM SYSCAT.TABLES \
                 WHERE TABSCHEMA = CURRENT SCHEMA AND TYPE IN ('T','V') ORDER BY TABNAME"
                    .to_string()
            }
        };
        let raw_tables = self.fetch(&sql)?;

        let count_sql = match self.engine() {
            Engine::MySql => {
                "SELECT TABLE_NAME, COUNT(*) FROM information_schema.COLUMNS \
                 WHERE TABLE_SCHEMA = DATABASE() GROUP BY TABLE_NAME"
            }
            Engine::Postgres => {
                "SELECT table_name, COUNT(*) FROM information_schema.columns \
                 WHERE table_schema = current_schema() GROUP BY table_name"
            }
            Engine::MsSql => {
                "SELECT TABLE_NAME, COUNT(*) FROM INFORMATION_SCHEMA.COLUMNS \
                 WHERE TABLE_SCHEMA = SCHEMA_NAME() GROUP BY TABLE_NAME"
            }
            Engine::Oracle => "SELECT TABLE_NAME, COUNT(*) FROM USER_TAB_COLUMNS GROUP BY TABLE_NAME",
            Engine::Db2 => {
                "SELECT TABNAME, COUNT(*) FROM SYSCAT.COLUMNS \
                 WHERE TABSCHEMA = CURRENT SCHEMA GROUP BY TABNAME"
            }
        };
        let mut col_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        if let Ok(rows) = self.fetch(count_sql) {
            for row in rows {
                let name = cell(&row, 0);
                let count = cell(&row, 1).parse::<usize>().unwrap_or(0);
                col_counts.insert(name.to_lowercase(), count);
            }
        }

        let mut out = Vec::with_capacity(raw_tables.len());
        for row in raw_tables {
            let name = cell(&row, 0);
            let kind_raw = cell(&row, 1).to_uppercase();
            let kind = if kind_raw.contains("VIEW") || kind_raw == "V" {
                "view".to_string()
            } else {
                "table".to_string()
            };
            let columns = col_counts.get(&name.to_lowercase()).copied().unwrap_or(0);
            let rows = self.row_count(&name).unwrap_or(0);
            out.push(TableInfo {
                name,
                kind,
                columns,
                rows,
            });
        }
        Ok(out)
    }

    pub fn columns(&self, table: &str) -> Result<Vec<ColumnInfo>> {
        let lit_table = lit(table);
        let upper_lit = lit(&table.to_uppercase());
        let (sql, pk_sql) = match self.engine() {
            Engine::MySql => (
                format!(
                    "SELECT COLUMN_NAME, COLUMN_TYPE, IS_NULLABLE FROM information_schema.COLUMNS \
                     WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = {} ORDER BY ORDINAL_POSITION",
                    lit_table
                ),
                format!(
                    "SELECT COLUMN_NAME FROM information_schema.KEY_COLUMN_USAGE \
                     WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = {} AND CONSTRAINT_NAME = 'PRIMARY'",
                    lit_table
                ),
            ),
            Engine::Postgres => (
                format!(
                    "SELECT column_name, data_type, is_nullable FROM information_schema.columns \
                     WHERE table_schema = current_schema() AND table_name = {} ORDER BY ordinal_position",
                    lit_table
                ),
                format!(
                    "SELECT kcu.column_name FROM information_schema.table_constraints tc \
                     JOIN information_schema.key_column_usage kcu \
                       ON tc.constraint_name = kcu.constraint_name AND tc.table_schema = kcu.table_schema \
                     WHERE tc.constraint_type = 'PRIMARY KEY' AND tc.table_schema = current_schema() \
                       AND tc.table_name = {} ORDER BY kcu.ordinal_position",
                    lit_table
                ),
            ),
            Engine::MsSql => (
                format!(
                    "SELECT COLUMN_NAME, DATA_TYPE, IS_NULLABLE FROM INFORMATION_SCHEMA.COLUMNS \
                     WHERE TABLE_SCHEMA = SCHEMA_NAME() AND TABLE_NAME = {} ORDER BY ORDINAL_POSITION",
                    lit_table
                ),
                format!(
                    "SELECT kcu.COLUMN_NAME FROM INFORMATION_SCHEMA.TABLE_CONSTRAINTS tc \
                     JOIN INFORMATION_SCHEMA.KEY_COLUMN_USAGE kcu \
                       ON tc.CONSTRAINT_NAME = kcu.CONSTRAINT_NAME AND tc.TABLE_SCHEMA = kcu.TABLE_SCHEMA \
                     WHERE tc.CONSTRAINT_TYPE = 'PRIMARY KEY' AND tc.TABLE_SCHEMA = SCHEMA_NAME() \
                       AND tc.TABLE_NAME = {} ORDER BY kcu.ORDINAL_POSITION",
                    lit_table
                ),
            ),
            Engine::Oracle => (
                format!(
                    "SELECT COLUMN_NAME, DATA_TYPE, NULLABLE FROM USER_TAB_COLUMNS \
                     WHERE TABLE_NAME = {} ORDER BY COLUMN_ID",
                    upper_lit
                ),
                format!(
                    "SELECT cc.COLUMN_NAME FROM USER_CONSTRAINTS c \
                     JOIN USER_CONS_COLUMNS cc ON c.CONSTRAINT_NAME = cc.CONSTRAINT_NAME \
                     WHERE c.CONSTRAINT_TYPE = 'P' AND c.TABLE_NAME = {} ORDER BY cc.POSITION",
                    upper_lit
                ),
            ),
            Engine::Db2 => (
                format!(
                    "SELECT COLNAME, TYPENAME, NULLS FROM SYSCAT.COLUMNS \
                     WHERE TABSCHEMA = CURRENT SCHEMA AND TABNAME = {} ORDER BY COLNO",
                    lit_table
                ),
                format!(
                    "SELECT k.COLNAME FROM SYSCAT.INDEXES i \
                     JOIN SYSCAT.INDEXCOLUSE k ON i.INDSCHEMA = k.INDSCHEMA AND i.INDNAME = k.INDNAME \
                     WHERE i.TABSCHEMA = CURRENT SCHEMA AND i.TABNAME = {} \
                       AND i.UNIQUERULE = 'P' ORDER BY k.COLSEQ",
                    lit_table
                ),
            ),
        };
        let rows = self.fetch(&sql)?;
        let mut pks: std::collections::HashSet<String> = std::collections::HashSet::new();
        if let Ok(pk_rows) = self.fetch(&pk_sql) {
            for row in pk_rows {
                pks.insert(cell(&row, 0).to_lowercase());
            }
        }
        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let name = cell(&row, 0);
            let col_type = cell(&row, 1);
            let flag = cell(&row, 2).to_uppercase();
            let not_null = matches!(flag.as_str(), "NO" | "N");
            let primary_key = pks.contains(&name.to_lowercase());
            out.push(ColumnInfo {
                name,
                col_type,
                not_null,
                primary_key,
            });
        }
        Ok(out)
    }

    pub fn row_count(&self, table: &str) -> Result<usize> {
        let sql = format!(
            "SELECT COUNT(*) FROM {}",
            self.engine().quote_ident(table)
        );
        let row = self
            .fetch_one(&sql)?
            .ok_or_else(|| anyhow!("missing count row"))?;
        Ok(cell(&row, 0).parse().unwrap_or(0))
    }

    pub fn create_sql(&self, table: &str) -> Option<String> {
        if self.engine() == Engine::MySql {
            let sql = format!("SHOW CREATE TABLE {}", self.engine().quote_ident(table));
            if let Ok(Some(row)) = self.fetch_one(&sql) {
                if let Some(create) = row.get(1).cloned().flatten() {
                    return Some(create);
                }
            }
        }
        let columns = self.columns(table).ok()?;
        if columns.is_empty() {
            return None;
        }
        let mut lines = Vec::new();
        for col in &columns {
            let mut line = format!(
                "  {} {}",
                self.engine().quote_ident(&col.name),
                if col.col_type.is_empty() {
                    "TEXT".to_string()
                } else {
                    col.col_type.clone()
                }
            );
            if col.not_null {
                line.push_str(" NOT NULL");
            }
            lines.push(line);
        }
        let keys: Vec<String> = columns
            .iter()
            .filter(|c| c.primary_key)
            .map(|c| self.engine().quote_ident(&c.name))
            .collect();
        if !keys.is_empty() {
            lines.push(format!("  PRIMARY KEY ({})", keys.join(", ")));
        }
        Some(format!(
            "CREATE TABLE {} (\n{}\n);",
            self.engine().quote_ident(table),
            lines.join(",\n")
        ))
    }

    fn index_rows(&self, table: Option<&str>) -> Result<Vec<(String, String, bool, Option<String>)>> {
        let lit_opt = table.map(lit);
        let (sql, sql_col) = match self.engine() {
            Engine::MySql => {
                let filter = lit_opt
                    .as_ref()
                    .map(|l| format!(" AND TABLE_NAME = {}", l))
                    .unwrap_or_default();
                (
                    format!(
                        "SELECT TABLE_NAME, INDEX_NAME, NON_UNIQUE FROM information_schema.STATISTICS \
                         WHERE TABLE_SCHEMA = DATABASE(){} GROUP BY TABLE_NAME, INDEX_NAME, NON_UNIQUE \
                         ORDER BY TABLE_NAME, INDEX_NAME",
                        filter
                    ),
                    None,
                )
            }
            Engine::Postgres => {
                let filter = lit_opt
                    .as_ref()
                    .map(|l| format!(" AND tablename = {}", l))
                    .unwrap_or_default();
                (
                    format!(
                        "SELECT tablename, indexname, indexdef FROM pg_indexes \
                         WHERE schemaname = current_schema(){} ORDER BY tablename, indexname",
                        filter
                    ),
                    Some(true),
                )
            }
            Engine::MsSql => {
                let filter = lit_opt
                    .as_ref()
                    .map(|l| format!(" AND OBJECT_NAME(i.object_id) = {}", l))
                    .unwrap_or_default();
                (
                    format!(
                        "SELECT OBJECT_NAME(i.object_id), i.name, i.is_unique FROM sys.indexes i \
                         WHERE i.name IS NOT NULL{} ORDER BY 1, 2",
                        filter
                    ),
                    None,
                )
            }
            Engine::Oracle => {
                let filter = table
                    .map(|t| format!(" WHERE TABLE_NAME = {}", lit(&t.to_uppercase())))
                    .unwrap_or_default();
                (
                    format!(
                        "SELECT TABLE_NAME, INDEX_NAME, UNIQUENESS FROM USER_INDEXES{} \
                         ORDER BY TABLE_NAME, INDEX_NAME",
                        filter
                    ),
                    None,
                )
            }
            Engine::Db2 => {
                let filter = lit_opt
                    .as_ref()
                    .map(|l| format!(" AND TABNAME = {}", l))
                    .unwrap_or_default();
                (
                    format!(
                        "SELECT TABNAME, INDNAME, UNIQUERULE FROM SYSCAT.INDEXES \
                         WHERE TABSCHEMA = CURRENT SCHEMA{} ORDER BY TABNAME, INDNAME",
                        filter
                    ),
                    None,
                )
            }
        };
        let rows = self.fetch(&sql)?;
        let mut out = Vec::new();
        for row in rows {
            let table_name = cell(&row, 0);
            let name = cell(&row, 1);
            let third = cell(&row, 2);
            let (unique, index_sql) = if sql_col.is_some() {
                (
                    third.to_uppercase().starts_with("CREATE UNIQUE"),
                    Some(third),
                )
            } else {
                let unique = match self.engine() {
                    Engine::MySql => third == "0",
                    Engine::MsSql => third.eq_ignore_ascii_case("true") || third == "1",
                    Engine::Oracle => third.eq_ignore_ascii_case("UNIQUE"),
                    Engine::Db2 => matches!(third.as_str(), "U" | "P"),
                    Engine::Postgres => false,
                };
                (unique, None)
            };
            out.push((table_name, name, unique, index_sql));
        }
        Ok(out)
    }

    pub fn indexes(&self, table: &str) -> Result<Vec<IndexInfo>> {
        Ok(self
            .index_rows(Some(table))?
            .into_iter()
            .map(|(_, name, unique, sql)| IndexInfo {
                name,
                table: table.to_string(),
                unique,
                sql,
            })
            .collect())
    }

    pub fn all_indexes(&self) -> Result<Vec<IndexInfo>> {
        Ok(self
            .index_rows(None)?
            .into_iter()
            .map(|(table, name, unique, sql)| IndexInfo {
                name,
                table,
                unique,
                sql,
            })
            .collect())
    }

    pub fn foreign_keys(&self, table: &str) -> Result<Vec<ForeignKeyInfo>> {
        let lit_table = lit(table);
        let upper_lit = lit(&table.to_uppercase());
        let sql = match self.engine() {
            Engine::MySql => format!(
                "SELECT k.CONSTRAINT_NAME, k.ORDINAL_POSITION, k.REFERENCED_TABLE_NAME, \
                        k.COLUMN_NAME, k.REFERENCED_COLUMN_NAME \
                 FROM information_schema.KEY_COLUMN_USAGE k \
                 WHERE k.TABLE_SCHEMA = DATABASE() AND k.TABLE_NAME = {} \
                   AND k.REFERENCED_TABLE_NAME IS NOT NULL ORDER BY k.CONSTRAINT_NAME, k.ORDINAL_POSITION",
                lit_table
            ),
            Engine::Postgres => format!(
                "SELECT tc.constraint_name, kcu.ordinal_position, ccu.table_name, \
                        kcu.column_name, ccu.column_name \
                 FROM information_schema.table_constraints tc \
                 JOIN information_schema.key_column_usage kcu \
                   ON tc.constraint_name = kcu.constraint_name AND tc.table_schema = kcu.table_schema \
                 JOIN information_schema.constraint_column_usage ccu \
                   ON tc.constraint_name = ccu.constraint_name AND tc.table_schema = ccu.table_schema \
                 WHERE tc.constraint_type = 'FOREIGN KEY' AND tc.table_schema = current_schema() \
                   AND tc.table_name = {} ORDER BY tc.constraint_name, kcu.ordinal_position",
                lit_table
            ),
            Engine::MsSql => format!(
                "SELECT fk.name, fkc.constraint_column_id, OBJECT_NAME(fk.referenced_object_id), \
                        COL_NAME(fkc.parent_object_id, fkc.parent_column_id), \
                        COL_NAME(fkc.referenced_object_id, fkc.referenced_column_id) \
                 FROM sys.foreign_keys fk \
                 JOIN sys.foreign_key_columns fkc ON fk.object_id = fkc.constraint_object_id \
                 WHERE OBJECT_NAME(fk.parent_object_id) = {} \
                 ORDER BY fk.name, fkc.constraint_column_id",
                lit_table
            ),
            Engine::Oracle => format!(
                "SELECT c.CONSTRAINT_NAME, cc.POSITION, r.TABLE_NAME, cc.COLUMN_NAME, rcc.COLUMN_NAME \
                 FROM USER_CONSTRAINTS c \
                 JOIN USER_CONS_COLUMNS cc ON c.CONSTRAINT_NAME = cc.CONSTRAINT_NAME \
                 JOIN USER_CONSTRAINTS r ON c.R_CONSTRAINT_NAME = r.CONSTRAINT_NAME \
                 JOIN USER_CONS_COLUMNS rcc ON r.CONSTRAINT_NAME = rcc.CONSTRAINT_NAME AND rcc.POSITION = cc.POSITION \
                 WHERE c.CONSTRAINT_TYPE = 'R' AND c.TABLE_NAME = {} \
                 ORDER BY c.CONSTRAINT_NAME, cc.POSITION",
                upper_lit
            ),
            Engine::Db2 => format!(
                "SELECT r.CONSTNAME, k.COLSEQ, r.REFTABNAME, k.COLNAME, rk.COLNAME \
                 FROM SYSCAT.REFERENCES r \
                 JOIN SYSCAT.KEYCOLUSE k ON r.TABSCHEMA = k.TABSCHEMA AND r.TABNAME = k.TABNAME \
                   AND r.CONSTNAME = k.CONSTNAME \
                 JOIN SYSCAT.KEYCOLUSE rk ON r.REFTABSCHEMA = rk.TABSCHEMA \
                   AND r.REFTABNAME = rk.TABNAME AND r.REFKEYNAME = rk.CONSTNAME AND rk.COLSEQ = k.COLSEQ \
                 WHERE r.TABSCHEMA = CURRENT SCHEMA AND r.TABNAME = {} \
                 ORDER BY r.CONSTNAME, k.COLSEQ",
                lit_table
            ),
        };
        let rows = self.fetch(&sql)?;
        let mut out = Vec::new();
        for (i, row) in rows.into_iter().enumerate() {
            out.push(ForeignKeyInfo {
                id: i as i64,
                seq: cell(&row, 1).parse::<i64>().unwrap_or(0),
                table: cell(&row, 2),
                from: cell(&row, 3),
                to: cell(&row, 4),
            });
        }
        Ok(out)
    }

    pub fn triggers(&self, table: &str) -> Vec<String> {
        let lit_table = lit(table);
        let upper_lit = lit(&table.to_uppercase());
        let sql = match self.engine() {
            Engine::MySql => format!(
                "SELECT ACTION_STATEMENT FROM information_schema.TRIGGERS \
                 WHERE EVENT_OBJECT_SCHEMA = DATABASE() AND EVENT_OBJECT_TABLE = {} ORDER BY TRIGGER_NAME",
                lit_table
            ),
            Engine::Postgres => format!(
                "SELECT pg_get_triggerdef(t.oid) FROM pg_trigger t \
                 JOIN pg_class c ON t.tgrelid = c.oid \
                 JOIN pg_namespace n ON c.relnamespace = n.oid \
                 WHERE NOT t.tgisinternal AND n.nspname = current_schema() AND c.relname = {} \
                 ORDER BY t.tgname",
                lit_table
            ),
            Engine::MsSql => format!(
                "SELECT m.definition FROM sys.triggers t \
                 JOIN sys.sql_modules m ON t.object_id = m.object_id \
                 WHERE OBJECT_NAME(t.parent_id) = {} ORDER BY t.name",
                lit_table
            ),
            Engine::Oracle => format!(
                "SELECT TRIGGER_NAME || ': ' || TRIGGER_BODY FROM USER_TRIGGERS \
                 WHERE TABLE_NAME = {} ORDER BY TRIGGER_NAME",
                upper_lit
            ),
            Engine::Db2 => format!(
                "SELECT TRIGNAME || ': ' || TEXT FROM SYSCAT.TRIGGERS \
                 WHERE TABSCHEMA = CURRENT SCHEMA AND TABNAME = {} ORDER BY TRIGNAME",
                lit_table
            ),
        };
        self.fetch(&sql)
            .map(|rows| rows.into_iter().map(|row| cell(&row, 0)).collect())
            .unwrap_or_default()
    }

    pub fn info(&self) -> DbInfo {
        let tables = self.tables().unwrap_or_default();
        let table_count = tables.iter().filter(|t| t.kind != "view").count();
        let view_count = tables.iter().filter(|t| t.kind == "view").count();
        let index_count = self.all_indexes().map(|v| v.len()).unwrap_or(0);
        let trigger_sql = match self.engine() {
            Engine::MySql => {
                "SELECT COUNT(*) FROM information_schema.TRIGGERS WHERE TRIGGER_SCHEMA = DATABASE()"
            }
            Engine::Postgres => {
                "SELECT COUNT(*) FROM pg_trigger t JOIN pg_class c ON t.tgrelid = c.oid \
                 JOIN pg_namespace n ON c.relnamespace = n.oid \
                 WHERE NOT t.tgisinternal AND n.nspname = current_schema()"
            }
            Engine::MsSql => "SELECT COUNT(*) FROM sys.triggers",
            Engine::Oracle => "SELECT COUNT(*) FROM USER_TRIGGERS",
            Engine::Db2 => "SELECT COUNT(*) FROM SYSCAT.TRIGGERS WHERE TRIGSCHEMA = CURRENT SCHEMA",
        };
        let trigger_count = self
            .fetch_one(trigger_sql)
            .ok()
            .flatten()
            .and_then(|row| cell(&row, 0).parse::<usize>().ok())
            .unwrap_or(0);
        let version_sql = match self.engine() {
            Engine::MySql => "SELECT VERSION()",
            Engine::Postgres => "SELECT version()",
            Engine::MsSql => "SELECT @@VERSION",
            Engine::Oracle => "SELECT banner FROM v$version WHERE ROWNUM = 1",
            Engine::Db2 => "SELECT SERVICE_LEVEL FROM SYSIBMADM.ENV_INST_INFO",
        };
        let mut version = self
            .fetch_one(version_sql)
            .ok()
            .flatten()
            .map(|row| cell(&row, 0))
            .unwrap_or_default();
        if self.engine() == Engine::Oracle && version.is_empty() {
            version = "Oracle".to_string();
        }
        if self.engine() == Engine::Db2 && version.is_empty() {
            version = "Db2".to_string();
        }
        DbInfo {
            tables: table_count,
            views: view_count,
            indexes: index_count,
            triggers: trigger_count,
            page_size: 0,
            page_count: 0,
            sqlite_version: version,
        }
    }
}

fn cell(row: &[Option<String>], index: usize) -> String {
    row.get(index).cloned().flatten().unwrap_or_default()
}

fn lit(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn mysql_value(value: Option<&mysql::Value>) -> Option<String> {
    use mysql::Value as V;
    match value? {
        V::NULL => None,
        V::Bytes(bytes) => Some(String::from_utf8_lossy(bytes).to_string()),
        V::Int(v) => Some(v.to_string()),
        V::UInt(v) => Some(v.to_string()),
        V::Float(v) => Some(v.to_string()),
        V::Double(v) => Some(v.to_string()),
        V::Date(y, m, d, hh, mm, ss, us) => {
            if *hh == 0 && *mm == 0 && *ss == 0 && *us == 0 {
                Some(format!("{:04}-{:02}-{:02}", y, m, d))
            } else if *us == 0 {
                Some(format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                    y, m, d, hh, mm, ss
                ))
            } else {
                Some(format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:06}",
                    y, m, d, hh, mm, ss, us
                ))
            }
        }
        V::Time(neg, days, hours, minutes, seconds, us) => {
            let sign = if *neg { "-" } else { "" };
            if *us == 0 {
                Some(format!(
                    "{}{} {:02}:{:02}:{:02}",
                    sign, days, hours, minutes, seconds
                ))
            } else {
                Some(format!(
                    "{}{} {:02}:{:02}:{:02}.{:06}",
                    sign, days, hours, minutes, seconds, us
                ))
            }
        }
    }
}

fn mssql_value(data: tiberius::ColumnData<'static>) -> Option<String> {
    use tiberius::ColumnData as D;
    match data {
        D::U8(v) => v.map(|x| x.to_string()),
        D::I16(v) => v.map(|x| x.to_string()),
        D::I32(v) => v.map(|x| x.to_string()),
        D::I64(v) => v.map(|x| x.to_string()),
        D::F32(v) => v.map(|x| x.to_string()),
        D::F64(v) => v.map(|x| x.to_string()),
        D::Bit(v) => v.map(|x| x.to_string()),
        D::String(v) => v.map(|s| s.into_owned()),
        D::Guid(v) => v.map(|g| g.to_string()),
        D::Binary(v) => v.map(|b| format!("<BLOB {} B>", b.len())),
        D::Numeric(v) => v.map(|n| n.to_string()),
        D::Xml(v) => v.map(|x| x.to_string()),
        D::DateTime(v) => v.map(|x| format!("{:?}", x)),
        D::SmallDateTime(v) => v.map(|x| format!("{:?}", x)),
        D::Time(v) => v.map(|x| format!("{:?}", x)),
        D::Date(v) => v.map(|x| format!("{:?}", x)),
        D::DateTime2(v) => v.map(|x| format!("{:?}", x)),
        D::DateTimeOffset(v) => v.map(|x| format!("{:?}", x)),
    }
}

fn db2_value(value: &justybase_db2::Db2Value) -> Option<String> {
    use justybase_db2::Db2Value as V;
    match value {
        V::Null => None,
        V::Boolean(v) => Some(v.to_string()),
        V::Integer(v) => Some(v.to_string()),
        V::Float(v) => Some(v.to_string()),
        V::Decimal(v) => Some(v.clone()),
        V::Text(v) => Some(v.clone()),
        V::Bytes(v) => Some(format!("<BLOB {} B>", v.len())),
        V::Lob(_) | V::ProgressiveLobReference { .. } => Some("<LOB>".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_port_detected_specs() {
        let spec = parse_spec("user:pass@localhost:3306/app").unwrap();
        assert_eq!(spec.engine, Engine::MySql);
        assert_eq!((spec.host.as_str(), spec.port), ("localhost", 3306));
        assert_eq!((spec.user.as_str(), spec.password.as_str()), ("user", "pass"));
        assert_eq!(spec.database, "app");

        let pg = parse_spec("postgres://alice:secret@127.0.0.1:5432/shop").unwrap();
        assert_eq!(pg.engine, Engine::Postgres);

        let ms = parse_spec("mssql://sa:pw@localhost:1433/master").unwrap();
        assert_eq!(ms.engine, Engine::MsSql);

        let ora = parse_spec("oracle://scott:tiger@localhost:1521/FREEPDB1").unwrap();
        assert_eq!(ora.engine, Engine::Oracle);

        let db2 = parse_spec("db2://db2inst1:pw@localhost:50000/TESTDB").unwrap();
        assert_eq!(db2.engine, Engine::Db2);

        // Port alone picks the engine; default database fills in.
        let auto = parse_spec("root@localhost:5432").unwrap();
        assert_eq!(auto.engine, Engine::Postgres);
        assert_eq!(auto.database, "root");
    }

    #[test]
    fn parses_trailing_slash_specs_with_engine_defaults() {
        let mysql = parse_spec("mysql://root:123456@localhost:3306/").unwrap();
        assert_eq!(mysql.engine, Engine::MySql);
        assert_eq!((mysql.user.as_str(), mysql.password.as_str()), ("root", "123456"));
        assert_eq!(mysql.database, "mysql");

        let pg = parse_spec("postgres://user:pass@localhost:5432/").unwrap();
        assert_eq!(pg.engine, Engine::Postgres);
        assert_eq!(pg.database, "user");

        let mysql_user = parse_spec("mysql://user:pass@localhost:3306/").unwrap();
        assert_eq!(mysql_user.engine, Engine::MySql);
        assert_eq!(mysql_user.database, "mysql");

        let ms = parse_spec("mssql://sa:pw@localhost:1433/").unwrap();
        assert_eq!(ms.engine, Engine::MsSql);
        assert_eq!(ms.database, "master");
    }

    #[test]
    fn rejects_non_loopback_and_unknown_ports() {
        assert!(parse_spec("mysql://u:p@10.0.0.5:3306/app").is_err());
        assert!(parse_spec("u:p@localhost:9999/app").is_err());
        assert!(parse_spec("oracle://u:p@localhost:1521").is_err());
        assert!(parse_spec("db2://u:p@localhost:50000").is_err());
        assert!(parse_spec("bogus://u:p@localhost:3306/app").is_err());
    }

    #[test]
    fn id_hides_password_and_roundtrips_through_parser() {
        let spec = parse_spec("mysql://root:s3cret@localhost:3306/app").unwrap();
        let id = spec.id();
        assert!(!id.contains("s3cret"));
        let again = parse_spec(&id).unwrap();
        assert_eq!(again.engine, Engine::MySql);
        assert_eq!((again.user.as_str(), again.database.as_str()), ("root", "app"));
        assert_eq!(again.password, "");
    }

    #[test]
    fn percent_decoding_handles_special_characters() {
        let spec = parse_spec("mysql://u%40x:p%3Aa@localhost:3306/app").unwrap();
        assert_eq!(spec.user, "u@x");
        assert_eq!(spec.password, "p:a");
    }

    #[test]
    fn engine_quoting_matches_dialect() {
        assert_eq!(Engine::MySql.quote_ident("a`b"), "`a``b`");
        assert_eq!(Engine::Postgres.quote_ident("a\"b"), "\"a\"\"b\"");
        assert_eq!(Engine::Oracle.quote_ident("users"), "\"USERS\"");
        assert_eq!(Engine::MsSql.quote_ident("a]b"), "[a]]b]");
    }
}
