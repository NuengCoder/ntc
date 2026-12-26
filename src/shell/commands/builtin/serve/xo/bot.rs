//! Bot for `serve xo`: one alpha-beta minimax engine, tuned by difficulty.
//!
//! - Easy   : random/greedy 1-ply play (often misses threats).
//! - Medium : depth-2 search with threat heuristics (blocks and takes wins,
//!            can still be forked).
//! - Hard   : Simple mode is solved exactly (full-depth minimax over the 9
//!            cells); Complex / SComplex use iterative deepening (depth 5)
//!            under a time cap with candidate pruning and move ordering.

use super::engine::{Game, Mode, Status};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub fn parse(s: &str) -> Option<Difficulty> {
        match s.trim().to_lowercase().as_str() {
            "easy" | "ez" => Some(Difficulty::Easy),
            "medium" | "mid" => Some(Difficulty::Medium),
            "hard" => Some(Difficulty::Hard),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Difficulty::Easy => "easy",
            Difficulty::Medium => "medium",
            Difficulty::Hard => "hard",
        }
    }
}

const WIN: i64 = 1_000_000;
const INF: i64 = 10_000_000;

struct SearchCtx {
    deadline: Instant,
    nodes: u64,
    max_nodes: u64,
}

impl SearchCtx {
    fn new(budget: Duration, max_nodes: u64) -> Self {
        SearchCtx {
            deadline: Instant::now() + budget,
            nodes: 0,
            max_nodes,
        }
    }

    fn out_of_time(&self) -> bool {
        self.nodes >= self.max_nodes || Instant::now() >= self.deadline
    }
}

/// Pick a move for `game.turn`. Returns `None` when the game is over or no
/// cell is playable.
pub fn choose_move(game: &Game, difficulty: Difficulty) -> Option<(usize, usize)> {
    if game.status != Status::Playing {
        return None;
    }
    let me = game.turn;
    let all = candidate_moves(game, usize::MAX);
    if all.is_empty() {
        return None;
    }

    // Tactical shortcut: always take a win in one when playing seriously.
    if difficulty != Difficulty::Easy {
        if let Some(mv) = immediate_win(game, me, &all) {
            return Some(mv);
        }
    }

    match difficulty {
        Difficulty::Easy => {
            if rand::random::<u32>() % 100 < 35 {
                let idx = (rand::random::<u32>() as usize) % all.len();
                return Some(all[idx]);
            }
            best_static_move(game, me, &all)
        }
        Difficulty::Medium => search_root(
            game,
            me,
            2,
            SearchCtx::new(Duration::from_millis(220), 60_000),
            18,
        ),
        Difficulty::Hard => {
            if game.mode == Mode::Simple {
                // Full-depth solve: terminal-only search over the remaining cells.
                let depth = all.len();
                search_root(
                    game,
                    me,
                    depth,
                    SearchCtx::new(Duration::from_millis(800), 2_000_000),
                    usize::MAX,
                )
            } else {
                search_root(
                    game,
                    me,
                    5,
                    SearchCtx::new(Duration::from_millis(850), 180_000),
                    14,
                )
            }
        }
    }
}

fn immediate_win(game: &Game, me: usize, moves: &[(usize, usize)]) -> Option<(usize, usize)> {
    for &(x, y) in moves {
        let mut child = game.fork();
        if child.play(x, y).is_ok() && child.status == Status::Won && child.winner == Some(me) {
            return Some((x, y));
        }
    }
    None
}

fn best_static_move(game: &Game, me: usize, moves: &[(usize, usize)]) -> Option<(usize, usize)> {
    let mut best = moves[0];
    let mut best_score = i64::MIN;
    for &(x, y) in moves {
        let mut child = game.fork();
        if child.play(x, y).is_err() {
            continue;
        }
        let score = if child.status == Status::Won && child.winner == Some(me) {
            WIN
        } else if child.status == Status::Draw {
            0
        } else {
            evaluate(&child, me)
        };
        if score > best_score {
            best_score = score;
            best = (x, y);
        }
    }
    Some(best)
}

