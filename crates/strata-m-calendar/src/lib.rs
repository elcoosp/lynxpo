//! `strata-m-calendar` — the portable core for the `calendar` module.
//!
//! The core owns calendar/event record parsing, ISO date-range
//! validation and filtering, and event-draft validation. Permission
//! snapshots reuse `strata-m-contacts`. Native shims only read
//! EventKit / the Android calendar provider and write events.
//!
//! The module spec (`spec/calendar.spec.ts`) maps:
//! - `getCalendars()` → [`parse_calendars`],
//! - `getEvents(startDate, endDate)` → [`parse_event_range`] +
//!   [`filter_events`],
//! - `getPermissions()` / `requestPermissions()` →
//!   [`strata_m_contacts::PermissionSnapshot`],
//! - `createEvent(title, startDate, endDate)` → [`validate_draft`] +
//!   [`make_event_id`].
//!
//! Date handling is lexicographic over ISO-8601 strings (the legacy
//! surface passes strings end-to-end); validation requires non-empty
//! bounds with start ≤ end, and drafts additionally require a
//! non-empty title and end after start.
//!
//! No panics: failures are typed [`Error`]s.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// A required field (title or date bound) was empty.
    EmptyField(&'static str),
    /// The end date is not after the start date.
    EndNotAfterStart,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EmptyField(field) => write!(f, "calendar: {field} is required"),
            Self::EndNotAfterStart => f.write_str("calendar: end date must be after start date"),
        }
    }
}

impl std::error::Error for Error {}

/// One calendar as reported to JS (`{id, title, allowsModifications}`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarRecord {
    pub id: String,
    pub title: String,
    pub allows_modifications: bool,
}

/// Parse raw `(id, title, allows_modifications)` triples from a native
/// enumeration; missing id/title default to `""`, mirroring the iOS
/// twin's `?: @""` mapping.
#[must_use]
pub fn parse_calendars(raw: &[(Option<String>, Option<String>, bool)]) -> Vec<CalendarRecord> {
    raw.iter()
        .map(|(id, title, allows)| CalendarRecord {
            id: id.clone().unwrap_or_default(),
            title: title.clone().unwrap_or_default(),
            allows_modifications: *allows,
        })
        .collect()
}

/// One event over an ISO-8601 `[start, end]` span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRecord {
    pub id: String,
    pub title: String,
    pub start_date: String,
    pub end_date: String,
}

/// A validated ISO date range for `getEvents`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateRange {
    pub start: String,
    pub end: String,
}

/// Validate a query range: both bounds non-empty, start ≤ end
/// (lexicographic ISO-8601 comparison).
///
/// # Errors
/// [`Error::EmptyField`] or [`Error::EndNotAfterStart`].
pub fn parse_event_range(start: &str, end: &str) -> Result<DateRange, Error> {
    if start.is_empty() {
        return Err(Error::EmptyField("startDate"));
    }
    if end.is_empty() {
        return Err(Error::EmptyField("endDate"));
    }
    if end < start {
        return Err(Error::EndNotAfterStart);
    }
    Ok(DateRange {
        start: start.to_string(),
        end: end.to_string(),
    })
}

/// Keep events overlapping `range` (`event.start < range.end &&
/// event.end > range.start`, lexicographic).
#[must_use]
pub fn filter_events(events: &[EventRecord], range: &DateRange) -> Vec<EventRecord> {
    events
        .iter()
        .filter(|event| event.start_date < range.end && event.end_date > range.start)
        .cloned()
        .collect()
}

/// A validated event creation request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDraft {
    pub title: String,
    pub start_date: String,
    pub end_date: String,
}

