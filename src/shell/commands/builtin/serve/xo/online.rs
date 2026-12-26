//! Online XO rooms for `ntc serve xo --online`.
//!
//! Mirrors `serve chess --online` (guest cookie, in-memory rooms, optional
//! Argon2id room password, janitor, REST + polling) but seats up to 4
//! players. Marks are assigned in join order O, X, W, Z and the win length
//! follows the mode and final seat count:
//! - simple: 2P → 3 (3×3)
//! - complex / scomplex: 2P → 5, 3P → 4, 4P → 3

use super::engine::{Game, Mark, Mode, Status};
use super::{db_blackhole_rate, db_planet_layers, db_planet_rate};
use crate::shell::commands::support::net::http::{json_ok, parse_query, response_bytes};
use argon2::{Algorithm, Argon2, Params, Version};
use rusqlite::Connection;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const GUEST_COOKIE: &str = "ntc_xo_online";
const MAX_ROOMS: usize = 200;
const MAX_GUESTS: usize = 500;
const GUEST_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const WAITING_TTL: Duration = Duration::from_secs(15 * 60);
const FINISHED_TTL: Duration = Duration::from_secs(10 * 60);
const CONNECTED_WINDOW: Duration = Duration::from_secs(15);
const ROOM_NAME_MAX: usize = 40;
const GUEST_NAME_MAX: usize = 20;
const PASSWORD_MIN: usize = 4;
const PASSWORD_MAX: usize = 64;

const ARGON_M_COST: u32 = 19 * 1024;
const ARGON_T_COST: u32 = 2;
const ARGON_P_COST: u32 = 1;

pub struct OnlineRequest<'a> {
    pub method: &'a str,
    pub path: &'a str,
    pub query: &'a str,
    pub body: &'a [u8],
    pub cookie: Option<&'a str>,
    pub state: &'a Arc<OnlineState>,
}

#[derive(Debug)]
pub struct OnlineResponse {
    pub bytes: Vec<u8>,
    pub cookie: Option<String>,
}

fn ok(v: Value) -> OnlineResponse {
    OnlineResponse {
        bytes: json_ok(serde_json::to_vec(&v).unwrap_or_default()),
        cookie: None,
    }
}

fn err(status: u16, code: &str, message: &str) -> OnlineResponse {
    OnlineResponse {
        bytes: response_bytes(
            status,
            "application/json",
            serde_json::to_vec(&json!({"error": code, "message": message})).unwrap_or_default(),
        ),
        cookie: None,
    }
}

// ── Password hashing (Argon2id, same parameters as chess online) ─────────

fn hash_password(password: &str) -> Result<String, OnlineResponse> {
    if !(PASSWORD_MIN..=PASSWORD_MAX).contains(&password.chars().count()) {
        return Err(err(400, "invalid_password", "Room password must be 4-64 characters"));
    }
    let params = Params::new(ARGON_M_COST, ARGON_T_COST, ARGON_P_COST, Some(32))
        .map_err(|_| err(500, "hash_failed", "Could not secure the password"))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let salt: [u8; 16] = rand::random();
    let mut out = [0u8; 32];
    argon
        .hash_password_into(password.as_bytes(), &salt, &mut out)
        .map_err(|_| err(500, "hash_failed", "Could not secure the password"))?;
    Ok(format!("argon2id${}${}", hex::encode(salt), hex::encode(out)))
}