/// Iterative-deepening root search. Keeps the best move from the last fully
/// completed depth so a time-out mid-iteration never loses a good move.
fn search_root(
    game: &Game,
    me: usize,
    max_depth: usize,
    mut ctx: SearchCtx,
    limit: usize,
) -> Option<(usize, usize)> {
    let mut moves = candidate_moves(game, limit);
    if moves.is_empty() {
        return None;
    }
    // Order root moves: immediate wins first, then static heuristic.
    moves.sort_by_key(|&(x, y)| {
        let mut child = game.fork();
        let score = if child.play(x, y).is_ok() {
            if child.status == Status::Won && child.winner == Some(me) {
                i64::MIN / 2
            } else {
                -evaluate(&child, me)
            }
        } else {
            i64::MAX
        };
        score + move_order_bias(game, x, y, me)
    });

    let mut best_move = moves[0];
    let mut best_score = i64::MIN;
    let mut completed_any = false;

    for depth in 1..=max_depth {
        let mut local_best = best_move;
        let mut local_score = i64::MIN;
        let mut alpha = -INF;
        let mut aborted = false;
        for &(x, y) in &moves {
            if ctx.out_of_time() {
                aborted = true;
                break;
            }
            let mut child = game.fork();
            if child.play(x, y).is_err() {
                continue;
            }
            ctx.nodes += 1;
            let score = if child.status == Status::Won && child.winner == Some(me) {
                WIN + depth as i64
            } else if child.status == Status::Draw {
                0
            } else {
                search(&child, depth - 1, alpha, INF, me, &mut ctx)
            };
            if score > local_score {
                local_score = score;
                local_best = (x, y);
            }
            if score > alpha {
                alpha = score;
            }
            if score >= WIN {
                break;
            }
        }
        if local_score > i64::MIN && (!aborted || !completed_any) {
            best_move = local_best;
            best_score = local_score;
            completed_any = true;
        }
        if best_score >= WIN || aborted || ctx.out_of_time() {
            break;
        }
    }
    let _ = best_score;
    Some(best_move)
}

fn search(
    g: &Game,
    depth: usize,
    mut alpha: i64,
    mut beta: i64,
    me: usize,
    ctx: &mut SearchCtx,
) -> i64 {
    if g.status == Status::Won {
        return if g.winner == Some(me) {
            WIN + depth as i64
        } else {
            -WIN - depth as i64
        };
    }
    if g.status == Status::Draw {
        return 0;
    }
    if depth == 0 || ctx.out_of_time() {
        return evaluate(g, me);
    }
    ctx.nodes += 1;
    let mut moves = candidate_moves(g, 14);
    if moves.is_empty() {
        return 0;
    }
    // Cheap move ordering: local neighbour heuristic + centre bias.
    moves.sort_by_key(|&(x, y)| -(local_score(g, x, y, g.turn) + move_order_bias(g, x, y, g.turn)));

    if g.turn == me {
        let mut best = -INF;
        for (x, y) in moves {
            let mut child = g.fork();
            if child.play(x, y).is_err() {
                continue;
            }
            let score = search(&child, depth - 1, alpha, beta, me, ctx);
            if score > best {
                best = score;
            }
            if best > alpha {
                alpha = best;
            }
            if beta <= alpha || ctx.out_of_time() {
                break;
            }
        }
        best
    } else {
        let mut best = INF;
        for (x, y) in moves {
            let mut child = g.fork();
            if child.play(x, y).is_err() {
                continue;
            }
            let score = search(&child, depth - 1, alpha, beta, me, ctx);
            if score < best {
                best = score;
            }
            if best < beta {
                beta = best;
            }
            if beta <= alpha || ctx.out_of_time() {
                break;
            }
        }
        best
    }
}

