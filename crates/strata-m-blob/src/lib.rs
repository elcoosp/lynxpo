//! `strata-m-blob` — the portable core for the `blob` module.
//!
//! The core owns the process-scoped `blobId → (bytes, type)` registry.
//! Payloads cross the bridge base64-encoded, exactly like the legacy
//! twins. IDs are UUID v4s from the shared crypto core.
//!
//! The module spec (`spec/blob.spec.ts`) maps:
//! - `create(payload, type)` → [`BlobStore::create`],
//! - `size(blobId)` → [`BlobStore::size`],
//! - `type(blobId)` → [`BlobStore::content_type`],
//! - `slice(blobId, start, end, contentType)` → [`BlobStore::slice`],
//! - `bytes(blobId)` → [`BlobStore::bytes_base64`],
//! - `text(blobId)` → [`BlobStore::text`],
//! - `arrayBuffer(blobId)` → [`BlobStore::array_buffer_base64`].
//!
//! Legacy contract preserved: missing ids read as size `0` / type `""`
//! / `None` elsewhere; slice indices clamp (`s<0→0`, `e>len||e<0→len`,
//! `s>e→s=e` after truncating the JS doubles); invalid base64 stores
//! empty bytes (Android rule — iOS ignores unknown characters instead,
//! a documented divergence); `text` decodes strictly (the iOS rule).
//!
//! No panics: every boundary is total.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::collections::HashMap;

#[derive(Debug)]
struct Record {
    data: Vec<u8>,
    content_type: String,
}

/// Process-scoped blob registry.
#[derive(Debug, Default)]
pub struct BlobStore {
    entries: HashMap<String, Record>,
}

impl BlobStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Store `payload_base64` (strict-decoded; invalid input stores
    /// empty bytes) under a fresh UUID and return its id.
    pub fn create(&mut self, payload_base64: &str, content_type: &str) -> String {
        let data = decode(payload_base64);
        let id = strata_m_crypto::random_uuid_v4();
        self.entries.insert(
            id.clone(),
            Record {
                data,
                content_type: content_type.to_string(),
            },
        );
        id
    }

    /// Byte length of `id`; `0` when missing.
    #[must_use]
    pub fn size(&self, id: &str) -> usize {
        self.entries.get(id).map_or(0, |record| record.data.len())
    }

    /// MIME type of `id`; `""` when missing.
    #[must_use]
    pub fn content_type(&self, id: &str) -> String {
        self.entries
            .get(id)
            .map_or_else(String::new, |record| record.content_type.clone())
    }

    /// Copy the clamped `[start, end)` range of `id` into a new blob
    /// with `content_type`. Returns `None` when `id` is missing.
    pub fn slice(&mut self, id: &str, start: f64, end: f64, content_type: &str) -> Option<String> {
        let record = self.entries.get(id)?;
        let len = record.data.len() as i64;
        let mut s = start as i64;
        let mut e = end as i64;
        if s < 0 {
            s = 0;
        }
        if e > len || e < 0 {
            e = len;
        }
        if s > e {
            s = e;
        }
        let data = record.data[s as usize..e as usize].to_vec();
        let new_id = strata_m_crypto::random_uuid_v4();
        self.entries.insert(
            new_id.clone(),
            Record {
                data,
                content_type: content_type.to_string(),
            },
        );
        Some(new_id)
    }

    /// Base64 of the stored bytes; `None` when missing.
    #[must_use]
    pub fn bytes_base64(&self, id: &str) -> Option<String> {
        self.entries
            .get(id)
            .map(|record| STANDARD.encode(&record.data))
    }

    /// Stored bytes decoded as strict UTF-8; `None` when missing or the
    /// bytes are not valid UTF-8.
    #[must_use]
    pub fn text(&self, id: &str) -> Option<String> {
        let record = self.entries.get(id)?;
        String::from_utf8(record.data.clone()).ok()
    }

    /// ArrayBuffer payloads travel as base64, identical to [`Self::bytes_base64`].
    #[must_use]
    pub fn array_buffer_base64(&self, id: &str) -> Option<String> {
        self.bytes_base64(id)
    }

    /// Remove a blob. Returns whether it existed. (Internal lifecycle
    /// helper; the legacy surface has no delete method.)
    pub fn remove(&mut self, id: &str) -> bool {
        self.entries.remove(id).is_some()
    }
}