fn verify_password(password: &str, encoded: &str) -> bool {
    let mut parts = encoded.split('$');
    if parts.next() != Some("argon2id") {
        return false;
    }
    let (Some(salt_hex), Some(hash_hex)) = (parts.next(), parts.next()) else {
        return false;
    };
    let (Ok(salt), Ok(want)) = (hex::decode(salt_hex), hex::decode(hash_hex)) else {
        return false;
    };
    let Ok(params) = Params::new(ARGON_M_COST, ARGON_T_COST, ARGON_P_COST, Some(want.len())) else {
        return false;
    };
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut got = vec![0u8; want.len()];
    if argon
        .hash_password_into(password.as_bytes(), &salt, &mut got)
        .is_err()
    {
        return false;
    }
    got.len() == want.len()
        && got
            .iter()
            .zip(want.iter())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn new_token() -> String {
    let n: u128 = rand::random();
    format!("{:032x}", n)
}

fn new_room_id() -> String {
    let n: u32 = rand::random();
    format!("{:08x}", n)
}

fn valid_token(token: &str) -> bool {
    token.len() == 32 && token.bytes().all(|b| b.is_ascii_hexdigit())
}

fn cookie_token(header: &str) -> Option<String> {
    for part in header.split(';') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix(&format!("{}=", GUEST_COOKIE)) {
            if valid_token(v) {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn guest_cookie(token: &str) -> String {
    format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
        GUEST_COOKIE,
        token,
        30 * 24 * 60 * 60
    )
}

fn clear_cookie() -> String {
    format!("{}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax", GUEST_COOKIE)
}

fn clean_room_name(raw: &str) -> Option<String> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > ROOM_NAME_MAX {
        return None;
    }
    if name.chars().any(|c| c.is_control()) {
        return None;
    }
    Some(name.to_string())
}

fn clean_guest_name(raw: &str) -> Option<String> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > GUEST_NAME_MAX {
        return None;
    }
    if name.chars().any(|c| c.is_control()) {
        return None;
    }
    Some(name.to_string())
}

// ── State ─────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct Guest {
    name: String,
    last_seen: Instant,
}

#[derive(Clone)]
struct Player {
    token_hash: String,
    name: String,
    seat: usize,
    last_seen: Instant,
}

impl Player {
    fn mark(&self) -> Mark {
        Mark::all()[self.seat.min(3)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoomStatus {
    Waiting,
    Playing,
    Finished,
}

impl RoomStatus {
    fn as_str(self) -> &'static str {
        match self {
            RoomStatus::Waiting => "waiting",
            RoomStatus::Playing => "playing",
            RoomStatus::Finished => "finished",
        }
    }
}

struct Room {
    id: String,
    name: String,
    name_lower: String,
    password: Option<String>,
    mode: Mode,
    max_players: usize,
    host: String,
    players: Vec<Player>,
    game: Option<Game>,
    status: RoomStatus,
    created_at: Instant,
    finished_at: Option<Instant>,
    last_activity: Instant,
}

impl Room {
    fn summary_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "mode": self.mode.as_str(),
            "max_players": self.max_players,
            "players": self.players.len(),
            "status": self.status.as_str(),
            "has_password": self.password.is_some(),
        })
    }

    fn players_json(&self) -> Value {
        json!(self
            .players
            .iter()
            .map(|p| json!({
                "name": p.name,
                "mark": p.mark().as_str(),
                "seat": p.seat,
                "host": p.token_hash == self.host,
                "connected": p.last_seen.elapsed() <= CONNECTED_WINDOW,
            }))
            .collect::<Vec<_>>())
    }

    fn you_json(&self, token_hash: &str) -> Value {
        match self.players.iter().find(|p| p.token_hash == token_hash) {
            Some(p) => json!({"seat": p.seat, "mark": p.mark().as_str()}),
            None => Value::Null,
        }
    }
}

struct Inner {
    guests: HashMap<String, Guest>,
    rooms: HashMap<String, Room>,
    room_names: HashMap<String, String>,
}

pub struct OnlineState {
    db: Arc<Mutex<Connection>>,
    inner: Mutex<Inner>,
}

impl OnlineState {
    pub fn new(db: Arc<Mutex<Connection>>) -> anyhow::Result<Self> {
        Ok(OnlineState {
            db,
            inner: Mutex::new(Inner {
                guests: HashMap::new(),
                rooms: HashMap::new(),
                room_names: HashMap::new(),
            }),
        })
    }

