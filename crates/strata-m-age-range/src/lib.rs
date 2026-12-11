//! `strata-m-age-range` — the portable core for the `age-range` module
//! (new in M8; Expo SDK's age-range surface over Play Age Signals /
//! Declared Age Range).
//!
//! The core owns request-threshold validation (the platform rule that
//! consecutive thresholds must be at least two years apart), response
//! normalization, threshold checks, and fake-signal payload validation.
//! Native shims prompt the OS flows and forward raw responses.
//!
//! No panics: failures are typed [`Error`]s.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use serde_json::Value;

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// Maximum accepted threshold age (inclusive).
pub const MAX_THRESHOLD_AGE: u32 = 120;

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// Input was not valid JSON.
    InvalidJson(String),
    /// Thresholds were missing, out of range, or less than two years apart.
    InvalidRequest(String),
    /// A fake-signals payload was self-contradictory.
    FakeSignalsConflict,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidJson(message) => {
                write!(f, "age-range: invalid JSON: {message}")
            }
            Self::InvalidRequest(message) => {
                write!(f, "age-range: invalid request: {message}")
            }
            Self::FakeSignalsConflict => write!(
                f,
                "age-range: fake signals payload carries both signals and errorCode"
            ),
        }
    }
}

impl std::error::Error for Error {}

/// Validated age-range request thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgeRequest {
    pub threshold1: u32,
    pub threshold2: Option<u32>,
    pub threshold3: Option<u32>,
}

impl AgeRequest {
    /// Parse + validate a request JSON object
    /// (`{threshold1, threshold2?, threshold3?}`).
    ///
    /// # Errors
    /// [`Error::InvalidJson`] / [`Error::InvalidRequest`].
    pub fn parse(json: &str) -> Result<Self, Error> {
        let value: Value =
            serde_json::from_str(json).map_err(|error| Error::InvalidJson(error.to_string()))?;
        let object = value
            .as_object()
            .ok_or_else(|| Error::InvalidRequest("request must be a JSON object".to_string()))?;
        let read = |field: &str| -> Result<Option<u32>, Error> {
            match object.get(field) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::Number(number)) => number
                    .as_u64()
                    .and_then(|value| u32::try_from(value).ok())
                    .map(Some)
                    .ok_or_else(|| Error::InvalidRequest(format!("{field} must be a whole age"))),
                Some(other) => Err(Error::InvalidRequest(format!(
                    "{field} must be a number, got {other}"
                ))),
            }
        };

        let threshold1 = read("threshold1")?
            .ok_or_else(|| Error::InvalidRequest("threshold1 is required".to_string()))?;
        let thresholds = [Some(threshold1), read("threshold2")?, read("threshold3")?];
        let mut previous: Option<u32> = None;
        for threshold in thresholds.into_iter().flatten() {
            if threshold > MAX_THRESHOLD_AGE {
                return Err(Error::InvalidRequest(format!(
                    "threshold out of range 0..={MAX_THRESHOLD_AGE}: {threshold}"
                )));
            }
            if let Some(previous) = previous {
                if threshold < previous.saturating_add(2) {
                    return Err(Error::InvalidRequest(format!(
                        "thresholds must increase by at least 2 years (got {previous} then {threshold})"
                    )));
                }
            }
            previous = Some(threshold);
        }
        Ok(Self {
            threshold1,
            threshold2: thresholds[1],
            threshold3: thresholds[2],
        })
    }
}

/// Normalized age-range response (fields are `None` when the platform
/// reports no value, e.g. Android before signals are shared).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AgeRangeResponse {
    pub lower_bound: Option<u32>,
    pub upper_bound: Option<u32>,
    /// Android source tier (`TIER_A`..`TIER_D`) when reported.
    pub age_range_source: Option<String>,
    /// iOS declaration (`selfDeclared`/`guardianDeclared`/`confirmed`).
    pub age_range_declaration: Option<String>,
    /// Android significant-change status when reported.
    pub significant_change_status: Option<String>,
}

impl AgeRangeResponse {
    /// Parse a native response JSON object. Unknown fields are ignored;
    /// malformed bound types are treated as absent.
    ///
    /// # Errors
    /// [`Error::InvalidJson`].
    pub fn parse(json: &str) -> Result<Self, Error> {
        let value: Value =
            serde_json::from_str(json).map_err(|error| Error::InvalidJson(error.to_string()))?;
        let object = value
            .as_object()
            .ok_or_else(|| Error::InvalidRequest("response must be a JSON object".to_string()))?;
        let bound = |field: &str| -> Option<u32> {
            object
                .get(field)
                .and_then(Value::as_u64)
                .and_then(|value| u32::try_from(value).ok())
        };
        let text = |field: &str| -> Option<String> {
            object
                .get(field)
                .and_then(Value::as_str)
                .map(str::to_string)
        };
        Ok(Self {
            lower_bound: bound("lowerBound"),
            upper_bound: bound("upperBound"),
            age_range_source: text("ageRangeSource"),
            age_range_declaration: text("ageRangeDeclaration"),
            significant_change_status: text("significantChangeStatus"),
        })
    }

