//! `strata-m-health` — the portable core for the `health` module.
//!
//! The core owns availability/permission snapshots and parsing and
//! validation of permission requests, record queries, and records to
//! write. Permission status reuses `strata-m-contacts`; date-range
//! validation reuses `strata-m-calendar`. Native shims talk to
//! HealthKit / Health Connect and supply the platform availability
//! truth.
//!
//! The module spec (`spec/health.spec.ts`) maps:
//! - `isAvailableAsync()` → [`is_available`],
//! - `permissionsAsync()` / `requestPermissionsAsync(p)` →
//!   [`HealthPermissions`] (after [`parse_permission_request`]),
//! - `recordsAsync(options)` → [`parse_query`] + [`filter_records`],
//! - `writeRecordsAsync(records)` → [`parse_records`].
//!
//! No panics: failures are typed [`Error`]s.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use serde_json::Value;
use strata_m_contacts::PermissionStatus;

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// Input was not valid JSON.
    InvalidJson(String),
    /// A permission request was empty or malformed.
    InvalidRequest(String),
    /// A record to write was malformed.
    InvalidRecord(String),
    /// A records query was malformed.
    InvalidQuery(String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidJson(message) => {
                write!(f, "health: invalid JSON: {message}")
            }
            Self::InvalidRequest(message) => {
                write!(f, "health: invalid permission request: {message}")
            }
            Self::InvalidRecord(message) => {
                write!(f, "health: invalid record: {message}")
            }
            Self::InvalidQuery(message) => {
                write!(f, "health: invalid query: {message}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Pass through the platform availability truth (HealthKit presence /
/// Health Connect availability), as reported by the native shim.
#[must_use]
pub const fn is_available(platform_available: bool) -> bool {
    platform_available
}

/// Permission snapshot for health (`{available, status, granted}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealthPermissions {
    /// Whether the platform health store is available.
    pub available: bool,
    /// Normalized authorization status.
    pub status: PermissionStatus,
}

impl HealthPermissions {
    #[must_use]
    pub const fn new(available: bool, status: PermissionStatus) -> Self {
        Self { available, status }
    }

    /// `(available, status_str, granted)` for the bridge record.
    #[must_use]
    pub const fn to_record_fields(&self) -> (bool, &'static str, bool) {
        (
            self.available,
            self.status.as_str(),
            self.status.is_granted(),
        )
    }
}

/// Parse a permission request argument: a JSON array of strings
/// (`["Steps", "HeartRate"]`, the playground/legacy format) or a
/// comma-separated list. Blank entries are dropped and the result is
/// deduped preserving order.
///
/// # Errors
/// [`Error::InvalidJson`] for malformed JSON arrays,
/// [`Error::InvalidRequest`] for non-string entries or an empty result.
pub fn parse_permission_request(input: &str) -> Result<Vec<String>, Error> {
    let trimmed = input.trim();
    let names: Vec<String> = if trimmed.starts_with('[') {
        let value: Value =
            serde_json::from_str(trimmed).map_err(|error| Error::InvalidJson(error.to_string()))?;
        let items = value
            .as_array()
            .ok_or_else(|| Error::InvalidRequest("expected a JSON array of strings".to_string()))?;
        let mut names = Vec::with_capacity(items.len());
        for item in items {
            let name = item.as_str().ok_or_else(|| {
                Error::InvalidRequest(format!("permission must be a string, got {item}"))
            })?;
            names.push(name.to_string());
        }
        names
    } else {
        trimmed
            .split(',')
            .map(|part| part.trim().to_string())
            .filter(|part| !part.is_empty())
            .collect()
    };

    let mut deduped: Vec<String> = Vec::new();
    for name in names {
        let name = name.trim().to_string();
        if !name.is_empty() && !deduped.contains(&name) {
            deduped.push(name);
        }
    }
    if deduped.is_empty() {
        return Err(Error::InvalidRequest(
            "at least one permission is required".to_string(),
        ));
    }
    Ok(deduped)
}

/// One health record (`{id, type, startDate, endDate, value, unit}`).
#[derive(Debug, Clone, PartialEq)]
pub struct HealthRecord {
    pub id: String,
    pub kind: String,
    pub start_date: String,
    pub end_date: String,
    pub value: f64,
    pub unit: String,
}

/// A parsed `recordsAsync` query (`{type, startDate, endDate, limit}`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecordsQuery {
    pub kind: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
    pub limit: Option<usize>,
}

/// Parse a records query JSON object. Unknown fields are ignored.
///
/// # Errors
/// [`Error::InvalidJson`] or [`Error::InvalidQuery`] (non-object
/// payload, non-string fields, negative/non-integer limit, reversed
/// bounds).
pub fn parse_query(json: &str) -> Result<RecordsQuery, Error> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| Error::InvalidJson(error.to_string()))?;
    let object = value
        .as_object()
        .ok_or_else(|| Error::InvalidQuery("expected a JSON object".to_string()))?;

    let string_field = |field: &str| -> Result<Option<String>, Error> {
        match object.get(field) {
            None => Ok(None),
            Some(Value::String(text)) if !text.is_empty() => Ok(Some(text.clone())),
            Some(Value::String(_)) => Ok(None),
            Some(other) => Err(Error::InvalidQuery(format!(
                "{field} must be a string, got {other}"
            ))),
        }
    };

    let limit = match object.get("limit") {
        None => None,
        Some(Value::Number(number)) => {
            let parsed = number.as_u64().ok_or_else(|| {
                Error::InvalidQuery(format!(
                    "limit must be a non-negative integer, got {number}"
                ))
            })?;
            Some(parsed as usize)
        }
        Some(other) => {
            return Err(Error::InvalidQuery(format!(
                "limit must be a number, got {other}"
            )));
        }
    };

    let query = RecordsQuery {
        kind: string_field("type")?,
        start: string_field("startDate")?,
        end: string_field("endDate")?,
        limit,
    };
    if let (Some(start), Some(end)) = (&query.start, &query.end) {
        strata_m_calendar::parse_event_range(start, end)
            .map_err(|error| Error::InvalidQuery(error.to_string()))?;
    }
    Ok(query)
}

