//! `strata-m-media-library` — the portable core for the `media-library`
//! module.
//!
//! The core owns Photos/MediaStore authorization mapping, album
//! grouping, and asset pagination summaries. Permission snapshots
//! reuse `strata-m-contacts`; native shims query the platform stores.
//!
//! The module spec (`spec/media-library.spec.ts`) maps:
//! - `permissionsAsync()` → [`PermissionSnapshot`] from the raw
//!   `PHAuthorizationStatus`,
//! - `albumsAsync()` → [`parse_albums`],
//! - `assetsAsync()` → [`paginate`].
//!
//! Legacy contract preserved: status strings are
//! granted/denied/undetermined (limited reads as undetermined), album
//! titles default to `""`, and library reads return empty/zero unless
//! permission is granted.
//!
//! No panics: every input is normalized into a total mapping.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// Map a raw `PHAuthorizationStatus` (`i32`): `3` authorized → granted,
/// `2` denied → denied, everything else (not-determined `0`, restricted
/// `1`, limited `4`, unknown) → undetermined. The raw values match
/// `CNAuthorizationStatus`, so this delegates to the contacts mapping.
#[must_use]
pub const fn from_ph_authorization(raw: i32) -> PermissionStatus {
    PermissionStatus::from_ios_authorization(raw)
}

/// One album as reported to JS (`{title, assetCount}`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Album {
    pub title: String,
    pub asset_count: u64,
}

/// Group raw `(title, asset_count)` pairs by title: counts sum,
/// first-seen order is preserved, and a missing title reads as `""`
/// (the iOS twin's `?: @""`). Without a grant the list is empty,
/// matching both legacy twins' gated reads.
///
/// The Android twin dedupes bucket names but reports `assetCount: 0`
/// (it never queries counts); summing the shim-supplied counts keeps
/// that limitation a shim gap rather than core behavior.
#[must_use]
pub fn parse_albums(status: PermissionStatus, raw: &[(Option<String>, u64)]) -> Vec<Album> {
    if !status.is_granted() {
        return Vec::new();
    }
    let mut albums: Vec<Album> = Vec::new();
    for (title, count) in raw {
        let title = title.clone().unwrap_or_default();
        if let Some(existing) = albums.iter_mut().find(|album| album.title == title) {
            existing.asset_count += *count;
        } else {
            albums.push(Album {
                title,
                asset_count: *count,
            });
        }
    }
    albums
}

/// Asset pagination summary (`{totalCount, hasNextPage}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetsPage {
    pub total_count: u64,
    pub has_next_page: bool,
}

/// Summarize one asset page. `has_next_page` is whether any assets
/// remain beyond `offset + limit`. Without a grant the page is empty.
#[must_use]
pub fn paginate(status: PermissionStatus, total_count: u64, offset: u64, limit: u64) -> AssetsPage {
    if !status.is_granted() {
        return AssetsPage {
            total_count: 0,
            has_next_page: false,
        };
    }
    AssetsPage {
        total_count,
        has_next_page: offset.saturating_add(limit) < total_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ph_authorization_mapping_matches_legacy() {
        assert_eq!(from_ph_authorization(3), PermissionStatus::Granted);
        assert_eq!(from_ph_authorization(2), PermissionStatus::Denied);
        for raw in [0, 1, 4, -1, 99] {
            assert_eq!(from_ph_authorization(raw), PermissionStatus::Undetermined);
        }
        let snapshot = PermissionSnapshot::new(from_ph_authorization(3));
        assert_eq!(snapshot.to_record(), ("granted", true));
    }

    #[test]
    fn albums_group_by_title_summing_counts() {
        let raw = vec![
            (Some("Camera".to_string()), 3),
            (Some("Screenshots".to_string()), 5),
            (Some("Camera".to_string()), 2),
            (None, 1),
        ];
        let albums = parse_albums(PermissionStatus::Granted, &raw);
        assert_eq!(albums.len(), 3);
        assert_eq!(albums[0].title, "Camera");
        assert_eq!(albums[0].asset_count, 5);
        assert_eq!(albums[1].title, "Screenshots");
        assert_eq!(albums[1].asset_count, 5);
        assert_eq!(albums[2].title, "");
        assert_eq!(albums[2].asset_count, 1);
    }

    #[test]
    fn albums_and_assets_gated_on_grant() {
        let raw = vec![(Some("Camera".to_string()), 3)];
        assert!(parse_albums(PermissionStatus::Denied, &raw).is_empty());
        assert!(parse_albums(PermissionStatus::Undetermined, &raw).is_empty());
        assert_eq!(
            paginate(PermissionStatus::Denied, 100, 0, 10),
            AssetsPage {
                total_count: 0,
                has_next_page: false
            }
        );
    }

    #[test]
    fn pagination_edges() {
        let granted = PermissionStatus::Granted;
        assert_eq!(
            paginate(granted, 100, 0, 10),
            AssetsPage {
                total_count: 100,
                has_next_page: true
            }
        );
        // Exact tail page: no next page.
        assert!(!paginate(granted, 100, 90, 10).has_next_page);
        // Offset beyond the end.
        assert!(!paginate(granted, 5, 50, 10).has_next_page);
        // Saturating arithmetic cannot overflow on huge limits.
        assert!(!paginate(granted, 10, u64::MAX, u64::MAX).has_next_page);
        assert_eq!(paginate(granted, 0, 0, 0).total_count, 0);
    }
}
