//! Rust port of eluceo/ical for Laravel for Rust.
//!
//! Use the domain and presentation types to build an iCalendar document, then pass it to the
//! HTTP or mail adapter.
//!
//! ```
//! use laravel_rust_ical::{Calendar, CalendarLaravelExt, Date, Event, SingleDay};
//!
//! let event = Event::new()?
//!     .with_summary("Planning meeting")
//!     .with_occurrence(SingleDay::new(Date::new(2026, 12, 15)?));
//! let calendar = Calendar::with_events([event]);
//! let response = calendar.to_download_response("planning.ics")?;
//! assert_eq!(response.headers()["content-type"], "text/calendar; charset=utf-8");
//! # Ok::<(), laravel_rust_ical::AdapterError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

use std::{borrow::Cow, fmt};

use laravel::{http::Response, mail::Attachment as MailAttachment};

pub mod http;
pub mod mail;

pub use http::{CalendarResponse, ical_download, ical_response};
pub use laravel_rust_ical_core as core;
pub use laravel_rust_ical_core::domain::*;
pub use laravel_rust_ical_core::{domain, presentation};
pub use mail::{
    ical_attachment, ical_attachment_with_method, ical_component_attachment,
    ical_component_attachment_with_method,
};

/// An error converting iCalendar data into a Laravel response or attachment.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AdapterError {
    /// An error from the iCalendar renderer, which follows PHP's `CalendarFactory` and `Component`.
    #[error(transparent)]
    Ical(#[from] IcalError),
    /// The supplied filename was blank or contained a disallowed character.
    #[error("invalid iCalendar filename {0:?}")]
    InvalidFilename(String),
    /// The rendered calendar and requested MIME scheduling methods differ.
    #[error("VCALENDAR METHOD {calendar:?} conflicts with MIME method {mime}")]
    ConflictingMethod {
        /// The value in the calendar body.
        calendar: String,
        /// The requested MIME method.
        mime: IcalMethod,
    },
}

/// An iTIP scheduling method for the `text/calendar` media type.
///
/// Set the calendar's matching `METHOD` property separately when using this MIME parameter.
///
/// ```
/// use laravel_rust_ical::IcalMethod;
///
/// assert_eq!(IcalMethod::DeclineCounter.as_str(), "DECLINECOUNTER");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IcalMethod {
    /// Publishes an event.
    Publish,
    /// Requests participation or updates an earlier request.
    Request,
    /// Replies to a request.
    Reply,
    /// Adds instances to an existing event.
    Add,
    /// Cancels an event or its instances.
    Cancel,
    /// Requests the current details of an event.
    Refresh,
    /// Proposes a change to an event.
    Counter,
    /// Declines a counterproposal.
    DeclineCounter,
}

impl IcalMethod {
    /// Returns the scheduling method as its uppercase iTIP token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Publish => "PUBLISH",
            Self::Request => "REQUEST",
            Self::Reply => "REPLY",
            Self::Add => "ADD",
            Self::Cancel => "CANCEL",
            Self::Refresh => "REFRESH",
            Self::Counter => "COUNTER",
            Self::DeclineCounter => "DECLINECOUNTER",
        }
    }
}

impl fmt::Display for IcalMethod {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Laravel HTTP and mail helpers on the Rust equivalent of PHP's `Calendar`.
///
/// ```
/// use laravel_rust_ical::{Calendar, CalendarLaravelExt};
///
/// let attachment = Calendar::new().to_mail_attachment("calendar.ics")?;
/// assert_eq!(attachment.file_name(), "calendar.ics");
/// # Ok::<(), laravel_rust_ical::AdapterError>(())
/// ```
pub trait CalendarLaravelExt {
    /// Renders the calendar into an inline HTTP response.
    fn to_inline_response(&self) -> Result<Response, AdapterError>;

    /// Renders the calendar into an HTTP download with a validated filename.
    fn to_download_response(&self, filename: impl Into<String>) -> Result<Response, AdapterError>;

    /// Renders the calendar into a mail attachment with a validated filename.
    fn to_mail_attachment(&self, filename: impl Into<String>) -> Result<MailAttachment, AdapterError>;

    /// Renders the calendar into a mail attachment with a MIME scheduling method.
    fn to_mail_attachment_with_method(
        &self,
        filename: impl Into<String>,
        method: IcalMethod,
    ) -> Result<MailAttachment, AdapterError>;
}

impl CalendarLaravelExt for Calendar {
    fn to_inline_response(&self) -> Result<Response, AdapterError> {
        ical_response(self)
    }

    fn to_download_response(&self, filename: impl Into<String>) -> Result<Response, AdapterError> {
        ical_download(self, filename)
    }

    fn to_mail_attachment(&self, filename: impl Into<String>) -> Result<MailAttachment, AdapterError> {
        ical_attachment(self, filename)
    }

    fn to_mail_attachment_with_method(
        &self,
        filename: impl Into<String>,
        method: IcalMethod,
    ) -> Result<MailAttachment, AdapterError> {
        ical_attachment_with_method(self, filename, method)
    }
}

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_ical::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

fn validate_filename(filename: String) -> Result<String, AdapterError> {
    if filename.trim().is_empty()
        || filename
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '/' | '\\' | '"' | ';'))
    {
        return Err(AdapterError::InvalidFilename(filename));
    }
    Ok(filename)
}

fn validate_method(body: &str, mime: IcalMethod) -> Result<(), AdapterError> {
    let mut calendar_depth = 0usize;
    let mut lines = body.lines().peekable();
    while let Some(line) = lines.next() {
        let mut line = Cow::Borrowed(line);
        while let Some(continuation) = lines.next_if(|next| next.starts_with([' ', '\t'])) {
            line.to_mut().push_str(&continuation[1..]);
        }
        let mut quoted = false;
        let Some((name, value)) = line.split_once(|ch| {
            if ch == '"' {
                quoted = !quoted;
            }
            ch == ':' && !quoted
        }) else {
            continue;
        };
        if name.eq_ignore_ascii_case("BEGIN") {
            if calendar_depth > 0 || value.eq_ignore_ascii_case("VCALENDAR") {
                calendar_depth += 1;
            }
        } else if name.eq_ignore_ascii_case("END") {
            calendar_depth = calendar_depth.saturating_sub(1);
        } else if calendar_depth == 1
            && name
                .split(';')
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case("METHOD"))
            && !value.eq_ignore_ascii_case(mime.as_str())
        {
            return Err(AdapterError::ConflictingMethod {
                calendar: value.into(),
                mime,
            });
        }
    }
    Ok(())
}

fn calendar_content_type(method: Option<IcalMethod>) -> String {
    const CONTENT_TYPE: &str = "text/calendar; charset=utf-8";
    match method {
        Some(method) => format!("{CONTENT_TYPE}; method={method}"),
        None => CONTENT_TYPE.into(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
