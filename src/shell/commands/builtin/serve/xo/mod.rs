//! `serve xo` — space-themed XO (tic-tac-toe family) game server.
//!
//! Same stack as `serve chess`: hand-rolled `TcpListener` HTTP server, JSON
//! API + polling, Vite/React frontend embedded with `rust_embed`, SQLite
//! `xo.db` for settings, and in-memory online rooms with guest cookies.
//!
//! Modes:
//! - `simple`   3×3, 3 in a row
//! - `complex`  5×5, grows outward on edge play, 5 in a row (2P)
//! - `scomplex` complex rules + planets + seeded black holes
//!
//! Local kinds: `pvp`, `bot`, `bot-bot`. Online rooms: 2–4 seats, marks
//! O/X/W/Z, win length simple 2P=3; complex/scomplex 2P=5, 3P=4, 4P=3.

pub(crate) mod bot;
pub(crate) mod engine;
pub(crate) mod online;

use self::bot::{choose_move, Difficulty};
use self::engine::{Game, Mark, Mode, Status};
use super::share::print_share_block;
use super::tunnel::spawn_cloudflared;
use crate::config::{Config, ServeService};
use crate::navigator::Navigator;
use crate::output::{print_error, print_info};
use crate::shell::commands::support::net::http::{json_ok, response_bytes, write_all_retry};
use crate::shell::commands::support::net::tokenize;
use crate::t;
use crate::utils::theme::style::ThemeColorize;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(rust_embed::Embed)]
#[folder = "ntc_xo_web/dist"]
struct XoFrontend;

// ── Settings DB (xo.db) ───────────────────────────────────────────────────

fn xo_db_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ntc")
        .join("xo.db")
}

const SETTING_DEFAULTS: &[(&str, &str)] = &[
    ("sfx.master", "80"),
    ("sfx.fill", "80"),
    ("sfx.win", "80"),
    ("sfx.lose", "80"),
    ("xo.highlight.last", "on"),
    ("xo.highlight.win", "on"),
    ("xo.grid.lines", "on"),
    ("xo.stars.density", "medium"),
    ("xo.animations", "on"),
    ("xo.planet.layers", "4"),
    ("xo.blackhole.rate", "8"),
    ("xo.planet.rate", "10"),
    ("xo.default.mode", "simple"),
    ("xo.players.o", "Player 1"),
    ("xo.players.x", "Player 2"),
];

fn ensure_xo_db_at(path: &Path) -> Result<rusqlite::Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = rusqlite::Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         -- Reserved for a future persistent online phase.
         CREATE TABLE IF NOT EXISTS rooms (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, created_at TEXT DEFAULT (datetime('now')));
         CREATE TABLE IF NOT EXISTS room_players (room_id INTEGER NOT NULL, seat INTEGER NOT NULL, name TEXT NOT NULL DEFAULT '');
         CREATE TABLE IF NOT EXISTS saved_games (key TEXT PRIMARY KEY, state TEXT NOT NULL, updated_at TEXT DEFAULT (datetime('now')))",
    )?;
    for (k, v) in SETTING_DEFAULTS {
        conn.execute(
            "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
            rusqlite::params![k, v],
        )?;
    }
    Ok(conn)
}

fn ensure_xo_db() -> Result<rusqlite::Connection> {
    ensure_xo_db_at(&xo_db_path())
}

pub(crate) fn db_get(db: &rusqlite::Connection, key: &str) -> String {
    db.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        rusqlite::params![key],
        |row| row.get(0),
    )
    .unwrap_or_else(|_| {
        SETTING_DEFAULTS
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
            .unwrap_or_default()
    })
}

fn db_set(db: &rusqlite::Connection, key: &str, value: &str) -> Result<()> {
    db.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        rusqlite::params![key, value],
    )?;
    Ok(())
}

fn lock_db(db: &Arc<Mutex<rusqlite::Connection>>) -> std::sync::MutexGuard<'_, rusqlite::Connection> {
    db.lock().unwrap_or_else(|e| e.into_inner())
}

fn settings_map(db: &Arc<Mutex<rusqlite::Connection>>) -> Value {
    let conn = lock_db(db);
    let mut obj = serde_json::Map::new();
    for (k, _) in SETTING_DEFAULTS {
        obj.insert((*k).to_string(), Value::String(db_get(&conn, k)));
    }
    Value::Object(obj)
}

