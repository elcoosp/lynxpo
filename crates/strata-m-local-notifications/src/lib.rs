//! `strata-m-local-notifications` — the portable core for the
//! `local-notifications` module (M8; the scheduling half of Expo's
//! `expo-notifications`, complementary to `@strata/notifications`
//! permission/token surface).
//!
//! The core owns trigger parsing and next-fire computation
//! (time-interval, date, daily/weekly/monthly/yearly calendar
//! triggers), the scheduled-notification registry, and badge count
//! state. Native shims register the computed fire dates with
//! `UNUserNotificationCenter` / `NotificationManager` alarms.
//!
//! Times are ISO-8601 UTC strings (`YYYY-MM-DDTHH:MM:SSZ`, optional
//! fractional seconds truncated). Calendar math is proleptic-Gregorian
//! civil-date arithmetic — no timezone database: weekly `weekday`
//! follows the Expo convention `1 = Sunday … 7 = Saturday`, monthly
//! days clamp to the month length, and yearly Feb 29 clamps to Feb 28
//! in non-leap years. Shims convert local wall-clock triggers to UTC
//! before calling in.
//!
//! No panics: failures are typed [`Error`]s.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use serde_json::Value;
use strata_m_contacts::PermissionStatus;

pub use strata_m_contacts::PermissionSnapshot;

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// Input was not valid JSON.
    InvalidJson(String),
    /// The request payload was malformed.
    InvalidRequest(String),
    /// The trigger payload was malformed or out of range.
    InvalidTrigger(String),
    /// A date string was not valid UTC ISO-8601.
    InvalidDate(String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidJson(message) => write!(f, "local-notifications: invalid JSON: {message}"),
            Self::InvalidRequest(message) => {
                write!(f, "local-notifications: invalid request: {message}")
            }
            Self::InvalidTrigger(message) => {
                write!(f, "local-notifications: invalid trigger: {message}")
            }
            Self::InvalidDate(message) => {
                write!(f, "local-notifications: invalid date: {message}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// A parsed schedulable trigger.
#[derive(Debug, Clone, PartialEq)]
pub enum Trigger {
    /// Fire immediately (null trigger in the Expo API).
    Immediate,
    /// `seconds` from the scheduling instant (repeats handled by the
    /// shim's rescheduling; next fire is always the first).
    TimeInterval { seconds: f64 },
    /// Fire at an absolute instant.
    Date { at_epoch_s: i64 },
    /// Daily at `hour:minute` UTC.
    Daily { hour: u32, minute: u32 },
    /// Weekly on `weekday` (Expo: 1 = Sunday) at `hour:minute` UTC.
    Weekly {
        weekday: u32,
        hour: u32,
        minute: u32,
    },
    /// Monthly on `day` (clamped to month length) at `hour:minute`.
    Monthly { day: u32, hour: u32, minute: u32 },
    /// Yearly on `month`/`day` (clamped) at `hour:minute`.
    Yearly {
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
    },
}

/// Parse a trigger JSON value. Accepts both the Expo enum string forms
/// (`"timeInterval"`, `"date"`, `"daily"`, `"weekly"`, `"monthly"`,
/// `"yearly"`) and the legacy bare `{seconds, repeats}` shape.
///
/// # Errors
/// [`Error::InvalidTrigger`] for malformed or out-of-range fields,
/// [`Error::InvalidDate`] for unparseable date triggers.
pub fn parse_trigger(value: &Value) -> Result<Trigger, Error> {
    if value.is_null() {
        return Ok(Trigger::Immediate);
    }
    let object = value
        .as_object()
        .ok_or_else(|| Error::InvalidTrigger("trigger must be an object or null".to_string()))?;
    let type_name = object
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default();

    let hour_minute = |object: &serde_json::Map<String, Value>| -> Result<(u32, u32), Error> {
        let hour = field_u32(object, "hour")
            .ok_or_else(|| Error::InvalidTrigger("calendar trigger requires hour".to_string()))?;
        let minute = field_u32(object, "minute").unwrap_or(0);
        if hour > 23 || minute > 59 {
            return Err(Error::InvalidTrigger(format!(
                "hour/minute out of range: {hour}:{minute}"
            )));
        }
        Ok((hour, minute))
    };

    match type_name {
        "timeInterval" | "" => {
            let seconds = object
                .get("seconds")
                .and_then(Value::as_f64)
                .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
                .ok_or_else(|| {
                    Error::InvalidTrigger("timeInterval requires seconds > 0".to_string())
                })?;
            Ok(Trigger::TimeInterval { seconds })
        }
        "date" => {
            let date = object
                .get("date")
                .and_then(Value::as_str)
                .ok_or_else(|| Error::InvalidTrigger("date trigger requires date".to_string()))?;
            let at_epoch_s = iso_to_epoch_s(date)?;
            Ok(Trigger::Date { at_epoch_s })
        }
        "daily" => {
            let (hour, minute) = hour_minute(object)?;
            Ok(Trigger::Daily { hour, minute })
        }
        "weekly" => {
            let weekday = field_u32(object, "weekday").ok_or_else(|| {
                Error::InvalidTrigger("weekly trigger requires weekday 1..=7".to_string())
            })?;
            if !(1..=7).contains(&weekday) {
                return Err(Error::InvalidTrigger(format!(
                    "weekday out of range 1..=7: {weekday}"
                )));
            }
            let (hour, minute) = hour_minute(object)?;
            Ok(Trigger::Weekly {
                weekday,
                hour,
                minute,
            })
        }
        "monthly" => {
            let day = field_u32(object, "day").ok_or_else(|| {
                Error::InvalidTrigger("monthly trigger requires day 1..=31".to_string())
            })?;
            if !(1..=31).contains(&day) {
                return Err(Error::InvalidTrigger(format!(
                    "day out of range 1..=31: {day}"
                )));
            }
            let (hour, minute) = hour_minute(object)?;
            Ok(Trigger::Monthly { hour, minute, day })
        }
        "yearly" => {
            let month = field_u32(object, "month").ok_or_else(|| {
                Error::InvalidTrigger("yearly trigger requires month 1..=12".to_string())
            })?;
            let day = field_u32(object, "day").ok_or_else(|| {
                Error::InvalidTrigger("yearly trigger requires day 1..=31".to_string())
            })?;
            if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
                return Err(Error::InvalidTrigger(format!(
                    "month/day out of range: {month}/{day}"
                )));
            }
            let (hour, minute) = hour_minute(object)?;
            Ok(Trigger::Yearly {
                month,
                day,
                hour,
                minute,
            })
        }
        other => Err(Error::InvalidTrigger(format!(
            "unsupported trigger type: {other}"
        ))),
    }
}

fn field_u32(object: &serde_json::Map<String, Value>, field: &str) -> Option<u32> {
    object
        .get(field)
        .and_then(Value::as_u64)
        .map(|value| value as u32)
}

/// Compute the next fire instant strictly after `from_epoch_s`, as an
/// ISO string; one-shot date triggers in the past yield `None`.
#[must_use]
pub fn next_fire_iso(trigger: &Trigger, from_epoch_s: i64) -> Option<String> {
    next_fire_epoch_s(trigger, from_epoch_s).map(epoch_s_to_iso)
}

fn next_fire_epoch_s(trigger: &Trigger, from_epoch_s: i64) -> Option<i64> {
    match *trigger {
        Trigger::Immediate => Some(from_epoch_s),
        Trigger::TimeInterval { seconds } => {
            Some(from_epoch_s.saturating_add(seconds.ceil() as i64))
        }
        Trigger::Date { at_epoch_s } => {
            if at_epoch_s > from_epoch_s {
                Some(at_epoch_s)
            } else {
                None
            }
        }
        Trigger::Daily { hour, minute } => {
            let (year, month, day) = civil_from_days(from_epoch_s.div_euclid(SECS_PER_DAY));
            let today = epoch_at(year, month, day, hour, minute);
            if today > from_epoch_s {
                Some(today)
            } else {
                Some(today + SECS_PER_DAY)
            }
        }
        Trigger::Weekly {
            weekday,
            hour,
            minute,
        } => {
            let from_day = from_epoch_s.div_euclid(SECS_PER_DAY);
            let current = weekday_sunday0(from_day) + 1; // Expo: 1 = Sunday
            let mut delta = (i64::from(weekday) - current).rem_euclid(7);
            let mut candidate_day = from_day + delta;
            let mut candidate = epoch_at_day(candidate_day, hour, minute);
            if candidate <= from_epoch_s {
                candidate_day += 7;
                delta = 7;
                let _ = delta;
                candidate = epoch_at_day(candidate_day, hour, minute);
            }
            Some(candidate)
        }
        Trigger::Monthly { day, hour, minute } => {
            let (mut year, mut month, _) = civil_from_days(from_epoch_s.div_euclid(SECS_PER_DAY));
            loop {
                let clamped = day.min(days_in_month(year, month));
                let candidate = epoch_at(year, month, clamped, hour, minute);
                if candidate > from_epoch_s {
                    return Some(candidate);
                }
                month += 1;
                if month > 12 {
                    month = 1;
                    year += 1;
                }
            }
        }
        Trigger::Yearly {
            month,
            day,
            hour,
            minute,
        } => {
            let (mut year, _, _) = civil_from_days(from_epoch_s.div_euclid(SECS_PER_DAY));
            loop {
                let clamped = day.min(days_in_month(year, month));
                let candidate = epoch_at(year, month, clamped, hour, minute);
                if candidate > from_epoch_s {
                    return Some(candidate);
                }
                year += 1;
            }
        }
    }
}

const SECS_PER_DAY: i64 = 86_400;

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
#[must_use]
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(month) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`days_from_civil`].
#[must_use]
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { y + 1 } else { y }, month, day)
}

fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

fn weekday_sunday0(days: i64) -> i64 {
    // 1970-01-01 (day 0) was a Thursday: Sunday=0 makes day0 == 4.
    (days + 4).rem_euclid(7)
}

fn epoch_at_day(day: i64, hour: u32, minute: u32) -> i64 {
    day * SECS_PER_DAY + i64::from(hour) * 3600 + i64::from(minute) * 60
}

fn epoch_at(year: i64, month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    epoch_at_day(days_from_civil(year, month, day), hour, minute)
}

/// Parse a UTC ISO-8601 timestamp (`YYYY-MM-DDTHH:MM:SS[.fff]Z`) to
/// epoch seconds (fractional seconds truncated).
///
/// # Errors
/// [`Error::InvalidDate`] for malformed input.
pub fn iso_to_epoch_s(text: &str) -> Result<i64, Error> {
    let invalid = || Error::InvalidDate(text.to_string());
    let text = text.trim();
    let body = text.strip_suffix('Z').ok_or_else(invalid)?;
    let (date_part, time_part) = body.split_once('T').ok_or_else(invalid)?;
    let mut date = date_part.split('-');
    let year: i64 = date
        .next()
        .ok_or_else(invalid)?
        .parse()
        .map_err(|_| invalid())?;
    let month: u32 = date
        .next()
        .ok_or_else(invalid)?
        .parse()
        .map_err(|_| invalid())?;
    let day: u32 = date
        .next()
        .ok_or_else(invalid)?
        .parse()
        .map_err(|_| invalid())?;
    if date.next().is_some()
        || !(1..=12).contains(&month)
        || day == 0
        || day > days_in_month(year, month)
    {
        return Err(invalid());
    }
    let time_main = time_part.split('.').next().unwrap_or(time_part);
    let mut time = time_main.split(':');
    let hour: u32 = time
        .next()
        .ok_or_else(invalid)?
        .parse()
        .map_err(|_| invalid())?;
    let minute: u32 = time
        .next()
        .ok_or_else(invalid)?
        .parse()
        .map_err(|_| invalid())?;
    let second: u32 = time
        .next()
        .ok_or_else(invalid)?
        .parse()
        .map_err(|_| invalid())?;
    if time.next().is_some() || hour > 23 || minute > 59 || second > 60 {
        return Err(invalid());
    }
    Ok(epoch_at(year, month, day, hour, minute) + i64::from(second.min(59)))
}

