//! Background preloading — Yazi's preloader in miniature.
//!
//! Every preview is computed off the UI thread and parked in a keyed
//! cache; the render path only ever *reads* it (and falls back to a
//! synchronous compute on a cold miss, so behaviour never depends on a
//! race). Keys carry the file signature (`len` + `mtime`) and the exact
//! geometry, so a stale entry can never be shown: a resize or an edit
//! simply produces a different key.
//!
//! Two worker threads consume jobs from one channel. A monotonically
//! increasing *generation* is attached to each job: when the cursor
//! moves, old jobs are abandoned instead of finished (Yazi's
//! discardable tasks), which stops a fast scroll from queueing a page
//! of work behind the item the user is actually looking at.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use super::image::{ImageMode, ImagePreview};

/// How many finished previews to keep. Big enough for a page or three
/// of scrolling, small enough that a huge `Vec<String>` preview cannot
/// pile up unboundedly.
const MAX_TEXT: usize = 64;
const MAX_GRID: usize = 32;
const MAX_LISTINGS: usize = 16;

/// Worker count: previews are I/O + CPU, two threads overlap decode
/// with the UI without starving the main thread on small machines.
const WORKERS: usize = 2;

/// Text-preview cache key: file signature + requested height.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TextKey {
    pub path: PathBuf,
    pub len: u64,
    pub mtime: u64,
    pub max_lines: usize,
}

/// Image-grid cache key: file signature + panel geometry + density.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GridKey {
    pub path: PathBuf,
    pub len: u64,
    pub mtime: u64,
    pub cols: usize,
    pub rows: usize,
    pub half: bool,
}

/// One directory entry as scanned by a worker (state-independent, so
/// the cache does not depend on `NfeState` types).
#[derive(Debug, Clone)]
pub struct RawEntry {
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: SystemTime,
}

/// A cached preview payload.
#[derive(Debug, Clone)]
pub enum Preview {
    Text(Vec<String>),
    Grid(ImagePreview),
    /// The compute failed; the render path shows the message instead of
    /// retrying the same expensive work every frame.
    Failed(String),
}

/// Result of asking for an image grid.
#[derive(Debug, Clone)]
pub enum GridResult {
    Grid(ImagePreview),
    Failed(String),
}

struct Listing {
    mtime: u64,
    entries: Vec<RawEntry>,
}

#[derive(Default)]
struct Store {
    generation: u64,
    text: HashMap<TextKey, Preview>,
    grid: HashMap<GridKey, Preview>,
    listings: HashMap<PathBuf, Listing>,
    pending: HashSet<String>,
    tx: Option<Sender<Job>>,
}

static STORE: OnceLock<Mutex<Store>> = OnceLock::new();