fn is_setting_key(key: &str) -> bool {
    SETTING_DEFAULTS.iter().any(|(k, _)| *k == key)
}

fn validate_setting(key: &str, value: &str) -> bool {
    if !is_setting_key(key) {
        return false;
    }
    match key {
        "sfx.master" | "sfx.fill" | "sfx.win" | "sfx.lose" => {
            value.parse::<u8>().map(|v| v <= 100).unwrap_or(false)
        }
        "xo.highlight.last" | "xo.highlight.win" | "xo.grid.lines" | "xo.animations" => {
            value == "on" || value == "off"
        }
        "xo.stars.density" => matches!(value, "low" | "medium" | "high"),
        "xo.planet.layers" => matches!(value, "3" | "4" | "5"),
        "xo.blackhole.rate" => value.parse::<u8>().map(|v| v <= 25).unwrap_or(false),
        "xo.planet.rate" => value.parse::<u8>().map(|v| v <= 30).unwrap_or(false),
        "xo.default.mode" => Mode::parse(value).is_some(),
        "xo.players.o" | "xo.players.x" => value.chars().count() <= 20,
        _ => false,
    }
}

fn db_blackhole_rate(db: &Arc<Mutex<rusqlite::Connection>>) -> u8 {
    let conn = lock_db(db);
    db_get(&conn, "xo.blackhole.rate").parse().unwrap_or(8)
}

fn db_planet_layers(db: &Arc<Mutex<rusqlite::Connection>>) -> u8 {
    let conn = lock_db(db);
    db_get(&conn, "xo.planet.layers").parse().unwrap_or(4)
}

fn db_planet_rate(db: &Arc<Mutex<rusqlite::Connection>>) -> u8 {
    let conn = lock_db(db);
    db_get(&conn, "xo.planet.rate").parse().unwrap_or(10)
}

fn db_default_names(db: &Arc<Mutex<rusqlite::Connection>>) -> Vec<String> {
    let conn = lock_db(db);
    vec![db_get(&conn, "xo.players.o"), db_get(&conn, "xo.players.x")]
}

// ── Local session ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LocalKind {
    Pvp,
    Bot,
    BotVsBot,
}

impl LocalKind {
    fn parse(s: &str) -> Option<LocalKind> {
        match s.trim().to_lowercase().as_str() {
            "pvp" | "human" => Some(LocalKind::Pvp),
            "bot" | "ai" => Some(LocalKind::Bot),
            "bot-bot" | "ai-ai" | "botvsbot" => Some(LocalKind::BotVsBot),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            LocalKind::Pvp => "pvp",
            LocalKind::Bot => "bot",
            LocalKind::BotVsBot => "bot-bot",
        }
    }
}

struct LocalSession {
    game: Game,
    kind: LocalKind,
    difficulty: Difficulty,
    bot_seat: Option<usize>,
    names: Vec<String>,
}

fn new_local_session(
    mode: Mode,
    kind: LocalKind,
    difficulty: Difficulty,
    names: Option<Vec<String>>,
    db: &Arc<Mutex<rusqlite::Connection>>,
) -> LocalSession {
    let rate = db_blackhole_rate(db);
    let planet_rate = db_planet_rate(db);
    let layers = db_planet_layers(db);
    let defaults = db_default_names(db);
    let mut names_v = names.unwrap_or_default();
    names_v.retain(|n| !n.trim().is_empty());
    while names_v.len() < 2 {
        let fallback = defaults
            .get(names_v.len())
            .cloned()
            .unwrap_or_else(|| format!("Player {}", names_v.len() + 1));
        names_v.push(fallback);
    }
    names_v.truncate(4);
    let seats = vec![Mark::O, Mark::X];
    let bot_seat = match kind {
        LocalKind::Pvp => None,
        LocalKind::Bot | LocalKind::BotVsBot => Some(1),
    };
    let game = Game::new_with_rates(mode, &seats, rand::random::<u64>(), rate, planet_rate, layers);
    LocalSession {
        game,
        kind,
        difficulty,
        bot_seat,
        names: names_v,
    }
}

fn local_json(s: &LocalSession) -> Value {
    let mut v = s.game.state_json();
    v["kind"] = json!(s.kind.as_str());
    v["difficulty"] = json!(s.difficulty.as_str());
    v["bot_seat"] = json!(s.bot_seat);
    v["names"] = json!(s.names);
    v
}

