//! `strata-m-audio-recorder` — the portable core for the
//! `audio-recorder` module (new in M8; the recorder half of Expo's
//! expo-audio surface — playback already lives in `@strata/audio`).
//!
//! The core owns recording-options validation, the
//! idle/recording/paused/stopped session state machine (with paused
//! spans excluded from the elapsed duration), and metering level
//! conversion between linear amplitude and dBFS. Native shims drive
//! `AVAudioRecorder` / `MediaRecorder` and forward timestamps;
//! permission snapshots reuse `strata-m-contacts`.
//!
//! No panics: failures are typed [`Error`]s.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use serde_json::Value;

pub use strata_m_contacts::{PermissionSnapshot, PermissionStatus};

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// Input was not valid JSON.
    InvalidJson(String),
    /// Recording options were malformed or out of range.
    InvalidOptions(String),
    /// The operation is not valid in the current recorder state.
    InvalidState {
        operation: &'static str,
        state: &'static str,
    },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidJson(message) => {
                write!(f, "audio-recorder: invalid JSON: {message}")
            }
            Self::InvalidOptions(message) => {
                write!(f, "audio-recorder: invalid options: {message}")
            }
            Self::InvalidState { operation, state } => {
                write!(f, "audio-recorder: cannot {operation} while {state}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Validated recording options (Expo `AudioRecorderOptions` subset).
#[derive(Debug, Clone, PartialEq)]
pub struct RecordingOptions {
    /// Container extension without dot (`m4a`, `mp3`, `aac`, `wav`).
    pub extension: Option<String>,
    /// Sample rate in Hz (8,000..=192,000).
    pub sample_rate_hz: Option<u32>,
    /// Channel count (1 or 2).
    pub number_of_channels: Option<u32>,
    /// Bit rate in bits per second (> 0).
    pub bit_rate: Option<u32>,
}

/// Recorder lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    Recording,
    Paused,
    Stopped,
}

impl State {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Recording => "recording",
            Self::Paused => "paused",
            Self::Stopped => "stopped",
        }
    }
}

/// Final result of a stopped recording.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordingResult {
    pub uri: String,
    /// Elapsed recording duration in seconds (paused spans excluded).
    pub duration_s: f64,
}

/// Parse + validate recording options JSON (`{}` = all defaults).
///
/// # Errors
/// [`Error::InvalidJson`] or [`Error::InvalidOptions`].
pub fn parse_options(json: &str) -> Result<RecordingOptions, Error> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| Error::InvalidJson(error.to_string()))?;
    let object = value
        .as_object()
        .ok_or_else(|| Error::InvalidOptions("options must be a JSON object".to_string()))?;

    let extension = match object.get("extension") {
        None => None,
        Some(Value::String(text)) => {
            let normalized = text.trim().trim_start_matches('.').to_ascii_lowercase();
            if !matches!(normalized.as_str(), "m4a" | "mp3" | "aac" | "wav") {
                return Err(Error::InvalidOptions(format!(
                    "unsupported extension: {text}"
                )));
            }
            Some(normalized)
        }
        Some(other) => {
            return Err(Error::InvalidOptions(format!(
                "extension must be a string, got {other}"
            )));
        }
    };

    let sample_rate_hz = match object.get("sampleRate") {
        None => None,
        Some(Value::Number(number)) => {
            let rate = number.as_u64().ok_or_else(|| {
                Error::InvalidOptions("sampleRate must be a positive integer".to_string())
            })?;
            if !(8_000..=192_000).contains(&rate) {
                return Err(Error::InvalidOptions(format!(
                    "sampleRate out of range 8000..=192000: {rate}"
                )));
            }
            Some(rate as u32)
        }
        Some(other) => {
            return Err(Error::InvalidOptions(format!(
                "sampleRate must be a number, got {other}"
            )));
        }
    };

    let number_of_channels = match object.get("numberOfChannels") {
        None => None,
        Some(Value::Number(number)) => {
            let channels = number.as_u64().ok_or_else(|| {
                Error::InvalidOptions("numberOfChannels must be 1 or 2".to_string())
            })?;
            if !(1..=2).contains(&channels) {
                return Err(Error::InvalidOptions(format!(
                    "numberOfChannels must be 1 or 2: {channels}"
                )));
            }
            Some(channels as u32)
        }
        Some(other) => {
            return Err(Error::InvalidOptions(format!(
                "numberOfChannels must be a number, got {other}"
            )));
        }
    };

    let bit_rate = match object.get("bitRate") {
        None => None,
        Some(Value::Number(number)) => {
            let rate = number.as_u64().filter(|rate| *rate > 0).ok_or_else(|| {
                Error::InvalidOptions("bitRate must be a positive integer".to_string())
            })?;
            Some(rate as u32)
        }
        Some(other) => {
            return Err(Error::InvalidOptions(format!(
                "bitRate must be a number, got {other}"
            )));
        }
    };

    Ok(RecordingOptions {
        extension,
        sample_rate_hz,
        number_of_channels,
        bit_rate,
    })
}

