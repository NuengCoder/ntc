//! Non-blocking dynamic completion for exported plugin commands.
//!
//! The hint pipeline runs on every keystroke, so it must never spawn and wait
//! for a plugin. [`direct_candidates`] only reads a small cache:
//!
//! - a fresh entry is returned immediately;
//! - a stale entry is returned immediately while a worker refreshes it;
//! - a miss returns nothing for this keystroke and starts a worker.
//!
//! Workers re-check trust and the manifest hash, use the short runtime
//! completion timeout, discard stderr and effects, and sanitize every
//! candidate before inserting it into the bounded cache.

use std::collections::{HashMap, HashSet};
use std::env;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::manifest::CompletionPolicy;
use super::registry::DirectCommand;
use super::store::{self, PluginStore, Status};
use super::{execute, runtime};

/// How long a cached completion answer stays fresh.
const TTL: Duration = Duration::from_secs(3);
/// Bounded cache; the oldest entry is evicted when this is exceeded.
const MAX_ENTRIES: usize = 128;
/// Do not let a burst of keystrokes start an unbounded number of workers.
const MAX_INFLIGHT: usize = 8;
/// Total candidates accepted from one response.
const MAX_CANDIDATES: usize = 100;
/// Longest accepted candidate, in bytes.
const MAX_CANDIDATE_LEN: usize = 512;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    plugin_id: String,
    manifest_hash: String,
    command: String,
    line: String,
    cwd: String,
    locale: String,
}

#[derive(Clone)]
struct Entry {
    candidates: Vec<String>,
    fetched: Instant,
}

#[derive(Default)]
struct Cache {
    entries: HashMap<Key, Entry>,
    inflight: HashSet<Key>,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(Cache::default()));

fn cache() -> MutexGuard<'static, Cache> {
    CACHE.lock().unwrap_or_else(|err| err.into_inner())
}

/// Dynamic candidates for one direct command invocation.
///
/// `line` is the full line before the cursor (for plugin context); `tail` is
/// the active pipeline segment, used to derive `args`; `last_frag` is the word
/// being typed. The cache is keyed by the stable prefix before that word, so a
/// worker started at `fetch ex` is still useful for `fetch exam`.
///
/// Only commands whose manifest says `completion = "dynamic"` start a worker.
pub(crate) fn direct_candidates(
    direct: &DirectCommand,
    line: &str,
    tail: &str,
    last_frag: &str,
) -> Vec<String> {
    if direct.completion != CompletionPolicy::Dynamic || line.is_empty() {
        return Vec::new();
    }
    let Ok(cwd) = env::current_dir() else {
        return Vec::new();
    };
    let locale = execute::locale_code().to_string();
    let key = key_for(direct, line, last_frag, &cwd, &locale);

    let direct = direct.clone();
    let line = line.to_string();
    let args = completion_args(tail).to_string();
    cached_or_schedule(key, move || {
        fetch_candidates(&direct, &line, &args, &cwd, &locale).unwrap_or_default()
    })
}

fn key_for(
    direct: &DirectCommand,
    line: &str,
    last_frag: &str,
    cwd: &std::path::Path,
    locale: &str,
) -> Key {
    Key {
        plugin_id: direct.plugin_id.clone(),
        manifest_hash: direct.manifest_hash.clone(),
        command: direct.command.clone(),
        line: cache_prefix(line, last_frag),
        cwd: cwd.to_string_lossy().into_owned(),
        locale: locale.to_string(),
    }
}

/// Seed a fresh cache entry for the hint integration tests.
#[cfg(test)]
pub(crate) fn seed_for_test(
    direct: &DirectCommand,
    line: &str,
    last_frag: &str,
    candidates: Vec<String>,
) {
    let Ok(cwd) = env::current_dir() else {
        return;
    };
    let key = key_for(direct, line, last_frag, &cwd, &execute::locale_code());
    cache().entries.insert(
        key,
        Entry {
            candidates: sanitize_candidates(candidates),
            fetched: Instant::now(),
        },
    );
}

/// Stable part of the line before the word currently being completed.
fn cache_prefix(line: &str, last_frag: &str) -> String {
    if last_frag.is_empty() {
        return line.to_string();
    }
    line.strip_suffix(last_frag).unwrap_or(line).to_string()
}

/// Raw argument string after the direct command name, preserving quoting and a
/// trailing space. `tail` starts with the command name.
fn completion_args(tail: &str) -> &str {
    match tail.find(|c: char| c.is_whitespace()) {
        Some(index) => tail[index..].trim_start(),
        None => "",
    }
}

/// Return a cached answer immediately, scheduling a refresh when needed.
fn cached_or_schedule<F>(key: Key, fetch: F) -> Vec<String>
where
    F: FnOnce() -> Vec<String> + Send + 'static,
{
    let now = Instant::now();
    let (cached, refresh) = {
        let cache = cache();
        match cache.entries.get(&key) {
            Some(entry) if now.saturating_duration_since(entry.fetched) < TTL => {
                (entry.candidates.clone(), false)
            }
            Some(entry) => (entry.candidates.clone(), true),
            None => (Vec::new(), true),
        }
    };
    if refresh {
        schedule(key, fetch);
    }
    cached
}

fn schedule<F>(key: Key, fetch: F)
where
    F: FnOnce() -> Vec<String> + Send + 'static,
{
    {
        let mut cache = cache();
        if cache.inflight.contains(&key) || cache.inflight.len() >= MAX_INFLIGHT {
            return;
        }
        cache.inflight.insert(key.clone());
    }

    let thread_key = key.clone();
    let spawned = std::thread::Builder::new()
        .name("ntc-plugin-complete".into())
        .spawn(move || {
            let _inflight = InflightGuard(thread_key.clone());
            let candidates = sanitize_candidates(fetch());
            let mut cache = cache();
            cache.entries.insert(
                thread_key,
                Entry {
                    candidates,
                    fetched: Instant::now(),
                },
            );
            evict(&mut cache);
        });
    if spawned.is_err() {
        cache().inflight.remove(&key);
    }
}