fn is_bot_turn(s: &LocalSession) -> bool {
    if s.game.status != Status::Playing {
        return false;
    }
    match s.kind {
        LocalKind::Pvp => false,
        LocalKind::Bot => s.bot_seat == Some(s.game.turn),
        LocalKind::BotVsBot => true,
    }
}

fn err_json(status: u16, code: &str, message: &str) -> Vec<u8> {
    response_bytes(
        status,
        "application/json",
        serde_json::to_vec(&json!({"error": code, "message": message})).unwrap_or_default(),
    )
}

fn ok_json(v: &Value) -> Vec<u8> {
    json_ok(serde_json::to_vec(v).unwrap_or_default())
}

fn route_xo_api(
    method: &str,
    path: &str,
    body: &[u8],
    session: &Arc<Mutex<LocalSession>>,
    db: &Arc<Mutex<rusqlite::Connection>>,
) -> Vec<u8> {
    match (method, path) {
        ("GET", "/api/xo/state") => {
            let s = session.lock().unwrap_or_else(|e| e.into_inner());
            ok_json(&local_json(&s))
        }
        ("POST", "/api/xo/new") => {
            let Ok(v) = serde_json::from_slice::<Value>(body) else {
                return err_json(400, "bad_request", "Invalid JSON body");
            };
            let Some(mode) = v.get("mode").and_then(Value::as_str).and_then(Mode::parse) else {
                return err_json(400, "invalid_mode", "mode must be simple, complex or scomplex");
            };
            let kind = v
                .get("kind")
                .and_then(Value::as_str)
                .and_then(LocalKind::parse)
                .unwrap_or(LocalKind::Pvp);
            let difficulty = v
                .get("difficulty")
                .and_then(Value::as_str)
                .and_then(Difficulty::parse)
                .unwrap_or(Difficulty::Medium);
            let names = v.get("names").and_then(Value::as_array).map(|arr| {
                arr.iter()
                    .filter_map(|n| n.as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>()
            });
            let mut guard = session.lock().unwrap_or_else(|e| e.into_inner());
            *guard = new_local_session(mode, kind, difficulty, names, db);
            ok_json(&local_json(&guard))
        }
        ("POST", "/api/xo/move") => {
            let Ok(v) = serde_json::from_slice::<Value>(body) else {
                return err_json(400, "bad_request", "Invalid JSON body");
            };
            let (Some(x), Some(y)) = (
                v.get("x").and_then(Value::as_u64).map(|n| n as usize),
                v.get("y").and_then(Value::as_u64).map(|n| n as usize),
            ) else {
                return err_json(400, "bad_request", "x and y are required");
            };
            let mut guard = session.lock().unwrap_or_else(|e| e.into_inner());
            if guard.kind == LocalKind::BotVsBot {
                return err_json(400, "bot_vs_bot", "Bot vs Bot advances on its own");
            }
            if guard.kind == LocalKind::Bot && guard.bot_seat == Some(guard.game.turn) {
                return err_json(409, "not_your_turn", "It is the bot's turn");
            }
            if let Err(code) = guard.game.play(x, y) {
                let msg = match code {
                    "game_over" => "The game is already over",
                    "out_of_bounds" => "That cell is outside the board",
                    "planet" => "A planet blocks that cell",
                    "black_hole" => "A black hole blocks that cell",
                    "occupied" => "That cell is already taken",
                    _ => "Invalid move",
                };
                return err_json(400, code, msg);
            }
            // Player vs Bot: answer immediately so the client sees both moves.
            if guard.kind == LocalKind::Bot && is_bot_turn(&guard) {
                let mv = choose_move(&guard.game, guard.difficulty);
                if let Some((bx, by)) = mv {
                    let _ = guard.game.play(bx, by);
                }
            }
            ok_json(&local_json(&guard))
        }
        ("POST", "/api/xo/bot-move") => {
            let mut guard = session.lock().unwrap_or_else(|e| e.into_inner());
            if is_bot_turn(&guard) {
                let mv = choose_move(&guard.game, guard.difficulty);
                if let Some((bx, by)) = mv {
                    let _ = guard.game.play(bx, by);
                }
            }
            ok_json(&local_json(&guard))
        }
        ("POST", "/api/xo/undo") => {
            let mut guard = session.lock().unwrap_or_else(|e| e.into_inner());
            if guard.game.undo() && guard.kind == LocalKind::Bot && is_bot_turn(&guard) {
                let _ = guard.game.undo();
            }
            ok_json(&local_json(&guard))
        }
        ("POST", "/api/xo/rematch") => {
            let mut guard = session.lock().unwrap_or_else(|e| e.into_inner());
            let mode = guard.game.mode;
            let kind = guard.kind;
            let difficulty = guard.difficulty;
            let names = guard.names.clone();
            *guard = new_local_session(mode, kind, difficulty, Some(names), db);
            ok_json(&local_json(&guard))
        }
        ("POST", "/api/xo/resign") => {
            let mut guard = session.lock().unwrap_or_else(|e| e.into_inner());
            if guard.game.status != Status::Playing {
                return err_json(409, "game_over", "The game is already over");
            }
            let loser = guard.game.turn;
            let winner = (loser + 1) % guard.game.seats.len();
            guard.game.status = Status::Won;
            guard.game.winner = Some(winner);
            guard.game.win_line = None;
            ok_json(&local_json(&guard))
        }
        ("GET", "/api/xo/settings") => ok_json(&settings_map(db)),
        ("POST", "/api/xo/settings") => {
            let Ok(v) = serde_json::from_slice::<Value>(body) else {
                return err_json(400, "bad_request", "Invalid JSON body");
            };
            let Some(obj) = v.as_object() else {
                return err_json(400, "bad_request", "Expected a JSON object");
            };
            let mut updates: Vec<(String, String)> = Vec::new();
            for (k, val) in obj {
                let sval = match val {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => if *b { "on".to_string() } else { "off".to_string() },
                    _ => return err_json(400, "invalid_setting", "Setting values must be scalars"),
                };
                if !validate_setting(k, &sval) {
                    return err_json(400, "invalid_setting", &format!("Invalid value for {}", k));
                }
                updates.push((k.clone(), sval));
            }
            let conn = lock_db(db);
            for (k, v) in &updates {
                let _ = db_set(&conn, k, v);
            }
            drop(conn);
            ok_json(&settings_map(db))
        }
        _ => err_json(404, "not_found", "Unknown xo endpoint"),
    }
}

// ── HTTP connection handling ──────────────────────────────────────────────

const KEEPALIVE_IDLE_SECS: u64 = 15;
const MAX_BODY_BYTES: usize = 64 * 1024;

fn read_body_capped(reader: &mut BufReader<TcpStream>, len: u64) -> std::io::Result<Option<Vec<u8>>> {
    if len as usize > MAX_BODY_BYTES {
        return Ok(None);
    }
    let mut buf = vec![0u8; len as usize];
    reader.read_exact(&mut buf)?;
    Ok(Some(buf))
}

fn log_access(peer: &str, method: &str, full_path: &str, status: u16) {
    let _ = (peer, method, full_path, status);
}

fn status_of(bytes: &[u8]) -> u16 {
    bytes
        .split(|b| *b == b'\n')
        .next()
        .and_then(|l| {
            String::from_utf8_lossy(l)
                .split_whitespace()
                .nth(1)?
                .parse()
                .ok()
        })
        .unwrap_or(200)
}

pub(crate) fn inject_cookie(resp: Vec<u8>, cookie: &str) -> Vec<u8> {
    if let Some(pos) = find_bytes(&resp, b"\r\n\r\n") {
        let (head, rest) = resp.split_at(pos);
        let mut out = Vec::with_capacity(resp.len() + cookie.len() + 32);
        out.extend_from_slice(head);
        out.extend_from_slice(b"\r\nSet-Cookie: ");
        out.extend_from_slice(cookie.as_bytes());
        out.extend_from_slice(rest);
        out
    } else {
        resp
    }
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn content_type(clean: &str) -> String {
    if clean.ends_with(".wav") {
        "audio/wav".to_string()
    } else if clean.ends_with(".svg") {
        "image/svg+xml".to_string()
    } else {
        mime_guess::from_path(clean)
            .first_or_octet_stream()
            .to_string()
    }
}

fn serve_static(path: &str, web_dir: &Option<PathBuf>, is_head: bool) -> Vec<u8> {
    let clean = if path == "/" {
        "index.html"
    } else {
        path.trim_start_matches('/')
    };

    let mut hit: Option<(Vec<u8>, String)> = None;
    if let Some(dir) = web_dir {
        let fp = dir.join(clean);
        if fp.is_file() {
            if let Ok(d) = std::fs::read(&fp) {
                hit = Some((d, content_type(clean)));
            }
        }
    }
    if hit.is_none() {
        if let Some(f) = XoFrontend::get(clean) {
            hit = Some((f.data.to_vec(), content_type(clean)));
        }
    }
    // SPA fallback: unknown non-asset paths serve the app shell.
    if hit.is_none() && !clean.contains('.') {
        if let Some(f) = XoFrontend::get("index.html") {
            hit = Some((f.data.to_vec(), "text/html; charset=utf-8".to_string()));
        }
    }
    match hit {
        Some((data, ct)) => {
            if is_head {
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                    ct,
                    data.len()
                )
                .into_bytes()
            } else {
                response_bytes(200, &ct, data)
            }
        }
        None => response_bytes(404, "text/plain", b"404 Not Found".to_vec()),
    }
}

fn handle_xo_connection(
    stream: TcpStream,
    session: Arc<Mutex<LocalSession>>,
    db: Arc<Mutex<rusqlite::Connection>>,
    web: Option<PathBuf>,
    shutdown: Arc<AtomicBool>,
    online: Option<Arc<self::online::OnlineState>>,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(KEEPALIVE_IDLE_SECS)));
    let peer = stream
        .peer_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "-".to_string());
    let mut reader = BufReader::new(stream);

    let mut request_line = String::new();
    match reader.read_line(&mut request_line) {
        Ok(0) | Err(_) => return,
        Ok(_) => {}
    }
    let request_line = request_line.trim().to_string();
    if request_line.is_empty() {
        return;
    }
    let parts: Vec<&str> = request_line.splitn(3, ' ').collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0].to_string();
    let full_path = parts[1].to_string();
    let (path, query) = full_path
        .split_once('?')
        .unwrap_or((full_path.as_str(), ""));
    let path = path.to_string();
    let query = query.to_string();

    let mut content_length: u64 = 0;
    let mut cookie: Option<String> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() {
            return;
        }
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            } else if k.trim().eq_ignore_ascii_case("cookie") {
                cookie = Some(v.trim().to_string());
            }
        }
    }

    let mut body = Vec::new();
    if method == "POST" {
        match read_body_capped(&mut reader, content_length) {
            Ok(Some(b)) => body = b,
            Ok(None) => {
                let resp = err_json(413, "too_large", "Payload Too Large");
                let _ = write_all_retry(reader.get_mut(), &resp);
                log_access(&peer, &method, &full_path, 413);
                return;
            }
            Err(_) => {
                let resp = err_json(400, "bad_request", "Bad Request");
                let _ = write_all_retry(reader.get_mut(), &resp);
                log_access(&peer, &method, &full_path, 400);
                return;
            }
        }
    }

    if shutdown.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }

    let bytes = if path.starts_with("/api/online/") {
        match &online {
            Some(state) => {
                let req = self::online::OnlineRequest {
                    method: &method,
                    path: &path,
                    query: &query,
                    body: &body,
                    cookie: cookie.as_deref(),
                    state,
                };
                let resp = self::online::route_api(req);
                match resp.cookie {
                    Some(line) => inject_cookie(resp.bytes, &line),
                    None => resp.bytes,
                }
            }
            None => err_json(404, "online_disabled", "Online mode is disabled (start with --online)"),
        }
    } else if path.starts_with("/api/xo/") {
        route_xo_api(&method, &path, &body, &session, &db)
    } else if method != "GET" && method != "HEAD" {
        response_bytes(405, "text/plain", b"405 Method Not Allowed".to_vec())
    } else {
        let is_head = method == "HEAD";
        serve_static(&path, &web, is_head)
    };

    let status = status_of(&bytes);
    let _ = write_all_retry(reader.get_mut(), &bytes);
    log_access(&peer, &method, &full_path, status);
}