/// Static evaluation from `me`'s seat perspective: score every open window
/// (length = win_len) that contains marks from only one side, plus a small
/// centre bias.
fn evaluate(g: &Game, me: usize) -> i64 {
    let w = g.width as isize;
    let h = g.height as isize;
    let len = g.win_len as isize;
    if len <= 0 {
        return 0;
    }
    let me_mark = g.seats[me];
    let mut score: i64 = 0;
    let dirs: [(isize, isize); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

    for y in 0..h {
        for x in 0..w {
            for (dx, dy) in dirs {
                let ex = x + dx * (len - 1);
                let ey = y + dy * (len - 1);
                if ex < 0 || ey < 0 || ex >= w || ey >= h {
                    continue;
                }
                let mut mine = 0i64;
                let mut theirs = 0i64;
                let mut blocked = false;
                for i in 0..len {
                    let cx = (x + dx * i) as usize;
                    let cy = (y + dy * i) as usize;
                    if g.blocked[cy][cx] {
                        blocked = true;
                        break;
                    }
                    if let Some(m) = g.cells[cy][cx] {
                        if m == me_mark {
                            mine += 1;
                        } else {
                            theirs += 1;
                        }
                    }
                }
                if blocked {
                    continue;
                }
                if mine > 0 && theirs > 0 {
                    continue;
                }
                if mine > 0 {
                    score += window_weight(mine, len);
                } else if theirs > 0 {
                    score -= window_weight(theirs, len);
                }
            }
        }
    }

    // Centre preference: closer to the middle is slightly better.
    let cx = (g.width as f64 - 1.0) / 2.0;
    let cy = (g.height as f64 - 1.0) / 2.0;
    for y in 0..g.height {
        for x in 0..g.width {
            if g.cells[y][x] == Some(me_mark) {
                let d = (x as f64 - cx).abs() + (y as f64 - cy).abs();
                score += ((g.width + g.height) as f64 - d).max(0.0) as i64;
            }
        }
    }
    score
}

fn window_weight(count: i64, len: isize) -> i64 {
    if count >= len as i64 {
        return WIN / 2;
    }
    match count {
        1 => 1,
        2 => 12,
        3 => 120,
        4 => 1400,
        _ => 8000,
    }
}

/// Local neighbourhood score used only for move ordering: rewards placing
/// next to own marks and next to opponent marks (contesting lines).
fn local_score(g: &Game, x: usize, y: usize, turn: usize) -> i64 {
    let me_mark = g.seats[turn.min(g.seats.len() - 1)];
    let mut score = 0i64;
    for dy in -2isize..=2 {
        for dx in -2isize..=2 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx < 0 || ny < 0 || nx >= g.width as isize || ny >= g.height as isize {
                continue;
            }
            if let Some(m) = g.cells[ny as usize][nx as usize] {
                let w = if dx.abs() <= 1 && dy.abs() <= 1 { 3 } else { 1 };
                score += if m == me_mark { w } else { w / 2 };
            }
        }
    }
    score
}

fn move_order_bias(g: &Game, x: usize, y: usize, turn: usize) -> i64 {
    let _ = turn;
    let cx = (g.width as isize - 1) / 2;
    let cy = (g.height as isize - 1) / 2;
    let d = (x as isize - cx).abs() + (y as isize - cy).abs();
    -(d as i64)
}

