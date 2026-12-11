//! `strata-m-image-manipulator` — the portable core for the
//! `image-manipulator` module.
//!
//! The core owns availability rules and parsing/validation of the
//! actions + save-options JSON. Native shims execute the validated
//! [`Plan`] with platform imaging APIs.
//!
//! The module spec (`spec/image-manipulator.spec.ts`) maps:
//! - `isAvailableAsync(uri)` → [`is_available`] (the shim supplies
//!   whether the backing file exists),
//! - `manipulateAsync(uri, actions, saveOptions)` → [`plan`].
//!
//! Actions accept both the string shorthand the legacy playground sends
//! (`["resize", "rotate"]`) and Expo-style objects
//! (`[{"resize": {"width": 100}}, {"rotate": 90}, ...]`). Unknown actions
//! are preserved, not rejected, so newer JS callers degrade gracefully.
//!
//! No panics: every failure is a typed [`Error`].

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use serde_json::Value;

/// One parsed manipulation action.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// `{"resize": {"width": w, "height": h}}`; either side may be omitted.
    Resize {
        width: Option<u64>,
        height: Option<u64>,
    },
    /// `{"rotate": degrees}`.
    Rotate { degrees: f64 },
    /// `{"flip": {"horizontal": true}}`.
    FlipHorizontal,
    /// `{"flip": {"vertical": true}}`.
    FlipVertical,
    /// `{"crop": {"width": w, "height": h, "originX": x, "originY": y}}`.
    Crop {
        width: u64,
        height: u64,
        origin_x: u64,
        origin_y: u64,
    },
    /// Anything unrecognized, kept verbatim for forward compatibility.
    Unknown(String),
}

/// Parsed save options.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveOptions {
    /// JPEG/WebP quality in `0.0..=1.0`, when given.
    pub compress: Option<f64>,
    /// Normalized output format (`jpeg`, `png`, or `webp`), when given.
    pub format: Option<String>,
}

/// A validated manipulation plan for one source URI.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Source URI the plan applies to.
    pub uri: String,
    /// Whether the URI is available (non-empty and backing file exists).
    pub available: bool,
    /// Ordered actions to execute.
    pub actions: Vec<Action>,
    /// Validated save options.
    pub save_options: SaveOptions,
}

/// Typed failures. Never panics.
#[derive(Debug)]
pub enum Error {
    /// The source URI was empty.
    EmptyUri,
    /// Input was not valid JSON.
    InvalidJson(String),
    /// The actions payload was not an array of actions.
    InvalidActions(String),
    /// The save-options payload was malformed or out of range.
    InvalidSaveOptions(String),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EmptyUri => f.write_str("image-manipulator: uri is required"),
            Self::InvalidJson(message) => write!(f, "image-manipulator: invalid JSON: {message}"),
            Self::InvalidActions(message) => {
                write!(f, "image-manipulator: invalid actions: {message}")
            }
            Self::InvalidSaveOptions(message) => {
                write!(f, "image-manipulator: invalid save options: {message}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Availability rule: a non-empty URI whose backing file exists.
#[must_use]
pub fn is_available(uri: &str, exists: bool) -> bool {
    !uri.is_empty() && exists
}

/// Parse the actions JSON argument into ordered [`Action`]s.
///
/// # Errors
/// [`Error::InvalidJson`] for malformed JSON, [`Error::InvalidActions`]
/// for non-array payloads or malformed known actions.
pub fn parse_actions(json: &str) -> Result<Vec<Action>, Error> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| Error::InvalidJson(error.to_string()))?;
    let items = value
        .as_array()
        .ok_or_else(|| Error::InvalidActions("expected a JSON array".to_string()))?;
    let mut actions = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Value::String(name) => actions.push(string_action(name)),
            Value::Object(map) => {
                for (key, payload) in map {
                    actions.push(object_action(key, payload)?);
                }
            }
            other => {
                return Err(Error::InvalidActions(format!(
                    "action must be a string or object, got {other}"
                )));
            }
        }
    }
    Ok(actions)
}