    pub fn janitor(&self) {
        let mut inner = lock(&self.inner);
        let now = Instant::now();
        let dead_rooms: Vec<String> = inner
            .rooms
            .values()
            .filter(|r| match r.status {
                RoomStatus::Waiting => now.duration_since(r.last_activity) > WAITING_TTL,
                RoomStatus::Finished => r
                    .finished_at
                    .map(|t| now.duration_since(t) > FINISHED_TTL)
                    .unwrap_or(true),
                RoomStatus::Playing => false,
            })
            .map(|r| r.id.clone())
            .collect();
        for id in dead_rooms {
            if let Some(r) = inner.rooms.remove(&id) {
                inner.room_names.remove(&r.name_lower);
            }
        }
        inner.guests.retain(|_, g| g.last_seen.elapsed() < GUEST_TTL);
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn leave_other_rooms(inner: &mut Inner, token_hash: &str, keep: Option<&str>) {
    let ids: Vec<String> = inner
        .rooms
        .values()
        .filter(|r| r.id != keep.unwrap_or("") && r.players.iter().any(|p| p.token_hash == token_hash))
        .map(|r| r.id.clone())
        .collect();
    for id in ids {
        remove_player(inner, &id, token_hash);
    }
}

fn remove_player(inner: &mut Inner, room_id: &str, token_hash: &str) {
    let mut remove_room = false;
    if let Some(room) = inner.rooms.get_mut(room_id) {
        room.players.retain(|p| p.token_hash != token_hash);
        // Re-seat remaining players so marks stay O, X, W, Z in order.
        for (i, p) in room.players.iter_mut().enumerate() {
            p.seat = i;
        }
        room.last_activity = Instant::now();
        if room.players.is_empty() {
            remove_room = true;
        } else {
            if room.host == token_hash {
                room.host = room.players[0].token_hash.clone();
            }
            if room.status == RoomStatus::Playing {
                room.status = RoomStatus::Finished;
                room.finished_at = Some(Instant::now());
            }
        }
    }
    if remove_room {
        if let Some(room) = inner.rooms.remove(room_id) {
            inner.room_names.remove(&room.name_lower);
        }
    }
}

fn parse_body(body: &[u8]) -> Option<Value> {
    serde_json::from_slice::<Value>(body).ok()
}

fn room_id_from_path(path: &str) -> Option<(&str, Option<&str>)> {
    let rest = path.strip_prefix("/api/online/rooms/")?;
    if rest.is_empty() {
        return None;
    }
    match rest.split_once('/') {
        Some((id, action)) => Some((id, Some(action))),
        None => Some((rest, None)),
    }
}

fn state_payload(room: &Room, token_hash: &str) -> Value {
    json!({
        "room": room.summary_json(),
        "players": room.players_json(),
        "you": room.you_json(token_hash),
        "state": room.game.as_ref().map(|g| g.state_json()),
    })
}

pub fn route_api(req: OnlineRequest<'_>) -> OnlineResponse {
    let token = req.cookie.and_then(cookie_token);
    let hash = token.as_deref().map(token_hash);
    let mut inner = lock(&req.state.inner);

    // Touch the guest so the connected window stays fresh.
    if let Some(h) = &hash {
        if let Some(g) = inner.guests.get_mut(h) {
            g.last_seen = Instant::now();
        }
    }
    let is_guest = hash
        .as_ref()
        .map(|h| inner.guests.contains_key(h))
        .unwrap_or(false);
    let guest_name = hash
        .as_ref()
        .and_then(|h| inner.guests.get(h))
        .map(|g| g.name.clone());

    match (req.method, req.path) {
        ("GET", "/api/online/info") => ok(json!({
            "online": true,
            "max_rooms": MAX_ROOMS,
        })),
        ("GET", "/api/online/me") => {
            let room = hash.as_ref().and_then(|h| {
                inner
                    .rooms
                    .values()
                    .find(|r| r.players.iter().any(|p| &p.token_hash == h) && r.status != RoomStatus::Finished)
                    .map(|r| json!({"id": r.id, "name": r.name}))
            });
            ok(json!({
                "guest": guest_name.map(|n| json!({"name": n})),
                "room": room,
            }))
        }
        ("POST", "/api/online/login") => {
            let Some(body) = parse_body(req.body) else {
                return err(400, "bad_request", "Invalid JSON body");
            };
            let Some(name) = body
                .get("name")
                .and_then(Value::as_str)
                .and_then(clean_guest_name)
            else {
                return err(400, "invalid_name", "Name must be 1-20 characters");
            };
            if !is_guest && inner.guests.len() >= MAX_GUESTS {
                inner.guests.retain(|_, g| g.last_seen.elapsed() < GUEST_TTL);
            }
            let new_tok = new_token();
            let new_hash = token_hash(&new_tok);
            if let Some(h) = &hash {
                if let Some(g) = inner.guests.get_mut(h) {
                    g.name = name.clone();
                    g.last_seen = Instant::now();
                    for r in inner.rooms.values_mut() {
                        for p in r.players.iter_mut() {
                            if &p.token_hash == h {
                                p.name = name.clone();
                            }
                        }
                    }
                    return OnlineResponse {
                        bytes: json_ok(serde_json::to_vec(&json!({"guest": {"name": name}})).unwrap_or_default()),
                        cookie: None,
                    };
                }
            }
            inner.guests.insert(
                new_hash,
                Guest {
                    name: name.clone(),
                    last_seen: Instant::now(),
                },
            );
            OnlineResponse {
                bytes: json_ok(serde_json::to_vec(&json!({"guest": {"name": name}})).unwrap_or_default()),
                cookie: Some(guest_cookie(&new_tok)),
            }
        }
        ("POST", "/api/online/logout") => {
            if let Some(h) = &hash {
                leave_other_rooms(&mut inner, h, None);
                inner.guests.remove(h);
            }
            OnlineResponse {
                bytes: json_ok(br#"{"ok":true}"#.to_vec()),
                cookie: Some(clear_cookie()),
            }
        }
        ("GET", "/api/online/rooms") => {
            let q = parse_query(req.query);
            let filter = q.get("q").map(|s| s.to_lowercase()).unwrap_or_default();
            let mut rooms: Vec<&Room> = inner
                .rooms
                .values()
                .filter(|r| r.status != RoomStatus::Finished)
                .filter(|r| filter.is_empty() || r.name_lower.contains(&filter))
                .collect();
            rooms.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            let list: Vec<Value> = rooms.iter().map(|r| r.summary_json()).collect();
            ok(json!({"rooms": list, "count": list.len()}))
        }
        ("POST", "/api/online/rooms") => {
            if !is_guest {
                return err(401, "not_logged_in", "Choose a guest name first");
            }
            let Some(h) = &hash else {
                return err(401, "not_logged_in", "Choose a guest name first");
            };
            let Some(body) = parse_body(req.body) else {
                return err(400, "bad_request", "Invalid JSON body");
            };
            let Some(name) = body.get("name").and_then(Value::as_str).and_then(clean_room_name) else {
                return err(400, "invalid_name", "Room name must be 1-40 characters");
            };
            let Some(mode) = body.get("mode").and_then(Value::as_str).and_then(Mode::parse) else {
                return err(400, "invalid_mode", "mode must be simple, complex or scomplex");
            };
            let mut max_players = body
                .get("max_players")
                .and_then(Value::as_u64)
                .unwrap_or(2) as usize;
            if mode == Mode::Simple {
                max_players = 2;
            }
            if !(2..=4).contains(&max_players) {
                return err(400, "invalid_seats", "max_players must be 2-4");
            }
            let password = match body.get("password").and_then(Value::as_str) {
                Some(p) if !p.is_empty() => match hash_password(p) {
                    Ok(hp) => Some(hp),
                    Err(e) => return e,
                },
                _ => None,
            };
            let lower = name.to_lowercase();
            if inner.room_names.contains_key(&lower) {
                return err(409, "name_taken", "That room name is already in use");
            }
            if inner.rooms.len() >= MAX_ROOMS {
                return err(409, "room_limit", "The server has reached its room limit");
            }
            leave_other_rooms(&mut inner, h, None);
            let mut id = new_room_id();
            while inner.rooms.contains_key(&id) {
                id = new_room_id();
            }
            let host_name = guest_name.clone().unwrap_or_else(|| "Player".into());
            let room = Room {
                id: id.clone(),
                name: name.clone(),
                name_lower: lower.clone(),
                password,
                mode,
                max_players,
                host: h.clone(),
                players: vec![Player {
                    token_hash: h.clone(),
                    name: host_name,
                    seat: 0,
                    last_seen: Instant::now(),
                }],
                game: None,
                status: RoomStatus::Waiting,
                created_at: Instant::now(),
                finished_at: None,
                last_activity: Instant::now(),
            };
            let summary = room.summary_json();
            inner.rooms.insert(id.clone(), room);
            inner.room_names.insert(lower, id);
            ok(json!({"room": summary}))
        }
        ("POST", "/api/online/quick-join") => {
            if !is_guest {
                return err(401, "not_logged_in", "Choose a guest name first");
            }
            let Some(h) = &hash else {
                return err(401, "not_logged_in", "Choose a guest name first");
            };
            let pick = inner
                .rooms
                .values()
                .filter(|r| {
                    r.status == RoomStatus::Waiting
                        && r.players.len() < r.max_players
                        && r.password.is_none()
                        && !r.players.iter().any(|p| &p.token_hash == h)
                })
                .min_by_key(|r| r.created_at)
                .map(|r| r.id.clone());
            let Some(id) = pick else {
                return err(404, "no_room", "No joinable room available");
            };
            leave_other_rooms(&mut inner, h, Some(&id));
            let name = guest_name.unwrap_or_else(|| "Player".into());
            let summary = {
                let room = inner.rooms.get_mut(&id).unwrap();
                let seat = room.players.len();
                room.players.push(Player {
                    token_hash: h.clone(),
                    name,
                    seat,
                    last_seen: Instant::now(),
                });
                room.last_activity = Instant::now();
                room.summary_json()
            };
            ok(json!({"room": summary}))
        }
        _ => {
            if let Some((id, action)) = room_id_from_path(req.path) {
                let id = id.to_string();
                match (req.method, action) {
                    ("GET", None) => {
                        let Some(room) = inner.rooms.get(&id) else {
                            return err(404, "room_not_found", "That room is no longer available");
                        };
                        let you = hash
                            .as_deref()
                            .map(|h| room.you_json(h))
                            .unwrap_or(Value::Null);
                        return ok(json!({
                            "room": room.summary_json(),
                            "players": room.players_json(),
                            "you": you,
                        }));
                    }
                    ("POST", Some("join")) => {
                        if !is_guest {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        }
                        let Some(h) = &hash else {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        };
                        let Some(room) = inner.rooms.get(&id) else {
                            return err(404, "room_not_found", "That room is no longer available");
                        };
                        if room.players.iter().any(|p| &p.token_hash == h) {
                            return ok(json!({"room": room.summary_json()}));
                        }
                        if room.status != RoomStatus::Waiting {
                            return err(409, "room_in_progress", "That room is already in progress");
                        }
                        if room.players.len() >= room.max_players {
                            return err(409, "room_full", "That room is full");
                        }
                        let supplied = parse_body(req.body)
                            .and_then(|v| v.get("password").and_then(Value::as_str).map(|s| s.to_string()))
                            .unwrap_or_default();
                        if let Some(hash_pw) = &room.password {
                            if !verify_password(&supplied, hash_pw) {
                                return err(403, "bad_password", "Wrong room password");
                            }
                        }
                        leave_other_rooms(&mut inner, h, Some(&id));
                        let name = guest_name.unwrap_or_else(|| "Player".into());
                        let room = inner.rooms.get_mut(&id).unwrap();
                        let seat = room.players.len();
                        room.players.push(Player {
                            token_hash: h.clone(),
                            name,
                            seat,
                            last_seen: Instant::now(),
                        });
                        room.last_activity = Instant::now();
                        return ok(json!({"room": room.summary_json()}));
                    }
                    ("POST", Some("leave")) => {
                        if !is_guest {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        }
                        if let Some(h) = &hash {
                            if !inner.rooms.contains_key(&id) {
                                return err(404, "room_not_found", "That room is no longer available");
                            }
                            remove_player(&mut inner, &id, h);
                        }
                        return ok(json!({"ok": true}));
                    }
                    ("GET", Some("state")) => {
                        if !is_guest {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        }
                        let Some(h) = &hash else {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        };
                        let Some(room) = inner.rooms.get_mut(&id) else {
                            return err(404, "room_not_found", "That room is no longer available");
                        };
                        if let Some(p) = room.players.iter_mut().find(|p| &p.token_hash == h) {
                            p.last_seen = Instant::now();
                        } else {
                            return err(403, "not_seated", "You are not seated in this room");
                        }
                        return ok(state_payload(room, h));
                    }
                    ("POST", Some("start")) => {
                        if !is_guest {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        }
                        let Some(h) = &hash else {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        };
                        let rate = db_blackhole_rate(&req.state.db);
                        let planet_rate = db_planet_rate(&req.state.db);
                        let layers = db_planet_layers(&req.state.db);
                        let Some(room) = inner.rooms.get_mut(&id) else {
                            return err(404, "room_not_found", "That room is no longer available");
                        };
                        if &room.host != h {
                            return err(403, "not_host", "Only the host can start the game");
                        }
                        if room.status != RoomStatus::Waiting {
                            return ok(state_payload(room, h));
                        }
                        if room.players.len() < 2 {
                            return err(409, "not_enough_players", "At least 2 players are required");
                        }
                        let marks: Vec<Mark> = room.players.iter().map(|p| p.mark()).collect();
                        room.game = Some(Game::new_with_rates(
                            room.mode,
                            &marks,
                            rand::random::<u64>(),
                            rate,
                            planet_rate,
                            layers,
                        ));
                        room.status = RoomStatus::Playing;
                        room.last_activity = Instant::now();
                        return ok(state_payload(room, h));
                    }
                    ("POST", Some("move")) => {
                        if !is_guest {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        }
                        let Some(h) = &hash else {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        };
                        let Some(body) = parse_body(req.body) else {
                            return err(400, "bad_request", "Invalid JSON body");
                        };
                        let (Some(x), Some(y)) = (
                            body.get("x").and_then(Value::as_u64).map(|n| n as usize),
                            body.get("y").and_then(Value::as_u64).map(|n| n as usize),
                        ) else {
                            return err(400, "bad_request", "x and y are required");
                        };
                        let Some(room) = inner.rooms.get_mut(&id) else {
                            return err(404, "room_not_found", "That room is no longer available");
                        };
                        let Some(player) = room.players.iter_mut().find(|p| &p.token_hash == h) else {
                            return err(403, "not_seated", "You are not seated in this room");
                        };
                        player.last_seen = Instant::now();
                        let seat = player.seat;
                        if room.status != RoomStatus::Playing {
                            return err(409, "not_playing", "The game is not running");
                        }
                        let Some(game) = room.game.as_mut() else {
                            return err(409, "not_playing", "The game is not running");
                        };
                        if game.turn != seat {
                            return err(409, "not_your_turn", "It is not your turn");
                        }
                        if let Err(code) = game.play(x, y) {
                            let msg = match code {
                                "game_over" => "The game is already over",
                                "out_of_bounds" => "That cell is outside the board",
                                "planet" => "A planet blocks that cell",
                                "black_hole" => "A black hole blocks that cell",
                                "occupied" => "That cell is already taken",
                                _ => "Invalid move",
                            };
                            return err(400, code, msg);
                        }
                        if game.status != Status::Playing {
                            room.status = RoomStatus::Finished;
                            room.finished_at = Some(Instant::now());
                        }
                        room.last_activity = Instant::now();
                        return ok(state_payload(room, h));
                    }
                    ("POST", Some("resign")) => {
                        if !is_guest {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        }
                        let Some(h) = &hash else {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        };
                        let Some(room) = inner.rooms.get_mut(&id) else {
                            return err(404, "room_not_found", "That room is no longer available");
                        };
                        let Some(seat) = room
                            .players
                            .iter()
                            .find(|p| &p.token_hash == h)
                            .map(|p| p.seat)
                        else {
                            return err(403, "not_seated", "You are not seated in this room");
                        };
                        if room.status == RoomStatus::Playing {
                            if let Some(game) = room.game.as_mut() {
                                let n = room.players.len();
                                game.status = Status::Won;
                                game.winner = Some((seat + 1) % n);
                                game.win_line = None;
                            }
                            room.status = RoomStatus::Finished;
                            room.finished_at = Some(Instant::now());
                        }
                        return ok(state_payload(room, h));
                    }
                    ("POST", Some("rematch")) => {
                        if !is_guest {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        }
                        let Some(h) = &hash else {
                            return err(401, "not_logged_in", "Choose a guest name first");
                        };
                        let rate = db_blackhole_rate(&req.state.db);
                        let planet_rate = db_planet_rate(&req.state.db);
                        let layers = db_planet_layers(&req.state.db);
                        let Some(room) = inner.rooms.get_mut(&id) else {
                            return err(404, "room_not_found", "That room is no longer available");
                        };
                        if &room.host != h {
                            return err(403, "not_host", "Only the host can start a rematch");
                        }
                        if room.players.len() < 2 {
                            return err(409, "not_enough_players", "At least 2 players are required");
                        }
                        let marks: Vec<Mark> = room.players.iter().map(|p| p.mark()).collect();
                        room.game = Some(Game::new_with_rates(
                            room.mode,
                            &marks,
                            rand::random::<u64>(),
                            rate,
                            planet_rate,
                            layers,
                        ));
                        room.status = RoomStatus::Playing;
                        room.finished_at = None;
                        room.last_activity = Instant::now();
                        return ok(state_payload(room, h));
                    }
                    _ => {}
                }
            }
            err(404, "not_found", "Unknown online endpoint")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_state() -> Arc<OnlineState> {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        )
        .unwrap();
        let db = Arc::new(Mutex::new(conn));
        Arc::new(OnlineState::new(db).unwrap())
    }

    fn call(
        state: &Arc<OnlineState>,
        method: &str,
        path: &str,
        body: &str,
        cookie: Option<&str>,
    ) -> (u16, Value, Option<String>) {
        let req = OnlineRequest {
            method,
            path,
            query: "",
            body: body.as_bytes(),
            cookie,
            state,
        };
        let resp = route_api(req);
        let text = String::from_utf8_lossy(&resp.bytes).to_string();
        let status: u16 = text
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let body_text = text.split("\r\n\r\n").nth(1).unwrap_or("{}");
        (status, serde_json::from_str(body_text).unwrap_or(Value::Null), resp.cookie)
    }

    #[test]
    fn password_hash_roundtrip() {
        let h = hash_password("secret").unwrap();
        assert!(verify_password("secret", &h));
        assert!(!verify_password("wrong", &h));
    }

    #[test]
    fn room_flow_up_to_four_players_and_win_lengths() {
        let state = test_state();
        let mut cookies = Vec::new();
        for i in 0..4 {
            let (st, _, cookie) = call(
                &state,
                "POST",
                "/api/online/login",
                &format!(r#"{{"name":"P{}"}}"#, i),
                None,
            );
            assert_eq!(st, 200);
            cookies.push(cookie.unwrap());
        }
        let c0 = &cookies[0];
        let (st, v, _) = call(
            &state,
            "POST",
            "/api/online/rooms",
            r#"{"name":"Space","mode":"complex","max_players":4}"#,
            Some(c0),
        );
        assert_eq!(st, 200);
        let id = v["room"]["id"].as_str().unwrap().to_string();

        for c in &cookies[1..4] {
            let (st, v, _) = call(
                &state,
                "POST",
                &format!("/api/online/rooms/{}/join", id),
                "{}",
                Some(c),
            );
            assert_eq!(st, 200, "{:?}", v);
        }
        // Full room rejects a 5th player.
        let (_, _, c4) = call(&state, "POST", "/api/online/login", r#"{"name":"P4"}"#, None);
        let (st, _, _) = call(
            &state,
            "POST",
            &format!("/api/online/rooms/{}/join", id),
            "{}",
            Some(&c4.unwrap()),
        );
        assert_eq!(st, 409);

        // Only host starts.
        let (st, _, _) = call(
            &state,
            "POST",
            &format!("/api/online/rooms/{}/start", id),
            "{}",
            Some(&cookies[1]),
        );
        assert_eq!(st, 403);
        let (st, v, _) = call(
            &state,
            "POST",
            &format!("/api/online/rooms/{}/start", id),
            "{}",
            Some(c0),
        );
        assert_eq!(st, 200);
        assert_eq!(v["state"]["win_len"], 3);
        assert_eq!(v["state"]["seats"].as_array().unwrap().len(), 4);
        assert_eq!(v["state"]["seats"][2], "W");
        assert_eq!(v["state"]["seats"][3], "Z");

        // Turn order O -> X -> W -> Z; W cannot move out of turn.
        let (st, _, _) = call(
            &state,
            "POST",
            &format!("/api/online/rooms/{}/move", id),
            r#"{"x":2,"y":2}"#,
            Some(&cookies[2]),
        );
        assert_eq!(st, 409);
        let (st, v, _) = call(
            &state,
            "POST",
            &format!("/api/online/rooms/{}/move", id),
            r#"{"x":2,"y":2}"#,
            Some(c0),
        );
        assert_eq!(st, 200);
        assert_eq!(v["state"]["turn"], 1);
    }

    #[test]
    fn simple_room_is_two_seats() {
        let state = test_state();
        let (_, _, c0) = call(&state, "POST", "/api/online/login", r#"{"name":"A"}"#, None);
        let (_, _, c1) = call(&state, "POST", "/api/online/login", r#"{"name":"B"}"#, None);
        let (st, v, _) = call(
            &state,
            "POST",
            "/api/online/rooms",
            r#"{"name":"Small","mode":"simple","max_players":4}"#,
            Some(&c0.unwrap()),
        );
        assert_eq!(st, 200);
        assert_eq!(v["room"]["max_players"], 2);
        let id = v["room"]["id"].as_str().unwrap().to_string();
        let (st, _, _) = call(
            &state,
            "POST",
            &format!("/api/online/rooms/{}/join", id),
            "{}",
            Some(&c1.unwrap()),
        );
        assert_eq!(st, 200);
        let (_, _, c2) = call(&state, "POST", "/api/online/login", r#"{"name":"C"}"#, None);
        let (st, _, _) = call(
            &state,
            "POST",
            &format!("/api/online/rooms/{}/join", id),
            "{}",
            Some(&c2.unwrap()),
        );
        assert_eq!(st, 409);
    }
}
