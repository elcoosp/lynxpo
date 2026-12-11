//! `strata-m-image` — the portable core for the `image` module.
//!
//! The core owns prefetch/cache state: which URIs are currently loading
//! and which are cached (with byte sizes). Native shims perform the
//! actual image loads and call [`ImageCache::complete_prefetch`] when a
//! load finishes.
//!
//! The module spec (`spec/image.spec.ts`) maps:
//! - `getCacheSize()` → [`ImageCache::cache_size`],
//! - `clearCache()` → [`ImageCache::clear_cache`],
//! - `prefetch(url)` → [`ImageCache::prefetch`],
//! - `isImageLoading(uri)` → [`ImageCache::is_image_loading`],
//! - `cancelLoading(uri)` → [`ImageCache::cancel_loading`].
//!
//! The legacy twins were stubs returning `0`/`false`; this core
//! implements the intended Expo surface semantics. No panics: empty or
//! unknown URIs are ordinary `false` results.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::collections::{HashMap, HashSet};

/// Prefetch/cache state for one image pipeline.
#[derive(Debug, Default)]
pub struct ImageCache {
    /// URIs with a load currently in flight.
    in_flight: HashSet<String>,
    /// Cached URI → byte size.
    entries: HashMap<String, u64>,
}

impl ImageCache {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Begin loading `url`. Returns `true` when a new load was started;
    /// `false` for an empty URI, an already-cached URI, or a load already
    /// in flight.
    pub fn prefetch(&mut self, url: &str) -> bool {
        if url.is_empty() || self.entries.contains_key(url) {
            return false;
        }
        self.in_flight.insert(url.to_string())
    }

    /// Record a finished load: move `uri` from in-flight to cached with
    /// its byte `size`. Returns `true` when the URI was in flight.
    pub fn complete_prefetch(&mut self, uri: &str, size: u64) -> bool {
        if self.in_flight.remove(uri) {
            self.entries.insert(uri.to_string(), size);
            true
        } else {
            false
        }
    }

    /// Whether a load for `uri` is currently in flight.
    #[must_use]
    pub fn is_image_loading(&self, uri: &str) -> bool {
        self.in_flight.contains(uri)
    }

    /// Cancel any in-flight load for `uri`. Returns `true` when a load
    /// was actually cancelled. Cached entries are untouched.
    pub fn cancel_loading(&mut self, uri: &str) -> bool {
        self.in_flight.remove(uri)
    }

    /// Total cached bytes across all entries.
    #[must_use]
    pub fn cache_size(&self) -> u64 {
        self.entries.values().sum()
    }

    /// Number of cached entries.
    #[must_use]
    pub fn cached_count(&self) -> usize {
        self.entries.len()
    }

    /// Evict every cached entry. In-flight loads are not cancelled.
    pub fn clear_cache(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefetch_lifecycle_to_cached_size() {
        let mut cache = ImageCache::new();
        assert!(cache.prefetch("file:///sample.png"));
        assert!(cache.is_image_loading("file:///sample.png"));
        assert_eq!(cache.cache_size(), 0);

        assert!(cache.complete_prefetch("file:///sample.png", 2048));
        assert!(!cache.is_image_loading("file:///sample.png"));
        assert_eq!(cache.cache_size(), 2048);
        assert_eq!(cache.cached_count(), 1);
    }

    #[test]
    fn duplicate_cached_and_empty_prefetch_rejected() {
        let mut cache = ImageCache::new();
        assert!(!cache.prefetch(""));
        assert!(cache.prefetch("a.png"));
        assert!(!cache.prefetch("a.png"));
        assert!(cache.complete_prefetch("a.png", 10));
        assert!(!cache.prefetch("a.png"));
    }

    #[test]
    fn sizes_accumulate_and_clear_evicts() {
        let mut cache = ImageCache::new();
        for (uri, size) in [("a.png", 100), ("b.png", 250)] {
            assert!(cache.prefetch(uri));
            assert!(cache.complete_prefetch(uri, size));
        }
        assert_eq!(cache.cache_size(), 350);
        cache.clear_cache();
        assert_eq!(cache.cache_size(), 0);
        assert_eq!(cache.cached_count(), 0);
        // After eviction the URI can be prefetched again.
        assert!(cache.prefetch("a.png"));
    }

    #[test]
    fn cancel_only_affects_in_flight() {
        let mut cache = ImageCache::new();
        assert!(!cache.cancel_loading("missing.png"));
        assert!(cache.prefetch("a.png"));
        assert!(cache.cancel_loading("a.png"));
        assert!(!cache.is_image_loading("a.png"));
        assert!(!cache.complete_prefetch("a.png", 10));

        assert!(cache.prefetch("b.png"));
        assert!(cache.complete_prefetch("b.png", 10));
        assert!(!cache.cancel_loading("b.png"));
        assert_eq!(cache.cache_size(), 10);
    }

    #[test]
    fn clear_cache_keeps_in_flight_loads() {
        let mut cache = ImageCache::new();
        assert!(cache.prefetch("loading.png"));
        cache.clear_cache();
        assert!(cache.is_image_loading("loading.png"));
        assert!(cache.complete_prefetch("loading.png", 42));
        assert_eq!(cache.cache_size(), 42);
    }
}