/// Validate a `createEvent` request: non-empty title and bounds, end
/// strictly after start.
///
/// # Errors
/// [`Error::EmptyField`] or [`Error::EndNotAfterStart`].
pub fn validate_draft(title: &str, start_date: &str, end_date: &str) -> Result<EventDraft, Error> {
    if title.is_empty() {
        return Err(Error::EmptyField("title"));
    }
    let range = parse_event_range(start_date, end_date)?;
    if range.end == range.start {
        return Err(Error::EndNotAfterStart);
    }
    Ok(EventDraft {
        title: title.to_string(),
        start_date: range.start,
        end_date: range.end,
    })
}

/// Shape an event id the way the Android twin does (`event-<millis>`);
/// the shim supplies the current Unix time in milliseconds.
#[must_use]
pub fn make_event_id(unix_millis: u64) -> String {
    format!("event-{unix_millis}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(id: &str, start: &str, end: &str) -> EventRecord {
        EventRecord {
            id: id.to_string(),
            title: id.to_string(),
            start_date: start.to_string(),
            end_date: end.to_string(),
        }
    }

    #[test]
    fn calendar_parsing_defaults_missing_fields() {
        let raw = vec![
            (Some("cal-1".to_string()), Some("Work".to_string()), true),
            (None, None, false),
        ];
        let calendars = parse_calendars(&raw);
        assert_eq!(calendars.len(), 2);
        assert_eq!(calendars[0].id, "cal-1");
        assert_eq!(calendars[0].title, "Work");
        assert!(calendars[0].allows_modifications);
        assert_eq!(calendars[1].id, "");
        assert_eq!(calendars[1].title, "");
        assert!(!calendars[1].allows_modifications);
    }

    #[test]
    fn range_validation() {
        assert!(matches!(
            parse_event_range("", "2026-01-02"),
            Err(Error::EmptyField("startDate"))
        ));
        assert!(matches!(
            parse_event_range("2026-01-01", ""),
            Err(Error::EmptyField("endDate"))
        ));
        assert!(matches!(
            parse_event_range("2026-01-02", "2026-01-01"),
            Err(Error::EndNotAfterStart)
        ));
        assert!(parse_event_range("2026-01-01", "2026-01-01").is_ok());
        assert!(parse_event_range("2026-01-01", "2026-01-02").is_ok());
    }

    #[test]
    fn filter_keeps_overlapping_events() {
        let range = parse_event_range("2026-01-10", "2026-01-20").unwrap();
        let events = vec![
            event("before", "2026-01-01", "2026-01-05"),
            event("touch-start", "2026-01-05", "2026-01-10"),
            event("inside", "2026-01-12", "2026-01-13"),
            event("spanning", "2026-01-01", "2026-01-31"),
            event("touch-end", "2026-01-20", "2026-01-25"),
            event("after", "2026-01-25", "2026-01-26"),
        ];
        let found = filter_events(&events, &range);
        let kept: Vec<&str> = found.iter().map(|found| found.id.as_str()).collect();
        assert_eq!(kept, vec!["inside", "spanning"]);
    }

    #[test]
    fn draft_validation() {
        assert!(matches!(
            validate_draft("", "2026-01-01", "2026-01-02"),
            Err(Error::EmptyField("title"))
        ));
        assert!(matches!(
            validate_draft("Standup", "", "2026-01-02"),
            Err(Error::EmptyField("startDate"))
        ));
        // Zero-length drafts are rejected (end must be strictly after).
        assert!(matches!(
            validate_draft("Standup", "2026-01-01", "2026-01-01"),
            Err(Error::EndNotAfterStart)
        ));
        assert!(matches!(
            validate_draft("Standup", "2026-01-02", "2026-01-01"),
            Err(Error::EndNotAfterStart)
        ));
        let draft = validate_draft("Standup", "2026-01-01", "2026-01-02").unwrap();
        assert_eq!(draft.title, "Standup");
    }

    #[test]
    fn event_id_shape_and_permission_snapshot_reuse() {
        assert_eq!(make_event_id(1_700_000_000_000), "event-1700000000000");
        let snapshot = PermissionSnapshot::new(PermissionStatus::Granted);
        assert_eq!(snapshot.to_record(), ("granted", true));
    }
}