/// Filter records by kind and lexicographic ISO overlap with the
/// query bounds, then apply `limit`.
#[must_use]
pub fn filter_records(records: &[HealthRecord], query: &RecordsQuery) -> Vec<HealthRecord> {
    let mut kept: Vec<HealthRecord> = records
        .iter()
        .filter(|record| {
            query.kind.as_ref().is_none_or(|kind| &record.kind == kind)
                && query
                    .start
                    .as_ref()
                    .is_none_or(|start| &record.end_date >= start)
                && query
                    .end
                    .as_ref()
                    .is_none_or(|end| &record.start_date <= end)
        })
        .cloned()
        .collect();
    if let Some(limit) = query.limit {
        kept.truncate(limit);
    }
    kept
}

/// Parse and validate records to write: a JSON array of
/// `{id?, type|kind, startDate, endDate, value, unit?}` objects. Each
/// record needs a non-empty kind, valid non-empty bounds with
/// end ≥ start (shared calendar range check), and a finite numeric
/// value.
///
/// # Errors
/// [`Error::InvalidJson`] or [`Error::InvalidRecord`].
pub fn parse_records(json: &str) -> Result<Vec<HealthRecord>, Error> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| Error::InvalidJson(error.to_string()))?;
    let items = value
        .as_array()
        .ok_or_else(|| Error::InvalidRecord("expected a JSON array".to_string()))?;
    let mut records = Vec::with_capacity(items.len());
    for item in items {
        records.push(parse_record(item)?);
    }
    Ok(records)
}

