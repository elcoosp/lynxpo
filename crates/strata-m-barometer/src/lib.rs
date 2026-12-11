//! `strata-m-barometer` — the portable core for the `barometer` module.
//!
//! The core owns pressure-unit normalization and relative-altitude
//! estimation. Native shims read `CMAltimeter` (iOS, kilopascals) /
//! `Sensor.TYPE_PRESSURE` (Android, hectopascals) and forward raw
//! values; permission snapshots reuse `strata-m-contacts`.
//!
//! The module spec (`spec/barometer.spec.ts`) maps:
//! - `isAvailableAsync()` → platform truth supplied by the shim,
//! - `getPermissionsAsync()` / `requestPermissionsAsync()` →
//!   [`strata_m_contacts::PermissionSnapshot`],
//! - listener registration stays in the shim; measurements arriving
//!   from it are normalized via [`Measurement::from_ios`] /
//!   [`Measurement::from_android`].
//!
//! No panics: invalid pressures normalize to `None` altitude / zero
//! pressure rather than propagating NaN into JS values.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// One normalized barometer measurement (Expo `BarometerMeasurement`).
#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    /// Pressure in hectopascals.
    pub pressure_hpa: f64,
    /// Relative altitude in meters (iOS supplies it natively; on
    /// Android it is estimated from a reference pressure).
    pub relative_altitude_m: Option<f64>,
    /// Measurement timestamp in seconds.
    pub timestamp_s: f64,
}

impl Measurement {
    /// Normalize an iOS `CMAltimeter` reading (kilopascals → hPa).
    #[must_use]
    pub fn from_ios(pressure_kpa: f64, timestamp_s: f64) -> Self {
        Self {
            pressure_hpa: sanitize(pressure_kpa * 10.0),
            relative_altitude_m: None,
            timestamp_s: sanitize(timestamp_s),
        }
    }

    /// Normalize an Android `TYPE_PRESSURE` reading (already hPa).
    #[must_use]
    pub fn from_android(pressure_hpa: f64, timestamp_s: f64) -> Self {
        Self {
            pressure_hpa: sanitize(pressure_hpa),
            relative_altitude_m: None,
            timestamp_s: sanitize(timestamp_s),
        }
    }

    /// Attach the iOS-supplied relative altitude (meters).
    #[must_use]
    pub const fn with_altitude(mut self, relative_altitude_m: f64) -> Self {
        self.relative_altitude_m = Some(relative_altitude_m);
        self
    }

    /// Estimate relative altitude from `reference_hpa` (sea-level
    /// pressure at the reference point) when the platform did not
    /// supply one.
    #[must_use]
    pub fn or_estimated_altitude(mut self, reference_hpa: f64) -> Self {
        if self.relative_altitude_m.is_none() {
            self.relative_altitude_m = relative_altitude_m(self.pressure_hpa, reference_hpa);
        }
        self
    }
}

/// Hypsometric relative-altitude estimate:
/// `44330 * (1 - (p / p0)^0.1903)` meters. Returns `None` for
/// non-finite or non-positive pressures.
#[must_use]
pub fn relative_altitude_m(pressure_hpa: f64, reference_hpa: f64) -> Option<f64> {
    if !pressure_hpa.is_finite()
        || !reference_hpa.is_finite()
        || pressure_hpa <= 0.0
        || reference_hpa <= 0.0
    {
        return None;
    }
    Some(44330.0 * (1.0 - (pressure_hpa / reference_hpa).powf(0.1903)))
}

fn sanitize(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ios_kpa_normalizes_to_hpa() {
        let measurement = Measurement::from_ios(101.325, 1_700_000_000.0);
        assert!((measurement.pressure_hpa - 1013.25).abs() < 1e-9);
        assert_eq!(measurement.relative_altitude_m, None);
    }

    #[test]
    fn android_hpa_passes_through() {
        let measurement = Measurement::from_android(1013.25, 42.0);
        assert_eq!(measurement.pressure_hpa, 1013.25);
        assert_eq!(measurement.timestamp_s, 42.0);
    }

    #[test]
    fn non_finite_inputs_sanitize_to_zero() {
        let measurement = Measurement::from_ios(f64::NAN, f64::INFINITY);
        assert_eq!(measurement.pressure_hpa, 0.0);
        assert_eq!(measurement.timestamp_s, 0.0);
    }

    #[test]
    fn altitude_formula_anchors() {
        // At the reference pressure the relative altitude is zero.
        assert_eq!(relative_altitude_m(1013.25, 1013.25), Some(0.0));
        // Lower pressure => higher altitude (~988 m at 900 hPa).
        let altitude = relative_altitude_m(900.0, 1013.25).unwrap();
        assert!((988.0..990.0).contains(&altitude), "got {altitude}");
        // Higher pressure => below the reference.
        assert!(relative_altitude_m(1100.0, 1013.25).unwrap() < 0.0);
        // Invalid inputs yield None, never NaN.
        assert_eq!(relative_altitude_m(0.0, 1013.25), None);
        assert_eq!(relative_altitude_m(900.0, 0.0), None);
        assert_eq!(relative_altitude_m(f64::NAN, 1013.25), None);
        assert_eq!(relative_altitude_m(900.0, f64::INFINITY), None);
    }

    #[test]
    fn estimation_only_fills_when_missing() {
        let supplied = Measurement::from_android(900.0, 1.0).with_altitude(123.0);
        assert_eq!(
            supplied.or_estimated_altitude(1013.25).relative_altitude_m,
            Some(123.0)
        );
        let estimated = Measurement::from_android(900.0, 1.0).or_estimated_altitude(1013.25);
        assert!(estimated.relative_altitude_m.is_some());
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Granted);
        assert_eq!(snapshot.to_record(), ("granted", true));
    }
}
