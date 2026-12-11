//! `strata-m-hinge` — the portable core for the `hinge` module (new
//! in M8; Expo SDK's hinge surface for foldables).
//!
//! The core owns hinge-state normalization: angle sanitization and
//! clamping to `[0, 180]`, status parsing, the Android rule that
//! `closed` is never reported (coerced to `unknown`), and angle-based
//! status derivation for reports that carry only an angle. Native
//! shims read Jetpack WindowManager `FoldingFeature` (Android) /
//! `UIHingeInteraction` (iOS) and forward raw values; permission
//! snapshots reuse `strata-m-contacts`.
//!
//! No panics: every input maps to a total result.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// Hinge posture reported by the platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HingeStatus {
    Closed,
    PartiallyOpen,
    FullyOpen,
    Unknown,
}

impl HingeStatus {
    /// Stable string name (`closed`/`partiallyOpen`/`fullyOpen`/`unknown`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::PartiallyOpen => "partiallyOpen",
            Self::FullyOpen => "fullyOpen",
            Self::Unknown => "unknown",
        }
    }

    /// Parse a platform status string; anything else is `None`.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "closed" => Some(Self::Closed),
            "partiallyOpen" => Some(Self::PartiallyOpen),
            "fullyOpen" => Some(Self::FullyOpen),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

/// One normalized hinge state (`{angle, status}` in Expo terms).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HingeState {
    /// Hinge angle in degrees, `0` = closed, `180` = flat.
    pub angle_deg: f64,
    pub status: HingeStatus,
}

impl HingeState {
    /// Normalize a raw reading. `reported_status` wins when present,
    /// except on Android where `closed` is coerced to `unknown` (the
    /// platform has no public closed-hinge API). Without a reported
    /// status the posture derives from the angle thresholds.
    #[must_use]
    pub fn normalize(angle_deg: f64, reported_status: Option<&str>, android: bool) -> Self {
        let angle_deg = sanitize_angle(angle_deg);
        let reported = reported_status.and_then(HingeStatus::parse);
        let status = match (reported, android) {
            (Some(HingeStatus::Closed), true) => HingeStatus::Unknown,
            (Some(status), _) => status,
            (None, _) => derive_status(angle_deg, android),
        };
        Self { angle_deg, status }
    }

    /// Whether the hinge reads as (near-)closed — on Android, where
    /// `closed` is never reported, callers use the angle instead;
    /// this predicate applies the documented `<= 1°` threshold.
    #[must_use]
    pub const fn looks_closed(&self) -> bool {
        self.angle_deg <= 1.0
    }
}

/// Derive posture from angle alone: `>= 179°` fully open, `<= 1°`
/// closed (Android: `unknown`, since Android never reports closed),
/// otherwise partially open.
#[must_use]
pub const fn derive_status(angle_deg: f64, android: bool) -> HingeStatus {
    if angle_deg >= 179.0 {
        HingeStatus::FullyOpen
    } else if angle_deg <= 1.0 {
        if android {
            HingeStatus::Unknown
        } else {
            HingeStatus::Closed
        }
    } else {
        HingeStatus::PartiallyOpen
    }
}

fn sanitize_angle(angle_deg: f64) -> f64 {
    if angle_deg.is_finite() {
        angle_deg.clamp(0.0, 180.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reported_status_wins_with_android_coercion() {
        assert_eq!(
            HingeState::normalize(120.0, Some("partiallyOpen"), false).status,
            HingeStatus::PartiallyOpen
        );
        assert_eq!(
            HingeState::normalize(0.0, Some("closed"), true).status,
            HingeStatus::Unknown
        );
        assert_eq!(
            HingeState::normalize(0.0, Some("closed"), false).status,
            HingeStatus::Closed
        );
        assert_eq!(
            HingeState::normalize(180.0, Some("garbage"), false).status,
            HingeStatus::FullyOpen
        );
    }

    #[test]
    fn derived_status_thresholds() {
        assert_eq!(derive_status(180.0, false), HingeStatus::FullyOpen);
        assert_eq!(derive_status(179.0, false), HingeStatus::FullyOpen);
        assert_eq!(derive_status(178.9, false), HingeStatus::PartiallyOpen);
        assert_eq!(derive_status(90.0, true), HingeStatus::PartiallyOpen);
        assert_eq!(derive_status(1.0, false), HingeStatus::Closed);
        assert_eq!(derive_status(0.0, false), HingeStatus::Closed);
        assert_eq!(derive_status(0.0, true), HingeStatus::Unknown);
        assert_eq!(derive_status(1.5, false), HingeStatus::PartiallyOpen);
    }

    #[test]
    fn angle_sanitization_and_clamping() {
        assert_eq!(HingeState::normalize(-30.0, None, false).angle_deg, 0.0);
        assert_eq!(HingeState::normalize(270.0, None, false).angle_deg, 180.0);
        assert_eq!(HingeState::normalize(f64::NAN, None, false).angle_deg, 0.0);
        assert_eq!(
            HingeState::normalize(f64::INFINITY, None, false).angle_deg,
            0.0
        );
    }

    #[test]
    fn looks_closed_threshold() {
        assert!(HingeState::normalize(0.0, None, true).looks_closed());
        assert!(HingeState::normalize(1.0, None, true).looks_closed());
        assert!(!HingeState::normalize(1.5, None, true).looks_closed());
    }

    #[test]
    fn status_strings_round_trip() {
        for status in [
            HingeStatus::Closed,
            HingeStatus::PartiallyOpen,
            HingeStatus::FullyOpen,
            HingeStatus::Unknown,
        ] {
            assert_eq!(HingeStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(HingeStatus::parse("HalfOpen"), None);
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Granted);
        assert_eq!(snapshot.to_record(), ("granted", true));
    }
}