fn store() -> std::sync::MutexGuard<'static, Store> {
    STORE
        .get_or_init(|| Mutex::new(Store::default()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

enum Job {
    Text {
        key: TextKey,
        max_lines: usize,
        gen: u64,
    },
    Grid {
        key: GridKey,
        cols: usize,
        rows: usize,
        gen: u64,
    },
    Listing {
        dir: PathBuf,
        gen: u64,
    },
}

/// mtime as nanos since the epoch (0 when unavailable).
fn mtime_of(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// Build a text key from a file's current signature.
pub fn text_key(path: &Path, max_lines: usize) -> Option<TextKey> {
    let meta = std::fs::metadata(path).ok()?;
    Some(TextKey {
        path: path.to_path_buf(),
        len: meta.len(),
        mtime: mtime_of(&meta),
        max_lines,
    })
}

/// Build a grid key from a file's current signature.
pub fn grid_key(path: &Path, cols: usize, rows: usize, mode: ImageMode) -> Option<GridKey> {
    let meta = std::fs::metadata(path).ok()?;
    Some(GridKey {
        path: path.to_path_buf(),
        len: meta.len(),
        mtime: mtime_of(&meta),
        cols,
        rows,
        half: matches!(mode, ImageMode::Half),
    })
}

/// Current generation. Bumping it abandons queued work.
pub fn bump_generation() -> u64 {
    let mut s = store();
    s.generation += 1;
    s.generation
}

pub fn generation() -> u64 {
    store().generation
}

/// True when a job for `tag` is neither pending nor complete.
fn claim<F: FnOnce(&mut Store) -> bool>(tag: String, check: F) -> bool {
    let mut s = store();
    if s.pending.contains(&tag) || !check(&mut s) {
        return false;
    }
    s.pending.insert(tag);
    true
}

fn ensure_workers() {
    let mut s = store();
    if s.tx.is_some() {
        return;
    }
    let (tx, rx) = mpsc::channel::<Job>();
    s.tx = Some(tx);
    let rx = std::sync::Arc::new(Mutex::new(rx));
    for i in 0..WORKERS {
        let rx = rx.clone();
        let spawned = std::thread::Builder::new()
            .name(format!("nfe-preload-{}", i))
            .spawn(move || loop {
                let job = {
                    let guard = match rx.lock() {
                        Ok(g) => g,
                        Err(e) => e.into_inner(),
                    };
                    guard.recv()
                };
                match job {
                    Ok(job) => run(job),
                    Err(_) => break,
                }
            });
        if spawned.is_err() {
            // No thread: the synchronous fallback in the render path
            // still produces correct (just un-preloaded) output.
            break;
        }
    }
}

/// Compute one job and publish it. Stale generations are dropped
/// before the expensive part runs.
fn run(job: Job) {
    match job {
        Job::Text {
            key,
            max_lines,
            gen,
        } => {
            if generation() > gen {
                finish_miss(&key_tag(&key));
                return;
            }
            let value = match super::render::read_preview_lines(&key.path, max_lines) {
                Some((mut lines, truncated)) => {
                    if truncated {
                        lines.push("... (file truncated)".to_string());
                    }
                    Preview::Text(lines)
                }
                None => Preview::Failed("(cannot read file)".to_string()),
            };
            let mut s = store();
            s.pending.remove(&key_tag(&key));
            insert_text(&mut s, key, value);
        }
        Job::Grid {
            key,
            cols,
            rows,
            gen,
        } => {
            if generation() > gen {
                finish_miss(&grid_tag(&key));
                return;
            }
            let mode = if key.half {
                ImageMode::Half
            } else {
                ImageMode::Sextant
            };
            let value = match super::image::load_grid(&key.path, cols, rows, mode) {
                Ok(grid) => Preview::Grid(grid),
                Err(e) => Preview::Failed(format!("(cannot preview image: {})", e)),
            };
            let mut s = store();
            s.pending.remove(&grid_tag(&key));
            insert_grid(&mut s, key, value);
        }
        Job::Listing { dir, gen } => {
            if generation() > gen {
                finish_miss(&list_tag(&dir));
                return;
            }
            let entries = scan_dir(&dir);
            let mut s = store();
            s.pending.remove(&list_tag(&dir));
            if let Some((mtime, entries)) = entries {
                if s.listings.len() >= MAX_LISTINGS {
                    s.listings.clear();
                }
                s.listings.insert(dir, Listing { mtime, entries });
            }
        }
    }
}

fn finish_miss(tag: &str) {
    let mut s = store();
    s.pending.remove(tag);
}

fn key_tag(k: &TextKey) -> String {
    format!(
        "t:{}:{}:{}:{}",
        k.path.display(),
        k.len,
        k.mtime,
        k.max_lines
    )
}

fn grid_tag(k: &GridKey) -> String {
    format!(
        "g:{}:{}:{}:{}:{}:{}",
        k.path.display(),
        k.len,
        k.mtime,
        k.cols,
        k.rows,
        k.half
    )
}

fn list_tag(dir: &Path) -> String {
    format!("l:{}", dir.display())
}

fn insert_text(s: &mut Store, key: TextKey, value: Preview) {
    if s.text.len() >= MAX_TEXT {
        s.text.clear();
    }
    s.text.insert(key, value);
}

fn insert_grid(s: &mut Store, key: GridKey, value: Preview) {
    if s.grid.len() >= MAX_GRID {
        s.grid.clear();
    }
    s.grid.insert(key, value);
}

/// Scan a directory into raw entries (shared by the worker and the
/// synchronous fallback).
pub fn scan_dir(dir: &Path) -> Option<(u64, Vec<RawEntry>)> {
    let meta = std::fs::metadata(dir).ok()?;
    let mtime = mtime_of(&meta);
    let read = std::fs::read_dir(dir).ok()?;
    let mut entries = Vec::new();
    for e in read.flatten() {
        let Ok(meta) = e.metadata() else { continue };
        entries.push(RawEntry {
            path: e.path(),
            is_dir: meta.is_dir(),
            size: meta.len(),
            modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        });
    }
    Some((mtime, entries))
}

/// Cached listing for `dir`, validated against the directory's current
/// mtime (a create/delete/rename changes it).
pub fn listing(dir: &Path) -> Option<Vec<RawEntry>> {
    let now = std::fs::metadata(dir).ok().map(|m| mtime_of(&m))?;
    let s = store();
    let l = s.listings.get(dir)?;
    (l.mtime == now).then(|| l.entries.clone())
}

/// Warm the listing cache from a scan the UI thread already did.
pub fn put_listing(dir: &Path, mtime: u64, entries: Vec<RawEntry>) {
    let mut s = store();
    if s.listings.len() >= MAX_LISTINGS {
        s.listings.clear();
    }
    s.listings.insert(dir.to_path_buf(), Listing { mtime, entries });
}

/// Read a finished text preview.
pub fn get_text(key: &TextKey) -> Option<Preview> {
    store().text.get(key).cloned()
}

/// Read a finished image grid.
pub fn get_grid(key: &GridKey) -> Option<GridResult> {
    store().grid.get(key).cloned().map(|p| match p {
        Preview::Grid(g) => GridResult::Grid(g),
        Preview::Failed(e) => GridResult::Failed(e),
        Preview::Text(_) => GridResult::Failed("(bad cache entry)".to_string()),
    })
}

/// Store a text preview computed synchronously (so it is never redone).
pub fn put_text(key: TextKey, value: Preview) {
    let mut s = store();
    s.text.remove(&key);
    insert_text(&mut s, key, value);
}

/// Store a grid computed synchronously.
pub fn put_grid(key: GridKey, value: Preview) {
    let mut s = store();
    s.grid.remove(&key);
    insert_grid(&mut s, key, value);
}

/// Queue a text preview (no-op when already pending/finished).
pub fn request_text(key: TextKey, gen: u64) -> bool {
    ensure_workers();
    let tag = key_tag(&key);
    let max_lines = key.max_lines;
    if !claim(tag.clone(), |s| !s.text.contains_key(&key)) {
        return false;
    }
    enqueue(Job::Text { key, max_lines, gen }, &tag)
}

/// Queue an image grid (no-op when already pending/finished).
pub fn request_grid(key: GridKey, cols: usize, rows: usize, gen: u64) -> bool {
    ensure_workers();
    let tag = grid_tag(&key);
    if !claim(tag.clone(), |s| !s.grid.contains_key(&key)) {
        return false;
    }
    enqueue(Job::Grid { key, cols, rows, gen }, &tag)
}

/// Queue a directory scan.
pub fn request_listing(dir: &Path, gen: u64) -> bool {
    ensure_workers();
    let tag = list_tag(dir);
    if !claim(tag.clone(), |s| !s.listings.contains_key(dir)) {
        return false;
    }
    enqueue(
        Job::Listing {
            dir: dir.to_path_buf(),
            gen,
        },
        &tag,
    )
}

fn enqueue(job: Job, tag: &str) -> bool {
    let tx = store().tx.clone();
    match tx {
        Some(tx) if tx.send(job).is_ok() => true,
        _ => {
            finish_miss(tag);
            false
        }
    }
}

/// `(text entries, grid entries, cached listings)` — for `nfe env`.
pub fn stats() -> (usize, usize, usize) {
    let s = store();
    (s.text.len(), s.grid.len(), s.listings.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ntc_pre_{}_{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn text_cache_roundtrip_and_signature_invalidation() {
        let dir = tree("text");
        let file = dir.join("a.txt");
        std::fs::write(&file, "one\ntwo\nthree\n").unwrap();
        let key = text_key(&file, 10).unwrap();
        assert!(get_text(&key).is_none());

        let lines = super::super::render::read_preview_lines(&file, 10)
            .map(|(l, _)| l)
            .unwrap();
        put_text(key.clone(), Preview::Text(lines.clone()));
        match get_text(&key) {
            Some(Preview::Text(got)) => assert_eq!(got, lines),
            other => panic!("expected text, got {:?}", other),
        }

        // Rewrite the file: a new signature must not hit the old entry.
        std::fs::write(&file, "changed\n").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_len(20)
            .unwrap();
        let key2 = text_key(&file, 10).unwrap();
        assert_ne!(key, key2);
        assert!(get_text(&key2).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn grid_keys_carry_geometry_and_density() {
        let dir = tree("grid");
        let file = dir.join("a.png");
        std::fs::write(&file, b"x").unwrap();
        let sext = grid_key(&file, 40, 20, ImageMode::Sextant).unwrap();
        let half = grid_key(&file, 40, 20, ImageMode::Half).unwrap();
        let other = grid_key(&file, 30, 20, ImageMode::Sextant).unwrap();
        assert_ne!(sext, half);
        assert_ne!(sext, other);
        assert_ne!(grid_tag(&sext), grid_tag(&half));
    }

    #[test]
    fn listing_roundtrip_and_mtime_validation() {
        let dir = tree("listing");
        std::fs::write(dir.join("a.txt"), "x").unwrap();
        std::fs::create_dir(dir.join("sub")).unwrap();
        let (mtime, raw) = scan_dir(&dir).unwrap();
        assert_eq!(raw.len(), 2);
        assert!(raw.iter().any(|e| e.is_dir));
        put_listing(&dir, mtime, raw);
        assert_eq!(listing(&dir).unwrap().len(), 2);

        // Touching the directory invalidates the entry.
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(dir.join("b.txt"), "y").unwrap();
        let now = std::fs::metadata(&dir)
            .and_then(|m| m.modified())
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;
        if now != mtime {
            assert!(listing(&dir).is_none());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_computes_text_preview() {
        let dir = tree("worker");
        let file = dir.join("w.txt");
        std::fs::write(&file, "alpha\nbeta\n").unwrap();
        let key = text_key(&file, 5).unwrap();
        let gen = bump_generation();
        assert!(request_text(key.clone(), gen));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            if let Some(Preview::Text(lines)) = get_text(&key) {
                assert_eq!(lines.first().map(String::as_str), Some("alpha"));
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "worker never produced the preview"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn generation_bump_abandons_queued_work() {
        let dir = tree("gen");
        let file = dir.join("g.txt");
        std::fs::write(&file, "x\n").unwrap();
        let key = text_key(&file, 5).unwrap();
        let old = bump_generation();
        bump_generation();
        // A job tagged with the old generation must not publish.
        run(Job::Text {
            key: key.clone(),
            max_lines: 5,
            gen: old,
        });
        assert!(get_text(&key).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