    /// Whether the response proves the user is at least `threshold`:
    /// `Some(true)` when `lowerBound >= threshold`, `Some(false)` when
    /// `upperBound < threshold`, `None` when bounds are unknown or the
    /// threshold falls inside the reported range.
    #[must_use]
    pub fn meets_threshold(&self, threshold: u32) -> Option<bool> {
        if let Some(lower) = self.lower_bound {
            if lower >= threshold {
                return Some(true);
            }
        }
        if let Some(upper) = self.upper_bound {
            if upper < threshold {
                return Some(false);
            }
        }
        None
    }
}

/// Validate a fake-signals payload (Android test doubles): either a
/// signals object or an `{errorCode}` object, never both; `"null"`
/// clears fakes.
///
/// # Errors
/// [`Error::InvalidJson`] / [`Error::FakeSignalsConflict`].
pub fn validate_fake_signals(json: &str) -> Result<Option<AgeRangeResponse>, Error> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| Error::InvalidJson(error.to_string()))?;
    if value.is_null() {
        return Ok(None);
    }
    let object = value.as_object().ok_or_else(|| {
        Error::InvalidRequest("fake signals must be an object or null".to_string())
    })?;
    let has_signals = object.keys().any(|key| {
        !matches!(key.as_str(), "errorCode" | "ageSignalsStatus" | "installId")
            && matches!(
                object.get(key),
                Some(Value::String(_)) | Some(Value::Number(_))
            )
    });
    if has_signals && object.contains_key("errorCode") {
        return Err(Error::FakeSignalsConflict);
    }
    Ok(Some(AgeRangeResponse::parse(json)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_threshold_validation() {
        let request =
            AgeRequest::parse(r#"{"threshold1": 10, "threshold2": 13, "threshold3": 18}"#).unwrap();
        assert_eq!(request.threshold1, 10);
        assert_eq!(request.threshold2, Some(13));
        assert_eq!(request.threshold3, Some(18));

        assert_eq!(
            AgeRequest::parse(r#"{"threshold1": 18}"#)
                .unwrap()
                .threshold2,
            None
        );
        for bad in [
            r#"{}"#,
            r#"{"threshold1": 18, "threshold2": 19}"#, // only 1 apart
            r#"{"threshold1": 18, "threshold2": 17}"#, // decreasing
            r#"{"threshold1": 121}"#,                  // out of range
            r#"{"threshold1": "18"}"#,                 // wrong type
            r#"{"threshold1": 13, "threshold3": 14}"#, // 13 -> 14 is 1 apart
        ] {
            assert!(
                matches!(AgeRequest::parse(bad), Err(Error::InvalidRequest(_))),
                "expected InvalidRequest for {bad}"
            );
        }
        assert!(matches!(
            AgeRequest::parse("nope"),
            Err(Error::InvalidJson(_))
        ));
    }

    #[test]
    fn response_parse_and_threshold_checks() {
        let response = AgeRangeResponse::parse(
            r#"{"lowerBound": 13, "upperBound": 15, "ageRangeSource": "TIER_B"}"#,
        )
        .unwrap();
        assert_eq!(response.lower_bound, Some(13));
        assert_eq!(response.upper_bound, Some(15));
        assert_eq!(response.age_range_source.as_deref(), Some("TIER_B"));
        assert_eq!(response.meets_threshold(13), Some(true));
        assert_eq!(response.meets_threshold(16), Some(false));
        assert_eq!(response.meets_threshold(14), None);

        let unknown =
            AgeRangeResponse::parse(r#"{"lowerBound": null, "upperBound": null}"#).unwrap();
        assert_eq!(unknown.meets_threshold(18), None);
        assert_eq!(unknown.lower_bound, None);
    }

    #[test]
    fn fake_signals_validation() {
        assert_eq!(validate_fake_signals("null").unwrap(), None);
        let fake = validate_fake_signals(
            r#"{"ageSignalsStatus": "SHARED", "lowerBound": 13, "upperBound": 15}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(fake.lower_bound, Some(13));
        // Error-code-only payload parses as an empty response shell.
        assert!(
            validate_fake_signals(r#"{"errorCode": -4}"#)
                .unwrap()
                .is_some()
        );
        // Signals + errorCode together conflict.
        assert!(matches!(
            validate_fake_signals(r#"{"errorCode": -4, "lowerBound": 13}"#),
            Err(Error::FakeSignalsConflict)
        ));
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Undetermined);
        assert_eq!(snapshot.to_record(), ("undetermined", false));
    }
}