struct InflightGuard(Key);

impl Drop for InflightGuard {
    fn drop(&mut self) {
        cache().inflight.remove(&self.0);
    }
}

fn evict(cache: &mut Cache) {
    while cache.entries.len() > MAX_ENTRIES {
        let oldest = cache
            .entries
            .iter()
            .min_by_key(|(_, entry)| entry.fetched)
            .map(|(key, _)| key.clone());
        let Some(oldest) = oldest else {
            break;
        };
        cache.entries.remove(&oldest);
    }
}

/// Re-read the plugin before running completion. A stale registry entry (the
/// plugin was untrusted, disabled or edited after the hint index loaded) must
/// not execute anything.
fn fetch_candidates(
    direct: &DirectCommand,
    line: &str,
    args: &str,
    cwd: &std::path::Path,
    locale: &str,
) -> anyhow::Result<Vec<String>> {
    let store = PluginStore::user();
    let Some((plugin, _project)) = store.locate(&direct.plugin_id) else {
        return Ok(Vec::new());
    };
    if plugin.status() != Status::Enabled || plugin.manifest_hash != direct.manifest_hash {
        return Ok(Vec::new());
    }
    let entry = store::entry_path(&plugin.dir, &plugin.manifest)?;
    runtime::complete(
        &entry,
        &plugin.dir,
        &direct.command,
        line,
        args,
        cwd,
        locale,
        runtime::COMPLETION_TIMEOUT,
    )
}

/// Completion output is untrusted: strip ANSI, reject control characters and
/// oversized values, deduplicate and cap the list.
fn sanitize_candidates(raw: Vec<String>) -> Vec<String> {
    let mut out = Vec::with_capacity(raw.len().min(MAX_CANDIDATES));
    for raw in raw {
        let stripped = crate::shell::pipeline::strip_ansi_text(&raw);
        let text = stripped.trim();
        if text.is_empty() || text.len() > MAX_CANDIDATE_LEN || text.chars().any(|c| c.is_control())
        {
            continue;
        }
        out.push(text.to_string());
    }
    out.sort();
    out.dedup();
    out.truncate(MAX_CANDIDATES);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn key(name: &str) -> Key {
        Key {
            plugin_id: format!("com.example.{name}"),
            manifest_hash: "hash".into(),
            command: "fetch".into(),
            line: format!("fetch {name}"),
            cwd: ".".into(),
            locale: "en".into(),
        }
    }

    fn wait_for(key: &Key, expected: &[&str]) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let current = cache()
                .entries
                .get(key)
                .map(|entry| entry.candidates.clone());
            if let Some(candidates) = current {
                if candidates == expected {
                    return candidates;
                }
            }
            assert!(
                Instant::now() < deadline,
                "completion cache did not refresh"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn args_preserve_quotes_and_trailing_space() {
        assert_eq!(completion_args("fetch"), "");
        assert_eq!(completion_args("fetch "), "");
        assert_eq!(completion_args("fetch https://exa"), "https://exa");
        assert_eq!(completion_args("fetch \"a b\" "), "\"a b\" ");
    }

    #[test]
    fn cache_prefix_ignores_the_active_word() {
        assert_eq!(cache_prefix("fetch ", ""), "fetch ");
        assert_eq!(cache_prefix("fetch ex", "ex"), "fetch ");
        assert_eq!(cache_prefix("fetch one tw", "tw"), "fetch one ");
        assert_eq!(cache_prefix("ls | fetch ex", "ex"), "ls | fetch ");
    }

    #[test]
    fn miss_returns_empty_then_worker_fills_the_cache() {
        let key = key("miss");
        let (tx, rx) = mpsc::channel();
        let first = cached_or_schedule(key.clone(), move || {
            tx.send(()).unwrap();
            vec!["beta".into(), "alpha".into()]
        });
        assert!(first.is_empty());
        rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(wait_for(&key, &["alpha", "beta"]), vec!["alpha", "beta"]);

        let hit = cached_or_schedule(key.clone(), || panic!("fresh cache hit fetched again"));
        assert_eq!(hit, vec!["alpha", "beta"]);
        cache().entries.remove(&key);
    }

    #[test]
    fn stale_entry_returns_immediately_and_refreshes_in_background() {
        let key = key("stale");
        cache().entries.insert(
            key.clone(),
            Entry {
                candidates: vec!["old".into()],
                fetched: Instant::now() - TTL - Duration::from_secs(1),
            },
        );
        let fresh = cached_or_schedule(key.clone(), || vec!["new".into()]);
        assert_eq!(fresh, vec!["old"]);
        assert_eq!(wait_for(&key, &["new"]), vec!["new"]);
        cache().entries.remove(&key);
    }

    #[test]
    fn candidates_are_sanitized_bounded_and_sorted() {
        let long = "x".repeat(MAX_CANDIDATE_LEN + 1);
        let raw = vec![
            "\x1b[32mred\x1b[0m".into(),
            " red ".into(),
            "line\nbreak".into(),
            "tab\tvalue".into(),
            String::new(),
            long,
            "z".into(),
            "a".into(),
        ];
        assert_eq!(
            sanitize_candidates(raw),
            vec!["a".to_string(), "red".to_string(), "z".to_string()]
        );

        let many: Vec<String> = (0..MAX_CANDIDATES + 20)
            .map(|index| format!("v{index:03}"))
            .collect();
        assert_eq!(sanitize_candidates(many).len(), MAX_CANDIDATES);
    }
}