/// Convert a linear amplitude `0.0..=1.0` to dBFS (`20 * log10(x)`),
/// floored at `floor_db` for silence/non-finite input.
#[must_use]
pub fn linear_to_dbfs(linear: f64, floor_db: f64) -> f64 {
    if !linear.is_finite() || linear <= 0.0 {
        return floor_db;
    }
    (20.0 * linear.log10()).max(floor_db)
}

/// Convert dBFS back to linear amplitude (`10^(db/20)`), clamped to
/// `[0.0, 1.0]`; non-finite input maps to `0.0`.
#[must_use]
pub fn dbfs_to_linear(db: f64) -> f64 {
    if !db.is_finite() {
        return 0.0;
    }
    10.0_f64.powf(db / 20.0).clamp(0.0, 1.0)
}

/// One recording session (state machine + elapsed accounting).
#[derive(Debug, Clone)]
pub struct RecorderSession {
    state: State,
    options: Option<RecordingOptions>,
    segments: Vec<(f64, Option<f64>)>, // (start_s, end_s?)
}

impl Default for RecorderSession {
    fn default() -> Self {
        Self::new()
    }
}

impl RecorderSession {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: State::Idle,
            options: None,
            segments: Vec::new(),
        }
    }

    #[must_use]
    pub const fn state(&self) -> State {
        self.state
    }

    #[must_use]
    pub fn options(&self) -> Option<&RecordingOptions> {
        self.options.as_ref()
    }

    /// Elapsed recording seconds at `now_s` (paused spans excluded;
    /// an open segment counts up to `now_s`).
    #[must_use]
    pub fn elapsed_s(&self, now_s: f64) -> f64 {
        let now_s = sanitize(now_s);
        self.segments
            .iter()
            .map(|(start, end)| end.unwrap_or(now_s) - start)
            .fold(0.0, |total, span| total + span.max(0.0))
    }

    /// # Errors
    /// [`Error::InvalidState`] unless idle/stopped.
    pub fn start(&mut self, options: RecordingOptions, now_s: f64) -> Result<(), Error> {
        if !matches!(self.state, State::Idle | State::Stopped) {
            return Err(self.invalid("start"));
        }
        self.options = Some(options);
        self.segments.clear();
        self.segments.push((sanitize(now_s), None));
        self.state = State::Recording;
        Ok(())
    }

    /// # Errors
    /// [`Error::InvalidState`] unless recording.
    pub fn pause(&mut self, now_s: f64) -> Result<(), Error> {
        if self.state != State::Recording {
            return Err(self.invalid("pause"));
        }
        if let Some(segment) = self.segments.last_mut() {
            segment.1 = Some(sanitize(now_s));
        }
        self.state = State::Paused;
        Ok(())
    }

    /// # Errors
    /// [`Error::InvalidState`] unless paused.
    pub fn resume(&mut self, now_s: f64) -> Result<(), Error> {
        if self.state != State::Paused {
            return Err(self.invalid("resume"));
        }
        self.segments.push((sanitize(now_s), None));
        self.state = State::Recording;
        Ok(())
    }

    /// Stop and finalize with the recorded file `uri`.
    ///
    /// # Errors
    /// [`Error::InvalidState`] unless recording or paused.
    pub fn stop(&mut self, uri: &str, now_s: f64) -> Result<RecordingResult, Error> {
        if !matches!(self.state, State::Recording | State::Paused) {
            return Err(self.invalid("stop"));
        }
        let now_s = sanitize(now_s);
        if self.state == State::Recording {
            if let Some(segment) = self.segments.last_mut() {
                segment.1 = Some(now_s);
            }
        }
        self.state = State::Stopped;
        Ok(RecordingResult {
            uri: uri.to_string(),
            duration_s: self.elapsed_s(now_s),
        })
    }

    fn invalid(&self, operation: &'static str) -> Error {
        Error::InvalidState {
            operation,
            state: self.state.as_str(),
        }
    }
}