/// Parse the save-options JSON argument.
///
/// # Errors
/// [`Error::InvalidJson`] for malformed JSON,
/// [`Error::InvalidSaveOptions`] for non-object payloads, out-of-range
/// `compress`, or unsupported `format`.
pub fn parse_save_options(json: &str) -> Result<SaveOptions, Error> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| Error::InvalidJson(error.to_string()))?;
    let object = value
        .as_object()
        .ok_or_else(|| Error::InvalidSaveOptions("expected a JSON object".to_string()))?;

    let compress = match object.get("compress") {
        None => None,
        Some(Value::Number(number)) => {
            let quality = number.as_f64().unwrap_or(f64::NAN);
            if !(0.0..=1.0).contains(&quality) {
                return Err(Error::InvalidSaveOptions(format!(
                    "compress must be within 0..=1, got {quality}"
                )));
            }
            Some(quality)
        }
        Some(other) => {
            return Err(Error::InvalidSaveOptions(format!(
                "compress must be a number, got {other}"
            )));
        }
    };

    let format = match object.get("format") {
        None => None,
        Some(Value::String(name)) => {
            let normalized = name.to_ascii_lowercase();
            let normalized = if normalized == "jpg" {
                "jpeg".to_string()
            } else {
                normalized
            };
            if !matches!(normalized.as_str(), "jpeg" | "png" | "webp") {
                return Err(Error::InvalidSaveOptions(format!(
                    "unsupported format: {name}"
                )));
            }
            Some(normalized)
        }
        Some(other) => {
            return Err(Error::InvalidSaveOptions(format!(
                "format must be a string, got {other}"
            )));
        }
    };

    Ok(SaveOptions { compress, format })
}

/// Build a validated [`Plan`] for `uri`. `exists` is whether the native
/// shim found the backing file.
///
/// # Errors
/// [`Error::EmptyUri`], or any parse error from [`parse_actions`] /
/// [`parse_save_options`].
pub fn plan(
    uri: &str,
    actions_json: &str,
    save_options_json: &str,
    exists: bool,
) -> Result<Plan, Error> {
    if uri.is_empty() {
        return Err(Error::EmptyUri);
    }
    Ok(Plan {
        uri: uri.to_string(),
        available: is_available(uri, exists),
        actions: parse_actions(actions_json)?,
        save_options: parse_save_options(save_options_json)?,
    })
}

fn string_action(name: &str) -> Action {
    match name {
        "resize" => Action::Resize {
            width: None,
            height: None,
        },
        "rotate" => Action::Rotate { degrees: 0.0 },
        "flipHorizontal" => Action::FlipHorizontal,
        "flipVertical" => Action::FlipVertical,
        other => Action::Unknown(other.to_string()),
    }
}

fn object_action(key: &str, payload: &Value) -> Result<Action, Error> {
    match key {
        "resize" => {
            let object = payload.as_object().ok_or_else(|| {
                Error::InvalidActions("resize payload must be an object".to_string())
            })?;
            Ok(Action::Resize {
                width: u64_field(object, "width"),
                height: u64_field(object, "height"),
            })
        }
        "rotate" => {
            let degrees = match payload {
                Value::Number(number) => number.as_f64().unwrap_or(0.0),
                Value::Object(object) => {
                    u64_field(object, "degrees").map_or(0.0, |degrees| degrees as f64)
                }
                other => {
                    return Err(Error::InvalidActions(format!(
                        "rotate payload must be a number, got {other}"
                    )));
                }
            };
            Ok(Action::Rotate { degrees })
        }
        "flip" => match payload {
            Value::Object(object) if object.get("horizontal").is_some() => {
                Ok(Action::FlipHorizontal)
            }
            Value::Object(object) if object.get("vertical").is_some() => Ok(Action::FlipVertical),
            Value::String(direction) if direction == "horizontal" => Ok(Action::FlipHorizontal),
            Value::String(direction) if direction == "vertical" => Ok(Action::FlipVertical),
            other => Err(Error::InvalidActions(format!(
                "flip payload must name horizontal or vertical, got {other}"
            ))),
        },
        "crop" => {
            let object = payload.as_object().ok_or_else(|| {
                Error::InvalidActions("crop payload must be an object".to_string())
            })?;
            let required = |field: &str| {
                u64_field(object, field)
                    .ok_or_else(|| Error::InvalidActions(format!("crop.{field} is required")))
            };
            Ok(Action::Crop {
                width: required("width")?,
                height: required("height")?,
                origin_x: u64_field(object, "originX").unwrap_or(0),
                origin_y: u64_field(object, "originY").unwrap_or(0),
            })
        }
        other => Ok(Action::Unknown(other.to_string())),
    }
}

