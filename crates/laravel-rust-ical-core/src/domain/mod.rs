//! Entities and value objects from PHP's `eluceo/ical` domain layer.

mod event;
mod recurrence;
mod time;
mod values;

pub use event::*;
pub use recurrence::*;
pub use time::*;
pub use values::*;

/// Errors from constructing and rendering iCalendar data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum IcalError {
    /// An email address failed validation (PHP `EmailAddress`).
    #[error("invalid email address")]
    InvalidEmail,
    /// A URI failed validation (PHP `Uri`).
    #[error("invalid URI")]
    InvalidUri,
    /// Latitude or longitude was outside its finite range (PHP `GeographicPosition`).
    #[error("invalid geographic position")]
    InvalidGeographicPosition,
    /// A calendar date was invalid or outside the supported years (PHP `Date`).
    #[error("invalid date")]
    InvalidDate,
    /// A local date-time or timestamp was invalid (PHP `DateTime` or `Timestamp`).
    #[error("invalid date-time")]
    InvalidDateTime,
    /// The duration was malformed or could not be applied (PHP `DateInterval`).
    #[error("invalid duration")]
    InvalidDuration,
    /// A timezone identifier or transition range was invalid (PHP `TimeZone`).
    #[error("invalid timezone")]
    InvalidTimeZone,
    /// A component name was invalid (PHP `Component`).
    #[error("invalid component name")]
    InvalidComponentName,
    /// A property name was invalid (PHP `Property`).
    #[error("invalid property name")]
    InvalidPropertyName,
    /// A parameter name was invalid (PHP `Parameter`).
    #[error("invalid parameter name")]
    InvalidParameterName,
    /// A literal value or content line contained disallowed characters (PHP `ContentLine`).
    #[error("invalid content line")]
    InvalidContentLine,
    /// A recurrence rule contained incompatible or out-of-range parts.
    #[error("invalid recurrence rule")]
    InvalidRecurrenceRule,
    /// The operating system could not supply randomness (PHP `UniqueIdentifier::createRandom`).
    #[error("could not generate a random identifier")]
    RandomGeneration,
}
