//! `strata-m-device-motion` — the portable core for the
//! `device-motion` module.
//!
//! The core owns vector normalization for fused motion measurements:
//! acceleration/rotation vectors sanitize component-wise, magnitudes
//! are Euclidean norms, quaternions normalize to unit length (invalid
//! inputs fall back to identity), and device pitch/roll derive from
//! the gravity/acceleration vector. Native shims read
//! `CMMotionManager` / fused sensor events; permission snapshots reuse
//! `strata-m-contacts`.
//!
//! No panics: every input maps to a total result.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// One normalized device-motion measurement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measurement {
    /// Acceleration excluding gravity (m/s²), Expo convention.
    pub acceleration: [f64; 3],
    /// Acceleration including gravity (m/s²).
    pub acceleration_including_gravity: [f64; 3],
    /// Rotation rate (rad/s).
    pub rotation_rate: [f64; 3],
    /// Orientation quaternion `(x, y, z, w)`, unit-normalized.
    pub quaternion: [f64; 4],
    /// Requested update interval (ms) echoed from the shim.
    pub interval_ms: f64,
}

impl Measurement {
    /// Normalize raw fused-sensor vectors (non-finite components → 0;
    /// invalid quaternions → identity `(0, 0, 0, 1)`).
    #[must_use]
    pub fn new(
        acceleration: [f64; 3],
        acceleration_including_gravity: [f64; 3],
        rotation_rate: [f64; 3],
        quaternion: [f64; 4],
        interval_ms: f64,
    ) -> Self {
        Self {
            acceleration: sanitize_vec3(acceleration),
            acceleration_including_gravity: sanitize_vec3(acceleration_including_gravity),
            rotation_rate: sanitize_vec3(rotation_rate),
            quaternion: normalize_quaternion(quaternion),
            interval_ms: sanitize(interval_ms),
        }
    }

    /// Angular speed `|ω|` in rad/s.
    #[must_use]
    pub fn angular_speed_rad_s(&self) -> f64 {
        magnitude(self.rotation_rate)
    }

    /// Linear acceleration magnitude in m/s².
    #[must_use]
    pub fn acceleration_magnitude(&self) -> f64 {
        magnitude(self.acceleration)
    }

    /// Pitch in degrees from the gravity-inclusive vector:
    /// `atan2(-ax, sqrt(ay² + az²))`.
    #[must_use]
    pub fn pitch_deg(&self) -> f64 {
        let [ax, ay, az] = self.acceleration_including_gravity;
        (-ax).atan2((ay * ay + az * az).sqrt()).to_degrees()
    }

    /// Roll in degrees from the gravity-inclusive vector:
    /// `atan2(ay, az)`.
    #[must_use]
    pub fn roll_deg(&self) -> f64 {
        let [_, ay, az] = self.acceleration_including_gravity;
        ay.atan2(az).to_degrees()
    }
}

/// Euclidean magnitude of a sanitized 3-vector.
#[must_use]
pub fn magnitude(vector: [f64; 3]) -> f64 {
    let [x, y, z] = sanitize_vec3(vector);
    sanitize((x * x + y * y + z * z).sqrt())
}

/// Normalize a quaternion to unit length; zero/non-finite inputs fall
/// back to the identity rotation `(0, 0, 0, 1)`.
#[must_use]
pub fn normalize_quaternion(quaternion: [f64; 4]) -> [f64; 4] {
    let [x, y, z, w] = quaternion.map(sanitize);
    let norm = (x * x + y * y + z * z + w * w).sqrt();
    if norm.is_finite() && norm > 0.0 {
        [x / norm, y / norm, z / norm, w / norm]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}

fn sanitize_vec3(vector: [f64; 3]) -> [f64; 3] {
    vector.map(sanitize)
}

fn sanitize(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measurement(
        acceleration: [f64; 3],
        gravity: [f64; 3],
        rotation: [f64; 3],
        quaternion: [f64; 4],
    ) -> Measurement {
        Measurement::new(acceleration, gravity, rotation, quaternion, 16.0)
    }

    #[test]
    fn magnitudes_are_euclidean() {
        let motion = measurement(
            [3.0, 4.0, 0.0],
            [0.0, 0.0, 9.81],
            [0.0, 3.0, 4.0],
            [0.0, 0.0, 0.0, 1.0],
        );
        assert!((motion.acceleration_magnitude() - 5.0).abs() < 1e-12);
        assert!((motion.angular_speed_rad_s() - 5.0).abs() < 1e-12);
    }

    #[test]
    fn pitch_roll_axis_cases() {
        // Flat (gravity purely -z in Expo convention: +z up acc reads 9.81
        // along +z when face-up depending on platform sign; use +z gravity).
        let flat = measurement([0.0; 3], [0.0, 0.0, 9.81], [0.0; 3], [0.0, 0.0, 0.0, 1.0]);
        assert!(flat.pitch_deg().abs() < 1e-9);
        assert!(flat.roll_deg().abs() < 1e-9);

        // Pitched fully forward: gravity along -x.
        let pitched = measurement([0.0; 3], [-9.81, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 0.0, 1.0]);
        assert!((pitched.pitch_deg() - 90.0).abs() < 1e-9);

        // Rolled fully: gravity along +y.
        let rolled = measurement([0.0; 3], [0.0, 9.81, 0.0], [0.0; 3], [0.0, 0.0, 0.0, 1.0]);
        assert!((rolled.roll_deg() - 90.0).abs() < 1e-9);
    }

    #[test]
    fn quaternion_normalization_and_fallback() {
        assert_eq!(
            normalize_quaternion([0.0, 0.0, 0.0, 2.0]),
            [0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(
            normalize_quaternion([0.0, 0.0, 0.0, 0.0]),
            [0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(
            normalize_quaternion([f64::NAN, 0.0, 0.0, 1.0]),
            [0.0, 0.0, 0.0, 1.0]
        );
        let scaled = normalize_quaternion([2.0, 0.0, 0.0, 0.0]);
        assert_eq!(scaled, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn non_finite_components_sanitize() {
        let motion = measurement(
            [f64::NAN, 1.0, f64::INFINITY],
            [0.0, 0.0, 9.81],
            [0.0; 3],
            [0.0, 0.0, 0.0, 1.0],
        );
        assert_eq!(motion.acceleration, [0.0, 1.0, 0.0]);
        assert_eq!(motion.acceleration_magnitude(), 1.0);
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Undetermined);
        assert_eq!(snapshot.to_record(), ("undetermined", false));
    }
}
