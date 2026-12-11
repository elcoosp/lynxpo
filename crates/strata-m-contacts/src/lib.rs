//! `strata-m-contacts` — the portable core for the `contacts` module.
//!
//! The core owns permission-status normalization and record counting.
//! Native shims only read the OS contacts store (`CNContactStore` /
//! `ContactsContract`) and present the system permission dialog.
//!
//! The module spec (`spec/contacts.spec.ts`) maps:
//! - `permissionsAsync()` → [`PermissionSnapshot`] from either platform's
//!   raw authorization value,
//! - `contactCount()` → [`contact_count`] over the enumerated identifiers,
//! - `containerCount()` → [`container_count`],
//! - `requestPermission()` stays in the OS shim (no portable semantics).
//!
//! Legacy contract preserved: status strings are `granted`, `denied`, or
//! `undetermined` (restricted/not-determined read as `undetermined`), and
//! counts are `0` unless permission is granted.
//!
//! No panics: every input is normalized into a total mapping.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::collections::HashSet;

/// Normalized contacts permission status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionStatus {
    /// The user authorized contacts access (`granted`).
    Granted,
    /// The user explicitly denied access (`denied`); Android's legacy
    /// surface cannot distinguish this from `Undetermined`.
    Denied,
    /// Not yet determined, restricted, or unrecognized (`undetermined`).
    Undetermined,
}

impl PermissionStatus {
    /// The legacy status string for this value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Granted => "granted",
            Self::Denied => "denied",
            Self::Undetermined => "undetermined",
        }
    }

    /// Parse a legacy status string, case-insensitively and ignoring
    /// surrounding whitespace. Anything else is `None`.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if value.eq_ignore_ascii_case("granted") {
            Some(Self::Granted)
        } else if value.eq_ignore_ascii_case("denied") {
            Some(Self::Denied)
        } else if value.eq_ignore_ascii_case("undetermined") {
            Some(Self::Undetermined)
        } else {
            None
        }
    }

    /// Whether access is granted.
    #[must_use]
    pub const fn is_granted(self) -> bool {
        matches!(self, Self::Granted)
    }

    /// Whether the shim should present the system permission dialog.
    /// Mirrors the legacy iOS guard (skip when already authorized).
    #[must_use]
    pub const fn needs_request(self) -> bool {
        !matches!(self, Self::Granted)
    }

    /// Map a raw `CNAuthorizationStatus` (`i32`): `3` authorized → granted,
    /// `2` denied → denied, everything else (not-determined `0`,
    /// restricted `1`, limited `4`, unknown) → undetermined, exactly like
    /// the legacy ternary.
    #[must_use]
    pub const fn from_ios_authorization(raw: i32) -> Self {
        match raw {
            3 => Self::Granted,
            2 => Self::Denied,
            _ => Self::Undetermined,
        }
    }

    /// Map an Android `READ_CONTACTS` self-permission result. The legacy
    /// Android surface has no separate denied state.
    #[must_use]
    pub const fn from_android_permission(granted: bool) -> Self {
        if granted {
            Self::Granted
        } else {
            Self::Undetermined
        }
    }
}

/// The `{status, granted}` record returned by `permissionsAsync()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionSnapshot {
    /// The normalized status.
    pub status: PermissionStatus,
}

impl PermissionSnapshot {
    #[must_use]
    pub const fn new(status: PermissionStatus) -> Self {
        Self { status }
    }

    /// Whether access is granted.
    #[must_use]
    pub const fn granted(&self) -> bool {
        self.status.is_granted()
    }

    /// The legacy status string.
    #[must_use]
    pub const fn status_str(&self) -> &'static str {
        self.status.as_str()
    }

    /// The `(status, granted)` pair the native shims serialize into the
    /// bridge record.
    #[must_use]
    pub const fn to_record(&self) -> (&'static str, bool) {
        (self.status.as_str(), self.granted())
    }
}

/// Normalize raw contact identifiers from a platform enumeration: drop
/// missing and empty identifiers, dedupe preserving first-seen order.
#[must_use]
pub fn parse_contact_ids(raw: &[Option<String>]) -> Vec<String> {
    parse_ids(raw)
}

/// Normalize raw container identifiers; see [`parse_contact_ids`].
#[must_use]
pub fn parse_container_ids(raw: &[Option<String>]) -> Vec<String> {
    parse_ids(raw)
}

