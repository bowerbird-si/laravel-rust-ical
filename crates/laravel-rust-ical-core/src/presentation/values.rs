use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::{BinaryContent, Date, DateTime, Duration, GeographicPosition, IcalError, Timestamp, Uri};

/// The kinds of time accepted by PHP's `DateTimeValue` and `DateTimeFactory`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DateTimeValueKind {
    /// A wall-clock value (PHP `DateTime`).
    DateTime(DateTime),
    /// An instant rendered in UTC (PHP `Timestamp`).
    Timestamp(Timestamp),
}

impl From<DateTime> for DateTimeValueKind {
    fn from(value: DateTime) -> Self {
        Self::DateTime(value)
    }
}

impl From<Timestamp> for DateTimeValueKind {
    fn from(value: Timestamp) -> Self {
        Self::Timestamp(value)
    }
}

impl DateTimeValueKind {
    pub(crate) fn tzid(&self) -> Option<&str> {
        match self {
            Self::DateTime(value) if !value.is_utc() => value.time_zone_id(),
            _ => None,
        }
    }

    fn render(&self) -> String {
        let ((year, month, day, hour, minute, second), suffix) = match self {
            Self::DateTime(value) => (value.components(), if value.is_utc() { "Z" } else { "" }),
            Self::Timestamp(value) => (value.utc_components(), "Z"),
        };
        format!("{year:04}{month:02}{day:02}T{hour:02}{minute:02}{second:02}{suffix}")
    }
}

/// An offset from UTC (PHP `UtcOffsetValue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtcOffset(i32);

impl UtcOffset {
    /// Creates an offset from signed seconds (PHP `UtcOffsetValue::fromSeconds`).
    pub fn from_seconds(seconds: i32) -> Self {
        Self(seconds)
    }

    fn render(self) -> Result<String, IcalError> {
        let minutes = self.0.unsigned_abs() / 60;
        if minutes >= 24 * 60 {
            return Err(IcalError::InvalidTimeZone);
        }
        let sign = if self.0 < 0 && minutes != 0 { '-' } else { '+' };
        Ok(format!("{sign}{:02}{:02}", minutes / 60, minutes % 60))
    }
}

/// A property or parameter value (PHP `Value` and its subclasses).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// Escaped property text or quoted parameter text (PHP `TextValue`).
    Text(String),
    /// `TRUE` or `FALSE` (PHP `BooleanValue`).
    Boolean(bool),
    /// A decimal integer (PHP `IntegerValue`).
    Integer(i64),
    /// A normalized duration (PHP `DurationValue`).
    Duration(Duration),
    /// A day in `YYYYMMDD` form (PHP `DateValue`).
    Date(Date),
    /// A wall-clock date-time or UTC instant (PHP `DateTimeValue`).
    DateTime(DateTimeValueKind),
    /// Latitude and longitude separated by a semicolon (PHP `GeoValue`).
    Geo(GeographicPosition),
    /// Latitude and longitude in a `geo:` URI (PHP `AppleLocationGeoValue`).
    AppleLocationGeo(GeographicPosition),
    /// Base64-encoded bytes (PHP `BinaryValue`).
    Binary(BinaryContent),
    /// A comma-separated sequence of values (PHP `ListValue`).
    List(Vec<Value>),
    /// A URI (PHP `UriValue`).
    Uri(Uri),
    /// A URI enclosed in double quotes (PHP `QuotedUriValue`).
    QuotedUri(Uri),
    /// A UTC offset (PHP `UtcOffsetValue`).
    UtcOffset(UtcOffset),
    /// Literal property text. ASCII control characters are rejected.
    Raw(String),
}

impl Value {
    pub(super) fn validate(&self) -> Result<(), IcalError> {
        match self {
            Self::Raw(value) if value.bytes().any(|byte| byte.is_ascii_control()) => {
                Err(IcalError::InvalidContentLine)
            }
            Self::List(values) => values.iter().try_for_each(Self::validate),
            _ => Ok(()),
        }
    }

    /// Serializes the value in property context (PHP `Value::__toString`).
    pub fn render(&self) -> Result<String, IcalError> {
        Ok(match self {
            Self::Text(value) => escape_text(value),
            Self::Boolean(value) => if *value { "TRUE" } else { "FALSE" }.into(),
            Self::Integer(value) => value.to_string(),
            Self::Duration(value) => value.to_string(),
            Self::Date(value) => format!("{:04}{:02}{:02}", value.year(), value.month(), value.day()),
            Self::DateTime(value) => value.render(),
            Self::Geo(value) => format!("{:.6};{:.6}", value.latitude(), value.longitude()),
            Self::AppleLocationGeo(value) => format!("geo:{:.6},{:.6}", value.latitude(), value.longitude()),
            Self::Binary(value) => STANDARD.encode(value.as_bytes()),
            Self::List(values) => render_list(values, Self::render)?,
            Self::Uri(value) => value.as_str().into(),
            Self::QuotedUri(value) => format!("\"{}\"", value.as_str()),
            Self::UtcOffset(value) => value.render()?,
            Self::Raw(value) => {
                self.validate()?;
                value.clone()
            }
        })
    }

    pub(super) fn render_parameter(&self) -> Result<String, IcalError> {
        match self {
            Self::Text(text) => Ok(parameter_text(text)),
            Self::QuotedUri(_) => self.render(),
            Self::List(values) => render_list(values, Self::render_parameter),
            _ => Ok(parameter_text(&self.render()?)),
        }
    }
}

fn render_list(
    values: &[Value],
    render: fn(&Value) -> Result<String, IcalError>,
) -> Result<String, IcalError> {
    let mut result = String::new();
    for (index, value) in values.iter().enumerate() {
        if index != 0 {
            result.push(',');
        }
        result.push_str(&render(value)?);
    }
    Ok(result)
}

fn escape_text(value: &str) -> String {
    let mut escaped = value
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
        .replace("\\\\n", "\\n");
    escaped.retain(|ch| ch == '\n' || !ch.is_ascii_control());
    escaped
}

fn parameter_text(value: &str) -> String {
    let mut cleaned = value.to_owned();
    cleaned.retain(|ch| ch != '"' && !ch.is_ascii_control());
    if cleaned.contains([':', ';', ',']) {
        format!("\"{cleaned}\"")
    } else {
        cleaned
    }
}