fn decode(payload_base64: &str) -> Vec<u8> {
    if payload_base64.is_empty() {
        return Vec::new();
    }
    STANDARD.decode(payload_base64).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64(text: &str) -> String {
        STANDARD.encode(text.as_bytes())
    }

    #[test]
    fn create_size_type_round_trip() {
        let mut store = BlobStore::new();
        let id = store.create(&b64("hello"), "text/plain");
        assert_eq!(store.size(&id), 5);
        assert_eq!(store.content_type(&id), "text/plain");
        assert_eq!(
            store.bytes_base64(&id).as_deref(),
            Some(b64("hello").as_str())
        );
        assert_eq!(store.array_buffer_base64(&id), store.bytes_base64(&id));
        assert_eq!(store.text(&id).as_deref(), Some("hello"));
    }

    #[test]
    fn missing_id_semantics() {
        let store = BlobStore::new();
        assert_eq!(store.size("nope"), 0);
        assert_eq!(store.content_type("nope"), "");
        assert_eq!(store.bytes_base64("nope"), None);
        assert_eq!(store.text("nope"), None);
        assert_eq!(store.array_buffer_base64("nope"), None);
    }

    #[test]
    fn slice_clamping_matrix() {
        let mut store = BlobStore::new();
        let id = store.create(&b64("hello"), "text/plain");

        let whole = store.slice(&id, -5.0, 999.0, "").unwrap();
        assert_eq!(store.text(&whole).as_deref(), Some("hello"));

        // Legacy rule is e<0 → len (not Web-Blob relative-to-end), so
        // slice(1, -1) is everything from index 1.
        let negative_end = store.slice(&id, 1.0, -1.0, "").unwrap();
        assert_eq!(store.text(&negative_end).as_deref(), Some("ello"));

        let middle = store.slice(&id, 1.0, 4.0, "text/x").unwrap();
        assert_eq!(store.text(&middle).as_deref(), Some("ell"));
        assert_eq!(store.content_type(&middle), "text/x");

        // start beyond end collapses to empty at end.
        let collapsed = store.slice(&id, 4.0, 2.0, "").unwrap();
        assert_eq!(store.size(&collapsed), 0);

        // fractional indices truncate like the legacy (int) casts.
        let fractional = store.slice(&id, 1.9, 3.1, "").unwrap();
        assert_eq!(store.text(&fractional).as_deref(), Some("el"));

        assert_eq!(store.slice("missing", 0.0, 1.0, ""), None);
    }

    #[test]
    fn invalid_base64_stores_empty_and_invalid_utf8_text_is_none() {
        let mut store = BlobStore::new();
        let bad = store.create("!!!not-base64!!!", "application/octet-stream");
        assert_eq!(store.size(&bad), 0);
        assert_eq!(store.bytes_base64(&bad).as_deref(), Some(""));

        // 0xFF 0xFE is not valid UTF-8.
        let binary = store.create("//4=", "application/octet-stream");
        assert_eq!(store.size(&binary), 2);
        assert_eq!(store.text(&binary), None);
        assert_eq!(store.bytes_base64(&binary).as_deref(), Some("//4="));
    }

    #[test]
    fn remove_reports_existence() {
        let mut store = BlobStore::new();
        let id = store.create(&b64("x"), "");
        assert!(store.remove(&id));
        assert!(!store.remove(&id));
        assert_eq!(store.size(&id), 0);
    }
}