/// Format epoch seconds as `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn epoch_s_to_iso(epoch_s: i64) -> String {
    let days = epoch_s.div_euclid(SECS_PER_DAY);
    let secs = epoch_s.rem_euclid(SECS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

/// One scheduled notification record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledNotification {
    pub identifier: String,
    pub title: String,
    pub body: String,
    pub next_fire_iso: Option<String>,
}

/// Scheduling registry + badge state.
#[derive(Debug, Clone, Default)]
pub struct Scheduler {
    entries: Vec<ScheduledNotification>,
    next_id: u64,
    badge_count: i64,
}

impl Scheduler {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate + register a schedule request JSON of the Expo shape
    /// `{content: {title?, body?}, trigger}` evaluated against
    /// `now_iso`. Returns the assigned identifier.
    ///
    /// # Errors
    /// [`Error::InvalidJson`], [`Error::InvalidRequest`],
    /// [`Error::InvalidTrigger`], or [`Error::InvalidDate`].
    pub fn schedule(&mut self, request_json: &str, now_iso: &str) -> Result<String, Error> {
        let request: Value = serde_json::from_str(request_json)
            .map_err(|error| Error::InvalidJson(error.to_string()))?;
        let object = request
            .as_object()
            .ok_or_else(|| Error::InvalidRequest("request must be a JSON object".to_string()))?;
        let content = object
            .get("content")
            .and_then(Value::as_object)
            .ok_or_else(|| Error::InvalidRequest("request.content is required".to_string()))?;
        let title = content
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let body = content
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let trigger_value = object.get("trigger").cloned().unwrap_or(Value::Null);
        let trigger = parse_trigger(&trigger_value)?;
        let now_epoch = iso_to_epoch_s(now_iso)?;
        let next_fire = next_fire_epoch_s(&trigger, now_epoch).map(epoch_s_to_iso);

        self.next_id = self.next_id.saturating_add(1);
        let identifier = format!("notif-{}", self.next_id);
        self.entries.push(ScheduledNotification {
            identifier: identifier.clone(),
            title,
            body,
            next_fire_iso: next_fire,
        });
        Ok(identifier)
    }