// ── CLI ───────────────────────────────────────────────────────────────────

fn print_xo_help() {
    println!("{}", t!("cmd.serve.xo_title").bold());
    println!();
    println!("{}", t!("cmd.serve.usage_title").cyan().bold());
    println!("  {}", t!("cmd.serve.xo_usage"));
    println!();
    println!("{}", t!("cmd.serve.options_title").cyan().bold());
    println!("  {}", t!("cmd.serve.help_port"));
    println!("  {}", t!("cmd.serve.help_bind"));
    println!("  {}", t!("cmd.serve.help_tunnel"));
    println!("  {}", t!("cmd.serve.help_share"));
    println!("  {}", t!("cmd.serve.help_online"));
    println!("  {}", t!("cmd.serve.help_qr"));
    println!("  {}", t!("cmd.serve.help_no_qr"));
    println!("  {}", t!("cmd.serve.help_web_dir"));
    println!("  {}", t!("cmd.serve.help_help"));
    println!();
    println!("{}", t!("cmd.serve.examples_title").cyan().bold());
    println!("  {}", t!("cmd.serve.example_xo_default"));
    println!("  {}", t!("cmd.serve.example_xo_port"));
    println!("  {}", t!("cmd.serve.example_xo_online"));
}

pub fn cmd_serve_xo(args: &str, _nav: &mut Navigator) -> Result<bool> {
    let tokens = tokenize(args);
    if crate::shell::commands::support::args::is_help_request(&tokens) {
        print_xo_help();
        return Ok(false);
    }

    let mut port = Config::global_get_serve_port(ServeService::Xo);
    let mut bind = Config::global_get_serve_bind(ServeService::Xo);
    let mut use_tunnel = false;
    let mut share_mode = false;
    let mut share_path: Option<String> = None;
    let mut no_qr = false;
    let mut want_qr = false;
    let mut web_dir = String::new();
    let mut online = false;

    let mut i = 0;
    while i < tokens.len() {
        match tokens[i].as_str() {
            "help" | "--help" | "-h" => {
                print_xo_help();
                return Ok(false);
            }
            "-p" | "--port" => {
                i += 1;
                port = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_port")))?
                    .parse()
                    .map_err(|_| anyhow::anyhow!("{}", t!("cmd.serve.invalid_port")))?;
            }
            "-b" | "--bind" => {
                i += 1;
                bind = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_bind")))?
                    .clone();
            }
            "-t" | "--tunnel" => use_tunnel = true,
            "--online" => online = true,
            "--share" => {
                share_mode = true;
                if let Some(next) = tokens.get(i + 1) {
                    if !next.starts_with('-') {
                        share_path = Some(next.clone());
                        i += 1;
                    }
                }
            }
            "--qr" => {
                want_qr = true;
                share_mode = true;
            }
            "--no-qr" => no_qr = true,
            "-w" | "--web-dir" => {
                i += 1;
                web_dir = tokens
                    .get(i)
                    .ok_or_else(|| anyhow::anyhow!("{}", t!("cmd.serve.missing_dir")))?
                    .clone();
            }
            "--auth" => {
                anyhow::bail!("{}", t!("cmd.serve.xo_no_auth"));
            }
            "--spa" => {
                anyhow::bail!(
                    "{} (`serve xo` is always an SPA)",
                    t!("cmd.serve.unknown_option", tokens[i])
                );
            }
            "--" => break,
            other => {
                if let Ok(p) = other.parse::<u16>() {
                    port = p;
                } else {
                    anyhow::bail!("{}", t!("cmd.serve.unknown_option", other));
                }
            }
        }
        i += 1;
    }

    let db = Arc::new(Mutex::new(ensure_xo_db()?));
    let default_mode = {
        let conn = lock_db(&db);
        Mode::parse(&db_get(&conn, "xo.default.mode")).unwrap_or(Mode::Simple)
    };
    let session = Arc::new(Mutex::new(new_local_session(
        default_mode,
        LocalKind::Pvp,
        Difficulty::Medium,
        None,
        &db,
    )));
    let online_state = if online {
        let state = Arc::new(self::online::OnlineState::new(db.clone())?);
        let janitor = state.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(1));
            janitor.janitor();
        });
        Some(state)
    } else {
        None
    };

    let addr = format!("{}:{}", bind, port);
    let listener = TcpListener::bind(&addr).context(format!("Bind to {}", addr))?;
    print_info(&format!(
        "{} ({})",
        t!("cmd.serve.xo_serving"),
        format!("http://{}", addr).cyan()
    ));
    if share_mode {
        print_share_block(port, &bind, share_path.as_deref(), !no_qr || want_qr);
    }
    if use_tunnel {
        spawn_cloudflared(port);
    }

    let shutdown = Arc::new(AtomicBool::new(false));
    crate::shell::commands::init_ctrlc_handler();
    crate::shell::commands::register_shutdown_flag(shutdown.clone());
    listener.set_nonblocking(true)?;

    let web = if web_dir.is_empty() {
        None
    } else {
        Some(PathBuf::from(web_dir))
    };
    while !shutdown.load(std::sync::atomic::Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let session = session.clone();
                let db = db.clone();
                let web = web.clone();
                let shutdown = shutdown.clone();
                let online_state = online_state.clone();
                std::thread::spawn(move || {
                    handle_xo_connection(stream, session, db, web, shutdown, online_state)
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => print_error(&format!("Accept: {}", e)),
        }
    }
    print_info(&t!("cmd.serve.stopped"));
    crate::shell::commands::unregister_shutdown_flag(&shutdown);
    crate::shell::commands::init_ctrlc_handler();
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> Arc<Mutex<rusqlite::Connection>> {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        )
        .unwrap();
        for (k, v) in SETTING_DEFAULTS {
            conn.execute(
                "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
                rusqlite::params![k, v],
            )
            .unwrap();
        }
        Arc::new(Mutex::new(conn))
    }

    fn parse_resp(bytes: &[u8]) -> (u16, Value) {
        let text = String::from_utf8_lossy(bytes);
        let status: u16 = text
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let body = text.split("\r\n\r\n").nth(1).unwrap_or("{}");
        (status, serde_json::from_str(body).unwrap_or(Value::Null))
    }

    #[test]
    fn local_routes_play_and_grow() {
        let db = test_db();
        let session = Arc::new(Mutex::new(new_local_session(
            Mode::Complex,
            LocalKind::Pvp,
            Difficulty::Medium,
            None,
            &db,
        )));
        let (st, v) = parse_resp(&route_xo_api(
            "POST",
            "/api/xo/new",
            br#"{"mode":"complex","kind":"pvp"}"#,
            &session,
            &db,
        ));
        assert_eq!(st, 200);
        assert_eq!(v["mode"], "complex");
        assert_eq!(v["width"], 5);
        let (st, v) = parse_resp(&route_xo_api(
            "POST",
            "/api/xo/move",
            br#"{"x":0,"y":0}"#,
            &session,
            &db,
        ));
        assert_eq!(st, 200);
        assert_eq!(v["width"], 6);
        assert_eq!(v["height"], 6);
        assert_eq!(v["history"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn local_bot_answers_human_move() {
        let db = test_db();
        let session = Arc::new(Mutex::new(new_local_session(
            Mode::Simple,
            LocalKind::Bot,
            Difficulty::Medium,
            None,
            &db,
        )));
        let (st, v) = parse_resp(&route_xo_api(
            "POST",
            "/api/xo/move",
            br#"{"x":1,"y":1}"#,
            &session,
            &db,
        ));
        assert_eq!(st, 200);
        assert_eq!(v["history"].as_array().unwrap().len(), 2);
        assert_eq!(v["kind"], "bot");
    }

    #[test]
    fn settings_roundtrip_and_validation() {
        let db = test_db();
        let session = Arc::new(Mutex::new(new_local_session(
            Mode::Simple,
            LocalKind::Pvp,
            Difficulty::Medium,
            None,
            &db,
        )));
        let (st, v) = parse_resp(&route_xo_api(
            "POST",
            "/api/xo/settings",
            br#"{"sfx.fill":"55","xo.stars.density":"high"}"#,
            &session,
            &db,
        ));
        assert_eq!(st, 200);
        assert_eq!(v["sfx.fill"], "55");
        assert_eq!(v["xo.stars.density"], "high");
        let (st, _) = parse_resp(&route_xo_api(
            "POST",
            "/api/xo/settings",
            br#"{"xo.planet.layers":"9"}"#,
            &session,
            &db,
        ));
        assert_eq!(st, 400);
    }

    #[test]
    fn static_serves_embedded_index_and_sound() {
        let idx = serve_static("/", &None, false);
        assert_eq!(status_of(&idx), 200);
        let wav = serve_static("/sound/fill.wav", &None, false);
        assert_eq!(status_of(&wav), 200);
        assert!(find_bytes(&wav, b"audio/wav").is_some());
    }
}
