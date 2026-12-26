//! Pure rules engine for `serve xo`.
//!
//! Three modes share one dynamic board:
//! - `simple`   3×3, 3 in a row, fixed grid.
//! - `complex`  5×5, grows outward when a mark lands on an outer border cell,
//!              5 in a row (2P), 4 (3P), 3 (4P).
//! - `scomplex` same as complex plus seeded black holes (obstacles that block
//!              placement and break lines) and planet layers for rendering.
//!
//! The engine has no I/O and no clocks; the server, bots and online rooms all
//! drive the same `Game`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Simple,
    Complex,
    SComplex,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Mode> {
        match s.trim().to_lowercase().as_str() {
            "simple" | "easy" => Some(Mode::Simple),
            "complex" => Some(Mode::Complex),
            "scomplex" | "s-complex" | "supercomplex" => Some(Mode::SComplex),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Simple => "simple",
            Mode::Complex => "complex",
            Mode::SComplex => "scomplex",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mark {
    O,
    X,
    W,
    Z,
}

impl Mark {
    pub fn as_str(self) -> &'static str {
        match self {
            Mark::O => "O",
            Mark::X => "X",
            Mark::W => "W",
            Mark::Z => "Z",
        }
    }

    pub fn all() -> [Mark; 4] {
        [Mark::O, Mark::X, Mark::W, Mark::Z]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
    Draw,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Playing => "playing",
            Status::Won => "won",
            Status::Draw => "draw",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveRecord {
    pub x: usize,
    pub y: usize,
    pub seat: usize,
}

/// State captured before a move so `undo` can restore it exactly (including
/// the RNG cursor, so black holes stay deterministic across undo/redo).
#[derive(Debug, Clone)]
pub struct UndoSnapshot {
    pub width: usize,
    pub height: usize,
    pub turn: usize,
    pub status: Status,
    pub winner: Option<usize>,
    pub win_line: Option<Vec<(usize, usize)>>,
    pub last_move: Option<MoveRecord>,
    pub history_len: usize,
    pub cells: Vec<Vec<Option<Mark>>>,
    pub blocked: Vec<Vec<bool>>,
    pub planets: Vec<Vec<bool>>,
    pub rng: u64,
}

/// Default density of planet obstacles in SComplex (percent per cell).
#[cfg(test)]
pub const DEFAULT_PLANET_RATE: u8 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Obstacle {
    None,
    Planet,
    BlackHole,
}

/// Win length for a mode and seat count.
pub fn win_len_for(mode: Mode, seats: usize) -> usize {
    match mode {
        Mode::Simple => 3,
        Mode::Complex | Mode::SComplex => match seats {
            0..=2 => 5,
            3 => 4,
            _ => 3,
        },
    }
}

#[derive(Debug, Clone)]
pub struct Game {
    pub mode: Mode,
    pub width: usize,
    pub height: usize,
    pub win_len: usize,
    pub seats: Vec<Mark>,
    pub turn: usize,
    pub status: Status,
    pub winner: Option<usize>,
    pub win_line: Option<Vec<(usize, usize)>>,
    pub last_move: Option<MoveRecord>,
    pub history: Vec<MoveRecord>,
    pub cells: Vec<Vec<Option<Mark>>>,
    /// Obstacle mask: true for black holes **and** planet obstacles.
    pub blocked: Vec<Vec<bool>>,
    /// Planet obstacle mask (a subset of `blocked`). Planets cannot be
    /// played on and break lines, just like black holes; they only differ in
    /// how they are rendered (3–5 color layers instead of a dark vortex).
    pub planets: Vec<Vec<bool>>,
    pub seed: u64,
    rng: u64,
    pub blackhole_rate: u8,
    pub planet_rate: u8,
    pub planet_layers: u8,
    undo_stack: Vec<UndoSnapshot>,
}

const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

impl Game {
    /// Convenience constructor for tests (uses the default planet density).
    #[cfg(test)]
    pub fn new(mode: Mode, seats: &[Mark], seed: u64, blackhole_rate: u8, planet_layers: u8) -> Self {
        Self::new_with_rates(
            mode,
            seats,
            seed,
            blackhole_rate,
            DEFAULT_PLANET_RATE,
            planet_layers,
        )
    }

    pub fn new_with_rates(
        mode: Mode,
        seats: &[Mark],
        seed: u64,
        blackhole_rate: u8,
        planet_rate: u8,
        planet_layers: u8,
    ) -> Self {
        let mut seats_v: Vec<Mark> = seats.to_vec();
        if seats_v.len() < 2 {
            seats_v = vec![Mark::O, Mark::X];
        }
        seats_v.truncate(4);
        if mode == Mode::Simple && seats_v.len() > 2 {
            seats_v.truncate(2);
        }
        let (width, height) = match mode {
            Mode::Simple => (3, 3),
            Mode::Complex | Mode::SComplex => (5, 5),
        };
        let rate = blackhole_rate.min(25);
        let prate = planet_rate.min(30);
        let layers = planet_layers.clamp(3, 5);
        let mut game = Game {
            mode,
            width,
            height,
            win_len: win_len_for(mode, seats_v.len()),
            seats: seats_v,
            turn: 0,
            status: Status::Playing,
            winner: None,
            win_line: None,
            last_move: None,
            history: Vec::new(),
            cells: vec![vec![None; width]; height],
            blocked: vec![vec![false; width]; height],
            planets: vec![vec![false; width]; height],
            seed,
            rng: (seed ^ 0x9E37_79B9_7F4A_7C15) | 1,
            blackhole_rate: rate,
            planet_rate: prate,
            planet_layers: layers,
            undo_stack: Vec::new(),
        };
        if mode == Mode::SComplex && (rate > 0 || prate > 0) {
            let cx = width / 2;
            let cy = height / 2;
            // Keep the centre cross free so the opening is always playable.
            let safe: HashSet<(usize, usize)> = [
                (cx, cy),
                (cx.saturating_sub(1), cy),
                (cx + 1, cy),
                (cx, cy.saturating_sub(1)),
                (cx, cy + 1),
            ]
            .into_iter()
            .filter(|(x, y)| *x < width && *y < height)
            .collect();
            for y in 0..height {
                for x in 0..width {
                    if safe.contains(&(x, y)) {
                        continue;
                    }
                    match game.roll_obstacle() {
                        Obstacle::None => {}
                        Obstacle::Planet => {
                            game.blocked[y][x] = true;
                            game.planets[y][x] = true;
                        }
                        Obstacle::BlackHole => {
                            game.blocked[y][x] = true;
                        }
                    }
                }
            }
        }
        game
    }

    fn next_rng(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Roll an obstacle for one cell: black holes first, then planets. Both
    /// are obstacles; planets only render differently.
    fn roll_obstacle(&mut self) -> Obstacle {
        if self.mode != Mode::SComplex {
            return Obstacle::None;
        }
        let bh = self.blackhole_rate as u64;
        let pl = self.planet_rate as u64;
        if bh == 0 && pl == 0 {
            return Obstacle::None;
        }
        let roll = self.next_rng() % 100;
        if roll < bh {
            Obstacle::BlackHole
        } else if roll < bh.saturating_add(pl) {
            Obstacle::Planet
        } else {
            Obstacle::None
        }
    }

    pub fn in_bounds(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height
    }

    pub fn is_playable(&self, x: usize, y: usize) -> bool {
        self.in_bounds(x, y) && self.cells[y][x].is_none() && !self.blocked[y][x]
    }

    pub fn any_playable(&self) -> bool {
        (0..self.height).any(|y| (0..self.width).any(|x| self.is_playable(x, y)))
    }

    /// Place the current seat's mark at `(x, y)`.
    pub fn play(&mut self, x: usize, y: usize) -> Result<(), &'static str> {
        if self.status != Status::Playing {
            return Err("game_over");
        }
        if !self.in_bounds(x, y) {
            return Err("out_of_bounds");
        }
        if self.planets[y][x] {
            return Err("planet");
        }
        if self.blocked[y][x] {
            return Err("black_hole");
        }
        if self.cells[y][x].is_some() {
            return Err("occupied");
        }

        let snap = UndoSnapshot {
            width: self.width,
            height: self.height,
            turn: self.turn,
            status: self.status,
            winner: self.winner,
            win_line: self.win_line.clone(),
            last_move: self.last_move,
            history_len: self.history.len(),
            cells: self.cells.clone(),
            blocked: self.blocked.clone(),
            planets: self.planets.clone(),
            rng: self.rng,
        };
        self.undo_stack.push(snap);

        // Edge play grows the board outward (Complex / SComplex only).
        let (mut nx, mut ny) = (x, y);
        if self.mode != Mode::Simple {
            let left = x == 0;
            let right = x + 1 == self.width;
            let top = y == 0;
            let bottom = y + 1 == self.height;
            if left || right || top || bottom {
                let old_w = self.width;
                let old_h = self.height;
                if top {
                    self.cells.insert(0, vec![None; old_w]);
                    self.blocked.insert(0, vec![false; old_w]);
                    self.planets.insert(0, vec![false; old_w]);
                    self.height += 1;
                }
                if bottom {
                    self.cells.push(vec![None; old_w]);
                    self.blocked.push(vec![false; old_w]);
                    self.planets.push(vec![false; old_w]);
                    self.height += 1;
                }
                if left {
                    for row in self.cells.iter_mut() {
                        row.insert(0, None);
                    }
                    for row in self.blocked.iter_mut() {
                        row.insert(0, false);
                    }
                    for row in self.planets.iter_mut() {
                        row.insert(0, false);
                    }
                    self.width += 1;
                }
                if right {
                    for row in self.cells.iter_mut() {
                        row.push(None);
                    }
                    for row in self.blocked.iter_mut() {
                        row.push(false);
                    }
                    for row in self.planets.iter_mut() {
                        row.push(false);
                    }
                    self.width += 1;
                }
                nx = x + usize::from(left);
                ny = y + usize::from(top);

                // Roll obstacles for newly created cells (deterministic).
                if self.mode == Mode::SComplex
                    && (self.blackhole_rate > 0 || self.planet_rate > 0)
                {
                    let mut fresh: HashSet<(usize, usize)> = HashSet::new();
                    if top {
                        for fx in 0..self.width {
                            fresh.insert((fx, 0));
                        }
                    }
                    if bottom {
                        for fx in 0..self.width {
                            fresh.insert((fx, self.height - 1));
                        }
                    }
                    if left {
                        for fy in 0..self.height {
                            fresh.insert((0, fy));
                        }
                    }
                    if right {
                        for fy in 0..self.height {
                            fresh.insert((self.width - 1, fy));
                        }
                    }
                    let _ = old_h;
                    let mut fresh: Vec<(usize, usize)> = fresh.into_iter().collect();
                    fresh.sort_unstable();
                    for (fx, fy) in fresh {
                        if self.cells[fy][fx].is_none() {
                            match self.roll_obstacle() {
                                Obstacle::None => {}
                                Obstacle::Planet => {
                                    self.blocked[fy][fx] = true;
                                    self.planets[fy][fx] = true;
                                }
                                Obstacle::BlackHole => {
                                    self.blocked[fy][fx] = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        let seat = self.turn;
        self.cells[ny][nx] = Some(self.seats[seat]);
        let rec = MoveRecord { x: nx, y: ny, seat };
        self.history.push(rec);
        self.last_move = Some(rec);

        if let Some(line) = self.check_win(nx, ny) {
            self.status = Status::Won;
            self.winner = Some(seat);
            self.win_line = Some(line);
            return Ok(());
        }
        if !self.any_playable() {
            self.status = Status::Draw;
            return Ok(());
        }
        self.turn = (self.turn + 1) % self.seats.len();
        Ok(())
    }

    /// Find a winning run through `(x, y)` for the mark sitting there.
    pub fn check_win(&self, x: usize, y: usize) -> Option<Vec<(usize, usize)>> {
        let mark = self.cells.get(y)?.get(x).copied().flatten()?;
        for (dx, dy) in DIRS {
            let mut run: Vec<(usize, usize)> = Vec::new();
            // Walk backwards to the start of the run.
            let (mut cx, mut cy) = (x as isize, y as isize);
            while let Some((px, py)) = step(cx, cy, -dx, -dy, self.width, self.height) {
                if self.cells[py][px] == Some(mark) {
                    cx = px as isize;
                    cy = py as isize;
                } else {
                    break;
                }
            }
            // Walk forward collecting cells.
            let (mut fx, mut fy) = (cx as isize, cy as isize);
            loop {
                let (ux, uy) = (fx as usize, fy as usize);
                if self.cells[uy][ux] != Some(mark) {
                    break;
                }
                run.push((ux, uy));
                match step(fx, fy, dx, dy, self.width, self.height) {
                    Some((nx, ny)) => {
                        fx = nx as isize;
                        fy = ny as isize;
                    }
                    None => break,
                }
            }
            if run.len() >= self.win_len {
                let idx = run.iter().position(|&(rx, ry)| rx == x && ry == y).unwrap_or(0);
                let start = idx
                    .saturating_sub(self.win_len - 1)
                    .min(run.len().saturating_sub(self.win_len));
                return Some(run[start..start + self.win_len].to_vec());
            }
        }
        None
    }

    /// Undo the last move, restoring the exact pre-move board and RNG state.
    pub fn undo(&mut self) -> bool {
        let Some(snap) = self.undo_stack.pop() else {
            return false;
        };
        self.width = snap.width;
        self.height = snap.height;
        self.turn = snap.turn;
        self.status = snap.status;
        self.winner = snap.winner;
        self.win_line = snap.win_line;
        self.last_move = snap.last_move;
        self.history.truncate(snap.history_len);
        self.cells = snap.cells;
        self.blocked = snap.blocked;
        self.planets = snap.planets;
        self.rng = snap.rng;
        true
    }

    /// Lightweight clone for bot search: same board/state but no undo stack,
    /// so cloning during a deep search does not copy every past snapshot.
    pub fn fork(&self) -> Game {
        Game {
            mode: self.mode,
            width: self.width,
            height: self.height,
            win_len: self.win_len,
            seats: self.seats.clone(),
            turn: self.turn,
            status: self.status,
            winner: self.winner,
            win_line: self.win_line.clone(),
            last_move: self.last_move,
            history: self.history.clone(),
            cells: self.cells.clone(),
            blocked: self.blocked.clone(),
            planets: self.planets.clone(),
            seed: self.seed,
            rng: self.rng,
            blackhole_rate: self.blackhole_rate,
            planet_rate: self.planet_rate,
            planet_layers: self.planet_layers,
            undo_stack: Vec::new(),
        }
    }

    /// Deterministic planet colour layers (3–5 palette indexes) for a cell.
    pub fn planet_layers_for(&self, x: usize, y: usize) -> Vec<u8> {
        let mut h = self.seed
            ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        h ^= h >> 33;
        let count = self.planet_layers.clamp(3, 5) as usize;
        let mut out = Vec::with_capacity(count);
        let mut v = h;
        for _ in 0..count {
            v = v.rotate_left(7) ^ 0x2545_F491_4F6C_DD1D;
            out.push((v % 5) as u8);
        }
        out
    }

    pub fn state_json(&self) -> Value {
        let cells: Vec<Value> = (0..self.height)
            .map(|y| {
                (0..self.width)
                    .map(|x| {
                        let is_planet = self.planets[y][x];
                        let mut obj = json!({
                            "mark": self.cells[y][x].map(|m| m.as_str()),
                            "black_hole": self.blocked[y][x] && !is_planet,
                        });
                        if is_planet {
                            obj["planet"] = json!(self.planet_layers_for(x, y));
                        }
                        obj
                    })
                    .collect::<Vec<_>>()
                    .into()
            })
            .collect();
        let win_line = self.win_line.as_ref().map(|line| {
            json!(line.iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>())
        });
        json!({
            "mode": self.mode.as_str(),
            "width": self.width,
            "height": self.height,
            "win_len": self.win_len,
            "seats": self.seats.iter().map(|m| m.as_str()).collect::<Vec<_>>(),
            "turn": self.turn,
            "status": self.status.as_str(),
            "winner": self.winner,
            "win_line": win_line,
            "last_move": self.last_move.map(|m| json!({"x": m.x, "y": m.y, "seat": m.seat})),
            "cells": cells,
            "history": self.history.iter().map(|m| json!({"x": m.x, "y": m.y, "seat": m.seat})).collect::<Vec<_>>(),
            "seed": self.seed,
            "blackhole_rate": self.blackhole_rate,
            "planet_rate": self.planet_rate,
        })
    }
}

fn step(x: isize, y: isize, dx: isize, dy: isize, w: usize, h: usize) -> Option<(usize, usize)> {
    let nx = x + dx;
    let ny = y + dy;
    if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
        None
    } else {
        Some((nx as usize, ny as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_win_and_draw() {
        let mut g = Game::new(Mode::Simple, &[Mark::O, Mark::X], 1, 0, 4);
        // O: (0,0),(1,0),(2,0); X: (0,1),(1,1)
        for (x, y) in [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)] {
            g.play(x, y).unwrap();
        }
        assert_eq!(g.status, Status::Won);
        assert_eq!(g.winner, Some(0));
        assert_eq!(g.win_line.as_ref().unwrap().len(), 3);
        assert_eq!(g.play(2, 2), Err("game_over"));
    }

    #[test]
    fn simple_full_board_is_draw() {
        // Final board: O X O / O O X / X O X (no three in a row).
        let mut g = Game::new(Mode::Simple, &[Mark::O, Mark::X], 1, 0, 4);
        for (x, y) in [
            (0, 0), (1, 0), (2, 0), (2, 1), (0, 1), (0, 2), (1, 1), (2, 2), (1, 2),
        ] {
            g.play(x, y).unwrap();
        }
        assert_eq!(g.status, Status::Draw);
        assert_eq!(g.winner, None);
    }

    #[test]
    fn complex_edge_grows_board() {
        let mut g = Game::new(Mode::Complex, &[Mark::O, Mark::X], 7, 0, 4);
        assert_eq!((g.width, g.height), (5, 5));
        // Centre move: no growth.
        g.play(2, 2).unwrap();
        assert_eq!((g.width, g.height), (5, 5));
        // Corner move (4,4): grows bottom + right; stored at (4,4) since no prepend.
        g.play(4, 4).unwrap();
        assert_eq!((g.width, g.height), (6, 6));
        // Left edge move (0,0): grows top + left, stored shifted to (1,1).
        g.play(0, 0).unwrap();
        assert_eq!((g.width, g.height), (7, 7));
        let last = g.history.last().unwrap();
        assert_eq!((last.x, last.y), (1, 1));
        assert_eq!(g.cells[1][1], Some(Mark::O));
    }

    #[test]
    fn complex_win_five_with_growth() {
        let mut g = Game::new(Mode::Complex, &[Mark::O, Mark::X], 7, 0, 4);
        assert_eq!(g.win_len, 5);
        // O builds a row through the middle: (1,2),(2,2),(3,2), then edge (0,2)
        // grows the board left and becomes (1,2); finally edge (5,2) grows right
        // and completes five in a row at x=1..=5.
        for (x, y) in [
            (1, 2), (3, 1), (2, 2), (3, 3), (3, 2), (1, 3), (0, 2), (1, 1), (5, 2),
        ] {
            g.play(x, y).unwrap();
        }
        assert_eq!(g.status, Status::Won);
        assert_eq!(g.winner, Some(0));
        let line = g.win_line.as_ref().unwrap();
        assert_eq!(line.len(), 5);
        assert!(line.iter().all(|&(_, y)| y == 2));
        // 4 seats need only 3 in a row on complex.
        let mut g4 = Game::new(
            Mode::Complex,
            &[Mark::O, Mark::X, Mark::W, Mark::Z],
            9,
            0,
            4,
        );
        assert_eq!(g4.win_len, 3);
        for (x, y) in [
            (1, 1), (1, 2), (2, 2), (2, 3), (2, 1), (1, 3), (3, 2), (3, 3), (3, 1),
        ] {
            g4.play(x, y).unwrap();
        }
        assert_eq!(g4.status, Status::Won);
        assert_eq!(g4.winner, Some(0));
    }

    #[test]
    fn online_win_lengths() {
        assert_eq!(win_len_for(Mode::Simple, 2), 3);
        assert_eq!(win_len_for(Mode::Simple, 4), 3);
        assert_eq!(win_len_for(Mode::SComplex, 2), 5);
        assert_eq!(win_len_for(Mode::SComplex, 3), 4);
        assert_eq!(win_len_for(Mode::SComplex, 4), 3);
    }

    #[test]
    fn scomplex_blackholes_are_seeded_and_blocked() {
        let a = Game::new_with_rates(Mode::SComplex, &[Mark::O, Mark::X], 42, 15, 0, 4);
        let b = Game::new_with_rates(Mode::SComplex, &[Mark::O, Mark::X], 42, 15, 0, 4);
        assert_eq!(a.blocked, b.blocked);
        assert_eq!(a.planets, b.planets);
        // Centre cross is always free.
        assert!(!a.blocked[2][2]);
        let mut blocked_xy = None;
        for y in 0..5 {
            for x in 0..5 {
                if a.blocked[y][x] {
                    blocked_xy = Some((x, y));
                }
            }
        }
        if let Some((x, y)) = blocked_xy {
            let mut g = a.clone();
            assert_eq!(g.play(x, y), Err("black_hole"));
        }
        // Different seed can differ; at 15% over 20 cells it almost certainly has one.
        assert!(blocked_xy.is_some());
    }

    #[test]
    fn scomplex_planets_are_obstacles_too() {
        let g = Game::new_with_rates(Mode::SComplex, &[Mark::O, Mark::X], 11, 0, 25, 4);
        let mut planet_cell = None;
        let mut playable_cell = None;
        for y in 0..g.height {
            for x in 0..g.width {
                if g.planets[y][x] {
                    planet_cell = Some((x, y));
                } else if g.is_playable(x, y) {
                    playable_cell = Some((x, y));
                }
            }
        }
        let (px, py) = planet_cell.expect("expected at least one planet obstacle");
        assert!(g.blocked[py][px], "planet must also be in the obstacle mask");
        assert!(!g.is_playable(px, py));
        let mut g2 = g.clone();
        assert_eq!(g2.play(px, py), Err("planet"));
        assert!(playable_cell.is_some(), "board must still have playable cells");

        let v = g.state_json();
        let cell = &v["cells"][py][px];
        assert_eq!(cell["black_hole"], false);
        let layers = cell["planet"].as_array().expect("planet layers");
        assert!((3..=5).contains(&layers.len()));

        // Undo restores the planet mask along with the board.
        let (ax, ay) = playable_cell.unwrap();
        g2.play(ax, ay).unwrap();
        assert!(g2.undo());
        assert_eq!(g2.planets, g.planets);
    }

    #[test]
    fn fork_clones_state_without_undo_history() {
        let mut g = Game::new(Mode::Complex, &[Mark::O, Mark::X], 3, 0, 4);
        g.play(2, 2).unwrap();
        g.play(0, 0).unwrap();
        let mut f = g.fork();
        assert_eq!((f.width, f.height), (g.width, g.height));
        assert_eq!(f.cells, g.cells);
        assert!(!f.undo());
        // The original still has its undo history.
        assert!(g.undo());
    }

    #[test]
    fn undo_restores_board_and_rng() {
        let mut g = Game::new(Mode::Complex, &[Mark::O, Mark::X], 3, 0, 4);
        g.play(2, 2).unwrap();
        g.play(0, 0).unwrap();
        assert_eq!((g.width, g.height), (6, 6));
        assert!(g.undo());
        assert_eq!((g.width, g.height), (5, 5));
        assert_eq!(g.history.len(), 1);
        assert_eq!(g.turn, 1);
        assert!(g.undo());
        assert_eq!(g.history.len(), 0);
        assert_eq!(g.turn, 0);
    }

    #[test]
    fn state_json_shape() {
        let g = Game::new_with_rates(Mode::SComplex, &[Mark::O, Mark::X], 5, 0, 25, 4);
        let v = g.state_json();
        assert_eq!(v["mode"], "scomplex");
        assert_eq!(v["width"], 5);
        assert_eq!(v["win_len"], 5);
        assert_eq!(v["seats"][0], "O");
        assert_eq!(v["status"], "playing");
        // Planet obstacles carry their layer array; playable cells do not.
        let mut saw_planet = false;
        let mut saw_plain = false;
        for row in v["cells"].as_array().unwrap() {
            for cell in row.as_array().unwrap() {
                if cell.get("planet").is_some() {
                    saw_planet = true;
                    assert_eq!(cell["black_hole"], false);
                } else if cell["black_hole"] == false {
                    saw_plain = true;
                }
            }
        }
        assert!(saw_planet && saw_plain);
    }
}