fn sanitize(value: f64) -> f64 {
    if value.is_finite() { value } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> RecordingOptions {
        parse_options(r#"{"extension": "m4a", "sampleRate": 44100, "numberOfChannels": 2}"#)
            .unwrap()
    }

    #[test]
    fn options_parse_and_validate() {
        let parsed = opts();
        assert_eq!(parsed.extension.as_deref(), Some("m4a"));
        assert_eq!(parsed.sample_rate_hz, Some(44100));
        assert_eq!(parsed.number_of_channels, Some(2));
        assert_eq!(parsed.bit_rate, None);

        assert_eq!(
            parse_options("{}").unwrap(),
            RecordingOptions {
                extension: None,
                sample_rate_hz: None,
                number_of_channels: None,
                bit_rate: None
            }
        );
        for bad in [
            r#"{"extension": "ogg"}"#,
            r#"{"sampleRate": 1000}"#,
            r#"{"sampleRate": 999999}"#,
            r#"{"numberOfChannels": 3}"#,
            r#"{"bitRate": 0}"#,
            r#"{"extension": 42}"#,
        ] {
            assert!(
                matches!(parse_options(bad), Err(Error::InvalidOptions(_))),
                "expected InvalidOptions for {bad}"
            );
        }
        assert!(matches!(
            parse_options("not json"),
            Err(Error::InvalidJson(_))
        ));
    }

    #[test]
    fn session_state_machine_and_elapsed() {
        let mut session = RecorderSession::new();
        assert_eq!(session.state(), State::Idle);
        assert!(matches!(
            session.pause(0.0),
            Err(Error::InvalidState { .. })
        ));

        session.start(opts(), 100.0).unwrap();
        assert_eq!(session.state(), State::Recording);
        assert!(matches!(
            session.resume(101.0),
            Err(Error::InvalidState { .. })
        ));

        session.pause(110.0).unwrap();
        assert_eq!(session.elapsed_s(120.0), 10.0);
        session.resume(130.0).unwrap();
        assert_eq!(session.elapsed_s(140.0), 20.0);

        let result = session.stop("file:///rec.m4a", 150.0).unwrap();
        assert_eq!(result.uri, "file:///rec.m4a");
        assert_eq!(result.duration_s, 30.0);
        assert_eq!(session.state(), State::Stopped);

        // Restart from stopped clears segments.
        session.start(opts(), 200.0).unwrap();
        assert_eq!(session.elapsed_s(205.0), 5.0);
    }

    #[test]
    fn stop_from_paused_keeps_duration() {
        let mut session = RecorderSession::new();
        session.start(opts(), 0.0).unwrap();
        session.pause(5.0).unwrap();
        let result = session.stop("file:///x.m4a", 99.0).unwrap();
        assert_eq!(result.duration_s, 5.0);
    }

    #[test]
    fn metering_conversion() {
        assert!((linear_to_dbfs(1.0, -160.0)).abs() < 1e-12);
        assert!((linear_to_dbfs(0.1, -160.0) + 20.0).abs() < 1e-9);
        assert_eq!(linear_to_dbfs(0.0, -160.0), -160.0);
        assert_eq!(linear_to_dbfs(f64::NAN, -160.0), -160.0);
        assert!((dbfs_to_linear(0.0) - 1.0).abs() < 1e-12);
        assert!((dbfs_to_linear(-20.0) - 0.1).abs() < 1e-9);
        assert_eq!(dbfs_to_linear(f64::INFINITY), 0.0);
        assert_eq!(dbfs_to_linear(40.0), 1.0);
        // Round-trip within the representable band.
        assert!((dbfs_to_linear(linear_to_dbfs(0.25, -160.0)) - 0.25).abs() < 1e-9);
    }

    #[test]
    fn permission_snapshot_reuse() {
        let snapshot = PermissionSnapshot::new(PermissionStatus::Granted);
        assert_eq!(snapshot.to_record(), ("granted", true));
    }
}