/// Playable cells, pruned to cells near existing marks when the board is big.
fn candidate_moves(g: &Game, limit: usize) -> Vec<(usize, usize)> {
    let mut all: Vec<(usize, usize)> = Vec::new();
    for y in 0..g.height {
        for x in 0..g.width {
            if g.is_playable(x, y) {
                all.push((x, y));
            }
        }
    }
    if all.len() <= limit {
        return all;
    }
    let has_marks = !g.history.is_empty();
    let mut near: Vec<(usize, usize)> = Vec::new();
    if has_marks && g.mode != Mode::Simple {
        for &(x, y) in &all {
            let close = (0..g.height).any(|yy| {
                (0..g.width).any(|xx| {
                    g.cells[yy][xx].is_some()
                        && (xx as isize - x as isize).abs() <= 2
                        && (yy as isize - y as isize).abs() <= 2
                })
            });
            if close {
                near.push((x, y));
            }
        }
    }
    let mut pool = if near.is_empty() { all } else { near };
    let cx = (g.width as f64 - 1.0) / 2.0;
    let cy = (g.height as f64 - 1.0) / 2.0;
    pool.sort_by(|a, b| {
        let da = (a.0 as f64 - cx).abs() + (a.1 as f64 - cy).abs();
        let db = (b.0 as f64 - cx).abs() + (b.1 as f64 - cy).abs();
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
    });
    pool.truncate(limit);
    pool
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::commands::builtin::serve::xo::engine::{Game, Mark, Mode, Status};

    fn play(g: &mut Game, mv: (usize, usize)) {
        g.play(mv.0, mv.1).unwrap();
    }

    #[test]
    fn bot_takes_immediate_win() {
        // Simple 3x3: O at (0,0),(1,0); X at (0,1),(1,1); O to move -> (2,0) wins.
        let mut g = Game::new(Mode::Simple, &[Mark::O, Mark::X], 1, 0, 4);
        for (x, y) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            g.play(x, y).unwrap();
        }
        assert_eq!(g.turn, 0);
        let mv = choose_move(&g, Difficulty::Medium).unwrap();
        assert_eq!(mv, (2, 0));
    }

    #[test]
    fn bot_blocks_opponent_win() {
        // O (0,0), X (1,1), O (1,0), X (0,2), O (2,2) -> O threatens (2,0), X to move
        let mut g = Game::new(Mode::Simple, &[Mark::O, Mark::X], 1, 0, 4);
        for (x, y) in [(0, 0), (1, 1), (1, 0), (0, 2), (2, 2)] {
            g.play(x, y).unwrap();
        }
        assert_eq!(g.turn, 1);
        let mv = choose_move(&g, Difficulty::Hard).unwrap();
        assert_eq!(mv, (2, 0));
    }

    #[test]
    fn hard_never_loses_simple_as_second_player() {
        // Hard (X) answers every possible O opening against a deterministic
        // random opponent: exact minimax must draw or win every game.
        for first in 0..3usize {
            for fy in 0..3usize {
                for seed in 0..4u64 {
                    let mut g = Game::new(Mode::Simple, &[Mark::O, Mark::X], seed, 0, 4);
                    play(&mut g, (first, fy));
                    let mut rng = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let mut guard = 0;
                    while g.status == Status::Playing && guard < 20 {
                        guard += 1;
                        let mv = if g.turn == 1 {
                            choose_move(&g, Difficulty::Hard).expect("hard move")
                        } else {
                            let mut cells = Vec::new();
                            for y in 0..3 {
                                for x in 0..3 {
                                    if g.is_playable(x, y) {
                                        cells.push((x, y));
                                    }
                                }
                            }
                            rng = rng
                                .wrapping_mul(6364136223846793005)
                                .wrapping_add(1442695040888963407);
                            cells[(rng >> 33) as usize % cells.len()]
                        };
                        play(&mut g, mv);
                    }
                    assert_ne!(
                        g.winner,
                        Some(0),
                        "Hard lost as X (first O=({first},{fy}), seed {seed})"
                    );
                }
            }
        }
    }

    #[test]
    fn hard_wins_simple_as_first_player_against_random() {
        for seed in 0..8u64 {
            let mut g = Game::new(Mode::Simple, &[Mark::O, Mark::X], seed, 0, 4);
            let mut rng = seed.wrapping_mul(2862933555777941757).wrapping_add(3037000493);
            let mut guard = 0;
            while g.status == Status::Playing && guard < 20 {
                guard += 1;
                let mv = if g.turn == 0 {
                    choose_move(&g, Difficulty::Hard).expect("hard move")
                } else {
                    let mut cells = Vec::new();
                    for y in 0..3 {
                        for x in 0..3 {
                            if g.is_playable(x, y) {
                                cells.push((x, y));
                            }
                        }
                    }
                    rng = rng.wrapping_mul(2862933555777941757).wrapping_add(3037000493);
                    cells[(rng >> 33) as usize % cells.len()]
                };
                play(&mut g, mv);
            }
            assert_ne!(g.winner, Some(1), "Hard lost as O (seed {seed})");
        }
    }

    #[test]
    fn bot_handles_scomplex_blackholes() {
        let g = Game::new(Mode::SComplex, &[Mark::O, Mark::X], 42, 12, 4);
        let mv = choose_move(&g, Difficulty::Medium).unwrap();
        assert!(g.is_playable(mv.0, mv.1));
    }

    #[test]
    fn hard_complex_and_scomplex_move_quickly_and_legally() {
        for mode in [Mode::Complex, Mode::SComplex] {
            let mut g = Game::new(mode, &[Mark::O, Mark::X], 77, 8, 4);
            for (x, y) in [(2, 2), (2, 1), (1, 2), (3, 2), (2, 3)] {
                if g.status == Status::Playing && g.is_playable(x, y) {
                    let _ = g.play(x, y);
                }
            }
            let start = Instant::now();
            let mv = choose_move(&g, Difficulty::Hard).expect("hard move");
            let elapsed = start.elapsed();
            assert!(g.is_playable(mv.0, mv.1), "{mode:?} hard picked illegal {mv:?}");
            assert!(elapsed < Duration::from_secs(2), "{mode:?} hard took {elapsed:?}");
        }
    }

    #[test]
    fn bot_vs_bot_simple_terminates() {
        let mut g = Game::new(Mode::Simple, &[Mark::O, Mark::X], 5, 0, 4);
        let mut turns = 0;
        while g.status == Status::Playing && turns < 12 {
            let diff = if g.turn == 0 {
                Difficulty::Hard
            } else {
                Difficulty::Medium
            };
            let mv = choose_move(&g, diff).expect("bot move");
            play(&mut g, mv);
            turns += 1;
        }
        assert_ne!(g.status, Status::Playing);
        assert!(turns <= 9);
    }
}