fn u64_field(object: &serde_json::Map<String, Value>, field: &str) -> Option<u64> {
    object.get(field).and_then(Value::as_u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_matrix() {
        assert!(is_available("file:///a.png", true));
        assert!(!is_available("file:///a.png", false));
        assert!(!is_available("", true));
        assert!(!is_available("", false));
    }

    #[test]
    fn string_actions_parse() {
        let actions = parse_actions(r#"["resize", "rotate", "blur"]"#).unwrap();
        assert_eq!(
            actions,
            vec![
                Action::Resize {
                    width: None,
                    height: None
                },
                Action::Rotate { degrees: 0.0 },
                Action::Unknown("blur".to_string()),
            ]
        );
    }

    #[test]
    fn object_actions_parse() {
        let actions = parse_actions(
            r#"[{"resize": {"width": 100}}, {"rotate": 90}, {"flip": {"horizontal": true}}, {"crop": {"width": 10, "height": 20, "originX": 1, "originY": 2}}]"#,
        )
        .unwrap();
        assert_eq!(
            actions,
            vec![
                Action::Resize {
                    width: Some(100),
                    height: None
                },
                Action::Rotate { degrees: 90.0 },
                Action::FlipHorizontal,
                Action::Crop {
                    width: 10,
                    height: 20,
                    origin_x: 1,
                    origin_y: 2
                },
            ]
        );
    }

    #[test]
    fn malformed_actions_are_typed_errors() {
        assert!(matches!(
            parse_actions("not json"),
            Err(Error::InvalidJson(_))
        ));
        assert!(matches!(
            parse_actions(r#"{"resize": {}}"#),
            Err(Error::InvalidActions(_))
        ));
        assert!(matches!(
            parse_actions(r#"[{"crop": {"width": 1}}]"#),
            Err(Error::InvalidActions(_))
        ));
        assert!(matches!(
            parse_actions("[42]"),
            Err(Error::InvalidActions(_))
        ));
    }

    #[test]
    fn save_options_parse_and_validate() {
        let options = parse_save_options(r#"{"compress": 0.8, "format": "JPG"}"#).unwrap();
        assert_eq!(options.compress, Some(0.8));
        assert_eq!(options.format.as_deref(), Some("jpeg"));

        assert_eq!(
            parse_save_options("{}").unwrap(),
            SaveOptions {
                compress: None,
                format: None
            }
        );
        assert!(matches!(
            parse_save_options(r#"{"compress": 1.5}"#),
            Err(Error::InvalidSaveOptions(_))
        ));
        assert!(matches!(
            parse_save_options(r#"{"format": "gif"}"#),
            Err(Error::InvalidSaveOptions(_))
        ));
        assert!(matches!(
            parse_save_options("[1]"),
            Err(Error::InvalidSaveOptions(_))
        ));
    }

    #[test]
    fn plan_assembly() {
        let built = plan(
            "file:///sample.png",
            r#"["resize", "rotate"]"#,
            r#"{"compress": 0.8}"#,
            true,
        )
        .unwrap();
        assert!(built.available);
        assert_eq!(built.actions.len(), 2);
        assert_eq!(built.save_options.compress, Some(0.8));

        let missing = plan("file:///sample.png", "[]", "{}", false).unwrap();
        assert!(!missing.available);

        assert!(matches!(plan("", "[]", "{}", true), Err(Error::EmptyUri)));
    }
}
