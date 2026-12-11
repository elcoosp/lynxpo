//! `strata-m-magnetometer` — the portable core for the `magnetometer`
//! module.
//!
//! The core owns field-vector normalization: microtesla sanitization,
//! total field strength, and compass heading from the x/y components.
//! Native shims read `CMMagnetometer` / `TYPE_MAGNETIC_FIELD` and
//! forward raw µT values; permission snapshots reuse
//! `strata-m-contacts`.
//!
//! No panics: non-finite components sanitize to `0.0`.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// One normalized magnetic-field measurement (microtesla).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measurement {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Measurement {
    /// Normalize a raw µT vector (non-finite components → `0.0`).
    #[must_use]
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self {
            x: sanitize(x),
            y: sanitize(y),
            z: sanitize(z),
        }
    }

    /// Total field strength `|B|` in µT (overflow sanitizes to `0.0`
    /// via the same rule as the components).
    #[must_use]
    pub fn strength_microtesla(&self) -> f64 {
        sanitize((self.x * self.x + self.y * self.y + self.z * self.z).sqrt())
    }

    /// Compass heading in degrees `[0, 360)` from the x/y plane via
    /// `atan2(y, x)`, normalized positively. Convention matches the
    /// Expo magnetic-field heading helper; device orientation is the
    /// caller's responsibility.
    #[must_use]
    pub fn heading_deg(&self) -> f64 {
        let degrees = self.y.atan2(self.x).to_degrees();
        let normalized = degrees % 360.0;
        if normalized < 0.0 {
            normalized + 360.0
        } else {
            normalized
        }
    }
}

fn sanitize(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strength_is_euclidean_norm() {
        let measurement = Measurement::new(3.0, 4.0, 0.0);
        assert!((measurement.strength_microtesla() - 5.0).abs() < 1e-12);
        let flat = Measurement::new(0.0, 0.0, 0.0);
        assert_eq!(flat.strength_microtesla(), 0.0);
    }

    #[test]
    fn heading_quadrants() {
        let cases = [
            ((1.0, 0.0), 0.0),
            ((0.0, 1.0), 90.0),
            ((-1.0, 0.0), 180.0),
            ((0.0, -1.0), 270.0),
            ((1.0, 1.0), 45.0),
            ((-1.0, -1.0), 225.0),
        ];
        for ((x, y), expected) in cases {
            let heading = Measurement::new(x, y, 0.0).heading_deg();
            assert!(
                (heading - expected).abs() < 1e-9,
                "({x}, {y}) -> {heading}, want {expected}"
            );
        }
    }

    #[test]
    fn non_finite_components_sanitize() {
        let measurement = Measurement::new(f64::NAN, f64::INFINITY, 12.0);
        assert_eq!(measurement.x, 0.0);
        assert_eq!(measurement.y, 0.0);
        assert_eq!(measurement.z, 12.0);
        assert_eq!(measurement.strength_microtesla(), 12.0);
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Granted);
        assert_eq!(snapshot.to_record(), ("granted", true));
    }
}
