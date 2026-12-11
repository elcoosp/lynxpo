//! `strata-m-pedometer` — the portable core for the `pedometer` module.
//!
//! The core owns step-session aggregation: samples arrive from the
//! native shims (CoreMotion / step-counter sensors) as
//! `(timestamp ISO string, steps)` deltas, and queries sum the samples
//! inside an inclusive ISO range (lexicographic, validated via the
//! shared calendar range check). Permission snapshots reuse
//! `strata-m-contacts`.
//!
//! The module spec (`spec/pedometer.spec.ts`) maps:
//! - `isAvailableAsync()` → platform truth supplied by the shim,
//! - `getStepCountAsync(startDate, endDate)` → [`StepSession::steps_between`],
//! - `getPermissionsAsync()` / `requestPermissionsAsync()` →
//!   [`strata_m_contacts::PermissionSnapshot`].
//!
//! No panics: invalid ranges are typed [`Error`]s; distance estimates
//! fall back to a documented default stride.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// Default stride length (meters) when a caller supplies none usable.
pub const DEFAULT_STRIDE_M: f64 = 0.75;

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// A date bound was empty or the range was reversed.
    InvalidRange(String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidRange(message) => write!(f, "pedometer: {message}"),
        }
    }
}

impl std::error::Error for Error {}

/// One step-count sample delta at an ISO timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepSample {
    pub timestamp_iso: String,
    pub steps: u32,
}

/// Aggregated pedometer samples for one session.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepSession {
    samples: Vec<StepSample>,
}

impl StepSession {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a sample delta. Samples with empty timestamps are
    /// dropped (they can never fall inside a queried range).
    pub fn add_sample(&mut self, timestamp_iso: &str, steps: u32) {
        if timestamp_iso.is_empty() {
            return;
        }
        self.samples.push(StepSample {
            timestamp_iso: timestamp_iso.to_string(),
            steps,
        });
    }

    /// Total steps across every sample.
    #[must_use]
    pub fn total_steps(&self) -> u32 {
        self.samples
            .iter()
            .fold(0_u32, |total, sample| total.saturating_add(sample.steps))
    }

    /// Steps summed over `[start_iso, end_iso]` inclusive
    /// (lexicographic ISO comparison, shared calendar validation).
    ///
    /// # Errors
    /// [`Error::InvalidRange`] for empty or reversed bounds.
    pub fn steps_between(&self, start_iso: &str, end_iso: &str) -> Result<u32, Error> {
        let range = strata_m_calendar::parse_event_range(start_iso, end_iso)
            .map_err(|error| Error::InvalidRange(error.to_string()))?;
        Ok(self
            .samples
            .iter()
            .filter(|sample| {
                sample.timestamp_iso >= range.start && sample.timestamp_iso <= range.end
            })
            .fold(0_u32, |total, sample| total.saturating_add(sample.steps)))
    }

    /// Number of recorded samples.
    #[must_use]
    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }
}

/// Estimate distance (meters) from a step count and stride length.
/// Non-finite or non-positive strides fall back to
/// [`DEFAULT_STRIDE_M`]; the stride is clamped to `[0.1, 3.0]` m.
#[must_use]
pub fn estimate_distance_m(steps: u32, stride_m: f64) -> f64 {
    let stride = if stride_m.is_finite() && stride_m > 0.0 {
        stride_m.clamp(0.1, 3.0)
    } else {
        DEFAULT_STRIDE_M
    };
    f64::from(steps) * stride
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> StepSession {
        let mut session = StepSession::new();
        session.add_sample("2026-01-01T08:00:00Z", 100);
        session.add_sample("2026-01-01T12:00:00Z", 250);
        session.add_sample("2026-01-03T09:00:00Z", 400);
        session
    }

    #[test]
    fn totals_and_range_sums() {
        let session = session();
        assert_eq!(session.total_steps(), 750);
        assert_eq!(session.sample_count(), 3);
        assert_eq!(
            session
                .steps_between("2026-01-01T00:00:00Z", "2026-01-01T23:59:59Z")
                .unwrap(),
            350
        );
        // Inclusive edges.
        assert_eq!(
            session
                .steps_between("2026-01-01T08:00:00Z", "2026-01-01T12:00:00Z")
                .unwrap(),
            350
        );
        assert_eq!(
            session
                .steps_between("2026-02-01T00:00:00Z", "2026-02-02T00:00:00Z")
                .unwrap(),
            0
        );
    }

    #[test]
    fn invalid_ranges_are_typed() {
        let session = session();
        assert!(matches!(
            session.steps_between("", "2026-01-01"),
            Err(Error::InvalidRange(_))
        ));
        assert!(matches!(
            session.steps_between("2026-01-02", "2026-01-01"),
            Err(Error::InvalidRange(_))
        ));
    }

    #[test]
    fn empty_timestamps_are_dropped() {
        let mut session = StepSession::new();
        session.add_sample("", 500);
        session.add_sample("2026-01-01T00:00:00Z", 10);
        assert_eq!(session.sample_count(), 1);
        assert_eq!(session.total_steps(), 10);
    }

    #[test]
    fn distance_estimation_defaults_and_clamps() {
        assert_eq!(estimate_distance_m(1000, 0.75), 750.0);
        assert_eq!(estimate_distance_m(1000, f64::NAN), 750.0);
        assert_eq!(estimate_distance_m(1000, 0.0), 750.0);
        assert_eq!(estimate_distance_m(100, 10.0), 300.0);
        assert_eq!(estimate_distance_m(100, 0.01), 10.0);
        assert_eq!(estimate_distance_m(0, 0.75), 0.0);
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Undetermined);
        assert_eq!(snapshot.to_record(), ("undetermined", false));
        assert!(snapshot.status.needs_request());
    }
}
