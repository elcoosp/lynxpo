//! `strata-m-light-sensor` — the portable core for the `light-sensor`
//! module.
//!
//! The core owns lux normalization (negative/non-finite readings
//! sanitize to `0.0`) and coarse brightness bucketing. Native shims
//! read `TYPE_LIGHT` / ambient-light sensors and forward raw lux;
//! permission snapshots reuse `strata-m-contacts`.
//!
//! No panics: every input maps to a total result.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// Coarse ambient-light bucket for a lux reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrightnessBucket {
    /// `< 10` lux — dark room / night.
    Dark,
    /// `< 100` lux — dim indoor.
    Dim,
    /// `< 1,000` lux — typical indoor lighting.
    Indoor,
    /// `< 10,000` lux — bright indoor / shaded outdoor.
    Bright,
    /// `>= 10,000` lux — direct sunlight.
    DirectSunlight,
}

impl BrightnessBucket {
    /// Stable string name for JS consumers.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Dim => "dim",
            Self::Indoor => "indoor",
            Self::Bright => "bright",
            Self::DirectSunlight => "direct-sunlight",
        }
    }
}

/// Normalize a raw lux reading: non-finite or negative values → `0.0`.
#[must_use]
pub fn normalize_lux(raw_lux: f64) -> f64 {
    if raw_lux.is_finite() && raw_lux > 0.0 {
        raw_lux
    } else {
        0.0
    }
}

/// Bucket a raw lux reading (normalized first).
#[must_use]
pub fn bucket_for_lux(raw_lux: f64) -> BrightnessBucket {
    let lux = normalize_lux(raw_lux);
    if lux < 10.0 {
        BrightnessBucket::Dark
    } else if lux < 100.0 {
        BrightnessBucket::Dim
    } else if lux < 1_000.0 {
        BrightnessBucket::Indoor
    } else if lux < 10_000.0 {
        BrightnessBucket::Bright
    } else {
        BrightnessBucket::DirectSunlight
    }
}

/// One normalized light measurement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measurement {
    pub lux: f64,
    pub bucket: BrightnessBucket,
}

impl Measurement {
    #[must_use]
    pub fn new(raw_lux: f64) -> Self {
        Self {
            lux: normalize_lux(raw_lux),
            bucket: bucket_for_lux(raw_lux),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lux_sanitization() {
        assert_eq!(normalize_lux(250.0), 250.0);
        assert_eq!(normalize_lux(0.0), 0.0);
        assert_eq!(normalize_lux(-5.0), 0.0);
        assert_eq!(normalize_lux(f64::NAN), 0.0);
        assert_eq!(normalize_lux(f64::INFINITY), 0.0);
    }

    #[test]
    fn bucket_thresholds() {
        let cases = [
            (0.0, BrightnessBucket::Dark),
            (9.99, BrightnessBucket::Dark),
            (10.0, BrightnessBucket::Dim),
            (99.9, BrightnessBucket::Dim),
            (100.0, BrightnessBucket::Indoor),
            (999.0, BrightnessBucket::Indoor),
            (1_000.0, BrightnessBucket::Bright),
            (9_999.0, BrightnessBucket::Bright),
            (10_000.0, BrightnessBucket::DirectSunlight),
            (120_000.0, BrightnessBucket::DirectSunlight),
            (-50.0, BrightnessBucket::Dark),
            (f64::NAN, BrightnessBucket::Dark),
        ];
        for (lux, expected) in cases {
            assert_eq!(bucket_for_lux(lux), expected, "lux={lux}");
            assert_eq!(Measurement::new(lux).bucket, expected);
        }
        assert_eq!(BrightnessBucket::DirectSunlight.as_str(), "direct-sunlight");
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Granted);
        assert_eq!(snapshot.to_record(), ("granted", true));
    }
}