fn parse_record(item: &Value) -> Result<HealthRecord, Error> {
    let object = item
        .as_object()
        .ok_or_else(|| Error::InvalidRecord("record must be an object".to_string()))?;
    let string_field = |field: &str| -> String {
        object
            .get(field)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };

    let kind = {
        let from_type = string_field("type");
        if from_type.is_empty() {
            string_field("kind")
        } else {
            from_type
        }
    };
    if kind.is_empty() {
        return Err(Error::InvalidRecord("record type is required".to_string()));
    }
    let start_date = string_field("startDate");
    let end_date = string_field("endDate");
    strata_m_calendar::parse_event_range(&start_date, &end_date)
        .map_err(|error| Error::InvalidRecord(error.to_string()))?;

    let value = object
        .get("value")
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
        .ok_or_else(|| Error::InvalidRecord("record value must be a finite number".to_string()))?;

    Ok(HealthRecord {
        id: string_field("id"),
        kind,
        start_date,
        end_date,
        value,
        unit: string_field("unit"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(kind: &str, start: &str, end: &str, value: f64) -> HealthRecord {
        HealthRecord {
            id: String::new(),
            kind: kind.to_string(),
            start_date: start.to_string(),
            end_date: end.to_string(),
            value,
            unit: "count".to_string(),
        }
    }

    #[test]
    fn availability_and_snapshot_fields() {
        assert!(is_available(true));
        assert!(!is_available(false));
        let granted = HealthPermissions::new(true, PermissionStatus::Granted);
        assert_eq!(granted.to_record_fields(), (true, "granted", true));
        let unavailable = HealthPermissions::new(false, PermissionStatus::Undetermined);
        assert_eq!(
            unavailable.to_record_fields(),
            (false, "undetermined", false)
        );
    }

    #[test]
    fn permission_request_parsing() {
        assert_eq!(
            parse_permission_request(r#"["Steps", "HeartRate", "Steps"]"#).unwrap(),
            vec!["Steps".to_string(), "HeartRate".to_string()]
        );
        assert_eq!(
            parse_permission_request("Steps, HeartRate").unwrap(),
            vec!["Steps".to_string(), "HeartRate".to_string()]
        );
        assert!(matches!(
            parse_permission_request(""),
            Err(Error::InvalidRequest(_))
        ));
        assert!(matches!(
            parse_permission_request("[]"),
            Err(Error::InvalidRequest(_))
        ));
        assert!(matches!(
            parse_permission_request("[42]"),
            Err(Error::InvalidRequest(_))
        ));
        assert!(matches!(
            parse_permission_request("["),
            Err(Error::InvalidJson(_))
        ));
    }

    #[test]
    fn query_parsing_and_validation() {
        let query = parse_query(r#"{"type": "Steps", "limit": 5}"#).unwrap();
        assert_eq!(query.kind.as_deref(), Some("Steps"));
        assert_eq!(query.limit, Some(5));

        assert_eq!(parse_query("{}").unwrap(), RecordsQuery::default());
        assert!(matches!(parse_query("[1]"), Err(Error::InvalidQuery(_))));
        assert!(matches!(
            parse_query(r#"{"limit": -1}"#),
            Err(Error::InvalidQuery(_))
        ));
        assert!(matches!(
            parse_query(r#"{"startDate": "2026-01-02", "endDate": "2026-01-01"}"#),
            Err(Error::InvalidQuery(_))
        ));
    }

    #[test]
    fn filtering_by_kind_range_and_limit() {
        let records = vec![
            record("Steps", "2026-01-01", "2026-01-02", 100.0),
            record("HeartRate", "2026-01-01", "2026-01-02", 72.0),
            record("Steps", "2026-02-01", "2026-02-02", 200.0),
            record("Steps", "2026-01-10", "2026-01-25", 300.0),
        ];
        let steps = parse_query(r#"{"type": "Steps"}"#).unwrap();
        assert_eq!(filter_records(&records, &steps).len(), 3);

        let window =
            parse_query(r#"{"startDate": "2026-01-15", "endDate": "2026-01-20"}"#).unwrap();
        let in_window = filter_records(&records, &window);
        assert_eq!(in_window.len(), 1);
        assert_eq!(in_window[0].value, 300.0);

        let limited = parse_query(r#"{"type": "Steps", "limit": 1}"#).unwrap();
        let kept = filter_records(&records, &limited);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].value, 100.0);

        assert_eq!(filter_records(&records, &RecordsQuery::default()).len(), 4);
    }

    #[test]
    fn write_records_validation() {
        let records = parse_records(
            r#"[{"id": "r1", "type": "Steps", "startDate": "2026-01-01", "endDate": "2026-01-01", "value": 42, "unit": "count"}]"#,
        )
        .unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].id, "r1");
        assert_eq!(records[0].kind, "Steps");
        assert_eq!(records[0].value, 42.0);

        // `kind` is accepted as an alias for `type`.
        let aliased = parse_records(
            r#"[{"kind": "HeartRate", "startDate": "2026-01-01", "endDate": "2026-01-02", "value": 72.5}]"#,
        )
        .unwrap();
        assert_eq!(aliased[0].kind, "HeartRate");

        assert!(matches!(
            parse_records(r#"[{"startDate": "2026-01-01", "endDate": "2026-01-01", "value": 1}]"#),
            Err(Error::InvalidRecord(_))
        ));
        assert!(matches!(
            parse_records(
                r#"[{"type": "Steps", "startDate": "2026-01-02", "endDate": "2026-01-01", "value": 1}]"#
            ),
            Err(Error::InvalidRecord(_))
        ));
        assert!(matches!(
            parse_records(
                r#"[{"type": "Steps", "startDate": "2026-01-01", "endDate": "2026-01-01", "value": "lots"}]"#
            ),
            Err(Error::InvalidRecord(_))
        ));
        assert!(matches!(
            parse_records(r#"{"type": "Steps"}"#),
            Err(Error::InvalidRecord(_))
        ));
    }
}
