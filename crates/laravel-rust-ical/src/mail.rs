//! iCalendar attachments for Laravel mail.

use laravel::mail::Attachment;

use crate::{
    AdapterError, Calendar, IcalError, IcalMethod, calendar_content_type, presentation::Component,
    validate_filename,
};

/// Renders a calendar into a mail attachment (PHP `CalendarFactory::createCalendar`).
///
/// ```
/// use laravel::mail::Message;
/// use laravel_rust_ical::{Calendar, ical_attachment};
///
/// let message = Message::new()
///     .subject("Meeting calendar")
///     .attach(ical_attachment(&Calendar::new(), "meeting.ics")?);
/// # Ok::<(), laravel_rust_ical::AdapterError>(())
/// ```
pub fn ical_attachment(calendar: &Calendar, filename: impl Into<String>) -> Result<Attachment, AdapterError> {
    attachment(calendar.render(), filename.into(), None)
}

/// Renders a calendar into a mail attachment with the given MIME scheduling method.
///
/// Uses the equivalent of PHP's `CalendarFactory::createCalendar`. Set the calendar's corresponding
/// `METHOD` property separately.
pub fn ical_attachment_with_method(
    calendar: &Calendar,
    filename: impl Into<String>,
    method: IcalMethod,
) -> Result<Attachment, AdapterError> {
    attachment(calendar.render(), filename.into(), Some(method))
}

/// Renders a component into a mail attachment (PHP `Component::__toString`).
pub fn ical_component_attachment(
    component: &Component,
    filename: impl Into<String>,
) -> Result<Attachment, AdapterError> {
    attachment(component.render(), filename.into(), None)
}

/// Renders a component into an attachment with the given MIME scheduling method.
///
/// Uses the equivalent of PHP's `Component::__toString`. Set the component's corresponding
/// `METHOD` property separately when attaching a calendar.
pub fn ical_component_attachment_with_method(
    component: &Component,
    filename: impl Into<String>,
    method: IcalMethod,
) -> Result<Attachment, AdapterError> {
    attachment(component.render(), filename.into(), Some(method))
}

fn attachment(
    ics: Result<String, IcalError>,
    filename: String,
    method: Option<IcalMethod>,
) -> Result<Attachment, AdapterError> {
    let bytes = ics?.into_bytes();
    let filename = validate_filename(filename)?;
    Ok(Attachment::from_bytes(bytes, filename).content_type(calendar_content_type(method)))
}
