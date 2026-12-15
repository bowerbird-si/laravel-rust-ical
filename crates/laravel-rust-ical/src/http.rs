//! Inline iCalendar responses and downloads for Laravel handlers.

use laravel::http::{IntoResponse, Response};

use crate::{
    AdapterError, Calendar, IcalMethod, calendar_content_type, presentation::Component, validate_filename,
    validate_method,
};

/// An iCalendar response that a Laravel handler can return directly.
///
/// ```
/// use laravel::http::Response;
/// use laravel_rust_ical::{Calendar, CalendarResponse};
///
/// let calendar = Calendar::new();
/// let download = CalendarResponse::download(&calendar, "events.ics")?;
/// let response = Response::new(download);
/// assert_eq!(response.headers()["content-disposition"], "attachment; filename=\"events.ics\"");
/// # Ok::<(), laravel_rust_ical::AdapterError>(())
/// ```
#[derive(Debug)]
#[must_use]
pub struct CalendarResponse {
    body: String,
    attachment: bool,
    filename: Option<String>,
    method: Option<IcalMethod>,
}

impl CalendarResponse {
    /// Renders an inline response from a calendar (PHP `CalendarFactory::createCalendar`).
    pub fn inline(calendar: &Calendar) -> Result<Self, AdapterError> {
        Ok(Self::from_ics(calendar.render()?))
    }

    /// Renders a calendar as a download with the given filename (PHP `CalendarFactory::createCalendar`).
    pub fn download(calendar: &Calendar, filename: impl Into<String>) -> Result<Self, AdapterError> {
        Self::inline(calendar)?.into_download(filename)
    }

    /// Renders an inline response from a component (PHP `Component::__toString`).
    pub fn inline_component(component: &Component) -> Result<Self, AdapterError> {
        Ok(Self::from_ics(component.render()?))
    }

    /// Renders a component as a download with the given filename (PHP `Component::__toString`).
    pub fn download_component(
        component: &Component,
        filename: impl Into<String>,
    ) -> Result<Self, AdapterError> {
        Self::inline_component(component)?.into_download(filename)
    }

    /// Uses trusted, already-rendered iCalendar text as the body of an inline response.
    pub fn from_ics(ics: impl Into<String>) -> Self {
        Self {
            body: ics.into(),
            attachment: false,
            filename: None,
            method: None,
        }
    }

    /// Sets the filename while preserving the inline or attachment disposition.
    ///
    /// Rejects blank filenames, control characters, path separators, double quotes and semicolons.
    pub fn with_filename(mut self, filename: impl Into<String>) -> Result<Self, AdapterError> {
        self.filename = Some(validate_filename(filename.into())?);
        Ok(self)
    }

    /// Sets the scheduling method parameter on `Content-Type`, preserving the body.
    ///
    /// Returns [`AdapterError::ConflictingMethod`] if a `VCALENDAR` method disagrees.
    pub fn with_method(mut self, method: IcalMethod) -> Result<Self, AdapterError> {
        validate_method(&self.body, method)?;
        self.method = Some(method);
        Ok(self)
    }

    /// Returns the `Content-Type` header value.
    pub fn content_type(&self) -> String {
        calendar_content_type(self.method)
    }

    /// Returns the `Content-Disposition` header value, with RFC 5987 encoding for non-ASCII filenames.
    pub fn content_disposition(&self) -> String {
        let disposition = if self.attachment { "attachment" } else { "inline" };
        let Some(filename) = &self.filename else {
            return disposition.into();
        };

        if filename.is_ascii() {
            return format!("{disposition}; filename=\"{filename}\"");
        }

        let fallback: String = filename
            .chars()
            .map(|ch| if ch.is_ascii() { ch } else { '_' })
            .collect();
        let mut header = format!("{disposition}; filename=\"{fallback}\"; filename*=UTF-8''");
        encode_filename(filename, &mut header);
        header
    }

    /// Borrows the iCalendar response body.
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Converts the calendar into a Laravel HTTP response with status 200.
    pub fn into_response(self) -> Response {
        let content_type = self.content_type();
        let content_disposition = self.content_disposition();
        Response::new(self.body).with_headers([
            ("content-type", content_type),
            ("content-disposition", content_disposition),
        ])
    }

    fn into_download(mut self, filename: impl Into<String>) -> Result<Self, AdapterError> {
        self.attachment = true;
        self.with_filename(filename)
    }
}

impl IntoResponse for CalendarResponse {
    fn into_response(self) -> Response {
        CalendarResponse::into_response(self)
    }
}

/// Renders a calendar as an inline Laravel response (PHP `CalendarFactory::createCalendar`).
pub fn ical_response(calendar: &Calendar) -> Result<Response, AdapterError> {
    Ok(CalendarResponse::inline(calendar)?.into_response())
}

/// Renders a calendar as a Laravel download response (PHP `CalendarFactory::createCalendar`).
pub fn ical_download(calendar: &Calendar, filename: impl Into<String>) -> Result<Response, AdapterError> {
    Ok(CalendarResponse::download(calendar, filename)?.into_response())
}

fn encode_filename(filename: &str, header: &mut String) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for byte in filename.bytes() {
        // RFC 5987 section 3.2.1: only attr-char bytes appear unencoded.
        if byte.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&byte) {
            header.push(char::from(byte));
        } else {
            header.push('%');
            header.push(char::from(HEX[usize::from(byte >> 4)]));
            header.push(char::from(HEX[usize::from(byte & 0x0F)]));
        }
    }
}