    /// Cancel one scheduled notification by id. Missing ids are a no-op.
    pub fn cancel(&mut self, identifier: &str) {
        self.entries.retain(|entry| entry.identifier != identifier);
    }

    /// Cancel every scheduled notification.
    pub fn cancel_all(&mut self) {
        self.entries.clear();
    }

    /// All scheduled notifications in insertion order.
    #[must_use]
    pub fn scheduled(&self) -> &[ScheduledNotification] {
        &self.entries
    }

    /// Set the badge count. Negative/non-finite counts are rejected
    /// (`false`, state unchanged) mirroring Expo's boolean result.
    pub fn set_badge_count(&mut self, count: f64) -> bool {
        if !count.is_finite() || count < 0.0 {
            return false;
        }
        self.badge_count = count as i64;
        true
    }

    /// Current badge count (`0` = cleared).
    #[must_use]
    pub const fn badge_count(&self) -> i64 {
        self.badge_count
    }
}

/// Permission snapshot helper (shared contacts mapping).
#[must_use]
pub const fn permission_snapshot(granted: bool) -> PermissionSnapshot {
    PermissionSnapshot::new(if granted {
        PermissionStatus::Granted
    } else {
        PermissionStatus::Undetermined
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trigger(json: &str) -> Trigger {
        parse_trigger(&serde_json::from_str::<Value>(json).unwrap()).unwrap()
    }

    #[test]
    fn civil_round_trips() {
        for (year, month, day) in [
            (1970, 1, 1),
            (2026, 1, 1),
            (2024, 2, 29),
            (2000, 2, 29),
            (1900, 3, 1),
        ] {
            assert_eq!(
                civil_from_days(days_from_civil(year, month, day)),
                (year, month, day)
            );
        }
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(epoch_s_to_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_to_epoch_s("1970-01-01T00:00:00Z").unwrap(), 0);
    }

    #[test]
    fn weekday_anchor() {
        // 2026-01-01 was a Thursday (Sunday0 = 4).
        let days = days_from_civil(2026, 1, 1);
        assert_eq!(weekday_sunday0(days), 4);
    }

    #[test]
    fn next_fire_cases() {
        let from = iso_to_epoch_s("2026-01-01T10:00:00Z").unwrap(); // Thursday

        assert_eq!(
            next_fire_iso(&trigger(r#"{"type":"timeInterval","seconds":90}"#), from).as_deref(),
            Some("2026-01-01T10:01:30Z")
        );
        assert_eq!(
            next_fire_iso(
                &trigger(r#"{"type":"date","date":"2026-01-02T09:00:00Z"}"#),
                from
            )
            .as_deref(),
            Some("2026-01-02T09:00:00Z")
        );
        assert_eq!(
            next_fire_iso(
                &trigger(r#"{"type":"date","date":"2025-12-31T09:00:00Z"}"#),
                from
            ),
            None
        );
        // Daily 09:30 already passed today -> tomorrow.
        assert_eq!(
            next_fire_iso(&trigger(r#"{"type":"daily","hour":9,"minute":30}"#), from).as_deref(),
            Some("2026-01-02T09:30:00Z")
        );
        // Daily 11:00 still ahead today.
        assert_eq!(
            next_fire_iso(&trigger(r#"{"type":"daily","hour":11,"minute":0}"#), from).as_deref(),
            Some("2026-01-01T11:00:00Z")
        );
        // Weekly Friday (6) next is 2026-01-02.
        assert_eq!(
            next_fire_iso(
                &trigger(r#"{"type":"weekly","weekday":6,"hour":9,"minute":0}"#),
                from
            )
            .as_deref(),
            Some("2026-01-02T09:00:00Z")
        );
        // Weekly Thursday (5) at 09:00 passed -> next week.
        assert_eq!(
            next_fire_iso(
                &trigger(r#"{"type":"weekly","weekday":5,"hour":9,"minute":0}"#),
                from
            )
            .as_deref(),
            Some("2026-01-08T09:00:00Z")
        );
        // Monthly day 31 in Feb 2026 clamps to Feb 28.
        let jan15 = iso_to_epoch_s("2026-01-15T00:00:00Z").unwrap();
        assert_eq!(
            next_fire_iso(
                &trigger(r#"{"type":"monthly","day":31,"hour":8,"minute":0}"#),
                jan15
            )
            .as_deref(),
            Some("2026-01-31T08:00:00Z")
        );
        let feb1 = iso_to_epoch_s("2026-02-01T00:00:00Z").unwrap();
        assert_eq!(
            next_fire_iso(
                &trigger(r#"{"type":"monthly","day":31,"hour":8,"minute":0}"#),
                feb1
            )
            .as_deref(),
            Some("2026-02-28T08:00:00Z")
        );
        // Yearly Feb 29 -> Feb 28 in non-leap 2026.
        assert_eq!(
            next_fire_iso(
                &trigger(r#"{"type":"yearly","month":2,"day":29,"hour":8,"minute":0}"#),
                iso_to_epoch_s("2026-01-01T00:00:00Z").unwrap()
            )
            .as_deref(),
            Some("2026-02-28T08:00:00Z")
        );
        // Immediate fires at `from`.
        assert_eq!(
            next_fire_iso(&Trigger::Immediate, from).as_deref(),
            Some("2026-01-01T10:00:00Z")
        );
        // Legacy bare {seconds} shape.
        assert_eq!(
            next_fire_iso(&trigger(r#"{"seconds": 60}"#), from).as_deref(),
            Some("2026-01-01T10:01:00Z")
        );
    }

    #[test]
    fn trigger_validation_errors() {
        for bad in [
            r#"{"type":"timeInterval","seconds":0}"#,
            r#"{"type":"weekly","weekday":8,"hour":1}"#,
            r#"{"type":"daily","hour":24}"#,
            r#"{"type":"monthly","day":32,"hour":1}"#,
            r#"{"type":"yearly","month":13,"day":1,"hour":1}"#,
            r#"{"type":"nope"}"#,
        ] {
            let value: Value = serde_json::from_str(bad).unwrap();
            assert!(
                matches!(parse_trigger(&value), Err(Error::InvalidTrigger(_))),
                "expected InvalidTrigger for {bad}"
            );
        }
        let bad_date: Value =
            serde_json::from_str(r#"{"type":"date","date":"2026-13-40T00:00:00Z"}"#).unwrap();
        assert!(matches!(
            parse_trigger(&bad_date),
            Err(Error::InvalidDate(_))
        ));
    }

    #[test]
    fn scheduler_registry_and_badge() {
        let mut scheduler = Scheduler::new();
        let id = scheduler
            .schedule(
                r#"{"content": {"title": "Hi", "body": "There"}, "trigger": {"type": "timeInterval", "seconds": 60}}"#,
                "2026-01-01T10:00:00Z",
            )
            .unwrap();
        assert_eq!(id, "notif-1");
        let id2 = scheduler
            .schedule(
                r#"{"content": {"title": "Later"}, "trigger": {"type": "date", "date": "2020-01-01T00:00:00Z"}}"#,
                "2026-01-01T10:00:00Z",
            )
            .unwrap();
        assert_eq!(id2, "notif-2");
        assert_eq!(scheduler.scheduled().len(), 2);
        assert_eq!(
            scheduler.scheduled()[0].next_fire_iso.as_deref(),
            Some("2026-01-01T10:01:00Z")
        );
        assert_eq!(scheduler.scheduled()[1].next_fire_iso, None);

        scheduler.cancel(&id);
        assert_eq!(scheduler.scheduled().len(), 1);
        scheduler.cancel_all();
        assert!(scheduler.scheduled().is_empty());

        assert!(scheduler.set_badge_count(3.0));
        assert_eq!(scheduler.badge_count(), 3);
        assert!(!scheduler.set_badge_count(-1.0));
        assert_eq!(scheduler.badge_count(), 3);
        assert!(scheduler.set_badge_count(0.0));
        assert_eq!(scheduler.badge_count(), 0);
    }

    #[test]
    fn iso_parsing_rejects_garbage() {
        for bad in [
            "2026-01-01",
            "2026/01/01T00:00:00Z",
            "2026-01-01 10:00:00",
            "nope",
        ] {
            assert!(
                matches!(iso_to_epoch_s(bad), Err(Error::InvalidDate(_))),
                "{bad}"
            );
        }
        // Fractional seconds are accepted (truncated).
        assert_eq!(
            iso_to_epoch_s("2026-01-01T00:00:00.500Z").unwrap(),
            iso_to_epoch_s("2026-01-01T00:00:00Z").unwrap()
        );
    }
}