/// Number of contacts visible under `status`. Enumeration only happens
/// after a grant on both platforms, so anything but `Granted` counts `0`
/// (the legacy Android early-return and the iOS enumeration failure agree).
#[must_use]
pub fn contact_count(status: PermissionStatus, raw_ids: &[Option<String>]) -> usize {
    gated_count(status, raw_ids)
}

/// Number of containers visible under `status`; see [`contact_count`].
#[must_use]
pub fn container_count(status: PermissionStatus, raw_ids: &[Option<String>]) -> usize {
    gated_count(status, raw_ids)
}

fn parse_ids(raw: &[Option<String>]) -> Vec<String> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut output = Vec::new();
    for entry in raw {
        let Some(id) = entry.as_deref().filter(|id| !id.is_empty()) else {
            continue;
        };
        if seen.insert(id) {
            output.push(id.to_string());
        }
    }
    output
}

fn gated_count(status: PermissionStatus, raw_ids: &[Option<String>]) -> usize {
    if status.is_granted() {
        parse_ids(raw_ids).len()
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(values: &[Option<&str>]) -> Vec<Option<String>> {
        values.iter().map(|value| value.map(String::from)).collect()
    }

    #[test]
    fn ios_authorization_mapping_matches_legacy() {
        assert_eq!(
            PermissionStatus::from_ios_authorization(3),
            PermissionStatus::Granted
        );
        assert_eq!(
            PermissionStatus::from_ios_authorization(2),
            PermissionStatus::Denied
        );
        // not-determined, restricted, limited, and unknown values all read
        // as undetermined in the legacy ternary.
        for raw in [0, 1, 4, -1, 99] {
            assert_eq!(
                PermissionStatus::from_ios_authorization(raw),
                PermissionStatus::Undetermined
            );
        }
    }

    #[test]
    fn android_permission_mapping_matches_legacy() {
        assert_eq!(
            PermissionStatus::from_android_permission(true),
            PermissionStatus::Granted
        );
        assert_eq!(
            PermissionStatus::from_android_permission(false),
            PermissionStatus::Undetermined
        );
    }

    #[test]
    fn status_strings_round_trip() {
        for status in [
            PermissionStatus::Granted,
            PermissionStatus::Denied,
            PermissionStatus::Undetermined,
        ] {
            assert_eq!(PermissionStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(
            PermissionStatus::parse(" Granted "),
            Some(PermissionStatus::Granted)
        );
        assert_eq!(PermissionStatus::parse("restricted"), None);
        assert_eq!(PermissionStatus::parse(""), None);
    }

    #[test]
    fn snapshot_record_shape() {
        let granted = PermissionSnapshot::new(PermissionStatus::Granted);
        assert_eq!(granted.to_record(), ("granted", true));
        assert!(granted.granted());
        assert_eq!(granted.status_str(), "granted");

        let denied = PermissionSnapshot::new(PermissionStatus::Denied);
        assert_eq!(denied.to_record(), ("denied", false));
    }

    #[test]
    fn request_needed_unless_granted() {
        assert!(!PermissionStatus::Granted.needs_request());
        assert!(PermissionStatus::Denied.needs_request());
        assert!(PermissionStatus::Undetermined.needs_request());
    }

    #[test]
    fn identifiers_are_cleaned_and_deduped() {
        let raw = ids(&[Some("a"), None, Some(""), Some("b"), Some("a")]);
        assert_eq!(
            parse_contact_ids(&raw),
            vec!["a".to_string(), "b".to_string()]
        );
        assert_eq!(
            parse_container_ids(&raw),
            vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn counts_are_gated_on_grant() {
        let raw = ids(&[Some("a"), Some("b"), Some("a")]);
        assert_eq!(contact_count(PermissionStatus::Granted, &raw), 2);
        assert_eq!(container_count(PermissionStatus::Granted, &raw), 2);
        assert_eq!(contact_count(PermissionStatus::Denied, &raw), 0);
        assert_eq!(contact_count(PermissionStatus::Undetermined, &raw), 0);
        assert_eq!(container_count(PermissionStatus::Denied, &raw), 0);
        assert_eq!(contact_count(PermissionStatus::Granted, &[]), 0);
    }
}
