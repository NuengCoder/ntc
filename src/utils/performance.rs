//! Cached runtime display switches.
//!
//! `high_performance_mode` lives in the global config, but prompt and tree
//! rendering read it often. Keep the effective value in one atomic so the hot
//! paths never need the config lock; every config load/swap/update refreshes it.

use std::sync::atomic::{AtomicBool, Ordering};

static HIGH_PERFORMANCE: AtomicBool = AtomicBool::new(false);

/// Update the cached flag after a config load or setter.
pub(crate) fn set_high_performance(enabled: bool) {
    HIGH_PERFORMANCE.store(enabled, Ordering::Relaxed);
}

/// True while the compact, quieter high-performance display mode is active.
pub(crate) fn high_performance() -> bool {
    HIGH_PERFORMANCE.load(Ordering::Relaxed)
}
