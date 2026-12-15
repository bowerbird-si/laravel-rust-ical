//! Integration tests for the Laravel HTTP and mail adapters.

use laravel::{
    axum::body::to_bytes,
    http::{IntoResponse, Response, StatusCode},
    mail::{Attachment, Message},
};
use laravel_rust_ical::{
    AdapterError, Calendar, CalendarLaravelExt, CalendarResponse, Date, Event, IcalError, IcalMethod,
    RecurrenceFrequency, RecurrenceRule, SingleDay, Timestamp, UniqueIdentifier, ical_attachment,
    ical_attachment_with_method, ical_component_attachment, ical_component_attachment_with_method,
    ical_download, ical_response,
    presentation::{CalendarFactory, Property, Value},
};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const CONTENT_TYPE: &str = "text/calendar; charset=utf-8";
const REQUEST: &str = "text/calendar; charset=utf-8; method=REQUEST";
const ICS: &str = concat!(
    "BEGIN:VCALENDAR\r\n",
    "PRODID:-//eluceo/ical//2.0/EN\r\n",
    "VERSION:2.0\r\n",
    "CALSCALE:GREGORIAN\r\n",
    "BEGIN:VEVENT\r\n",
    "UID:planning-meeting\r\n",
    "DTSTAMP:20261215T000000Z\r\n",
    "SUMMARY:Café planning\r\n",
    "DTSTART;VALUE=DATE:20270126\r\n",
    "END:VEVENT\r\n",
    "END:VCALENDAR\r\n",
);

fn calendar() -> Result<Calendar, IcalError> {
    let event = Event::with_identity(
        UniqueIdentifier::new("planning-meeting"),
        Timestamp::from_utc(2026, 12, 15, 0, 0, 0)?,
    )
    .with_summary("Café planning")
    .with_occurrence(SingleDay::new(Date::new(2027, 1, 26)?));
    Ok(Calendar::with_events([event]))
}

async fn assert_response(response: Response, content_type: &str, disposition: &str) -> TestResult {
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], content_type);
    assert_eq!(response.headers()["content-disposition"], disposition);
    let bytes = to_bytes(response.into_http().into_body(), ICS.len()).await?;
    assert_eq!(bytes.as_ref(), ICS.as_bytes());
    Ok(())
}

#[tokio::test]
async fn calendar_response_returns_the_exact_ics_as_inline_or_download() -> TestResult {
    let calendar = calendar()?;
    let inline = CalendarResponse::inline(&calendar)?;
    assert_eq!(inline.body(), ICS);
    assert_eq!(inline.content_type(), CONTENT_TYPE);
    assert_eq!(inline.content_disposition(), "inline");

    assert_response(inline.into_response(), CONTENT_TYPE, "inline").await?;
    assert_response(ical_response(&calendar)?, CONTENT_TYPE, "inline").await?;

    let disposition = "attachment; filename=\"planning meeting.ics\"";
    let download = CalendarResponse::download(&calendar, "planning meeting.ics")?;
    assert_response(IntoResponse::into_response(download), CONTENT_TYPE, disposition).await?;
    assert_response(
        ical_download(&calendar, "planning meeting.ics")?,
        CONTENT_TYPE,
        disposition,
    )
    .await
}

#[tokio::test]
async fn responses_encode_utf8_filenames_and_support_mime_methods() -> TestResult {
    let filename = "Café 会議 *'%.ics";
    let parameters =
        "filename=\"Caf_ __ *'%.ics\"; filename*=UTF-8''Caf%C3%A9%20%E4%BC%9A%E8%AD%B0%20%2A%27%25.ics";
    let download = CalendarResponse::download(&calendar()?, filename)?.with_method(IcalMethod::Request)?;
    assert_response(
        download.into_response(),
        REQUEST,
        &format!("attachment; {parameters}"),
    )
    .await?;

    let inline = CalendarResponse::from_ics(ICS);
    assert_eq!(inline.content_disposition(), "inline");
    let inline = inline.with_filename(filename)?;
    assert_response(
        inline.into_response(),
        CONTENT_TYPE,
        &format!("inline; {parameters}"),
    )
    .await
}

#[test]
fn mime_method_must_match_the_calendar_method() -> TestResult {
    let calendar =
        calendar()?.add_custom_property(Property::new("METHOD", Value::Text("REQUEST".into()), vec![])?);
    let response = CalendarResponse::inline(&calendar)?.with_method(IcalMethod::Request)?;
    assert_eq!(response.content_type(), REQUEST);
    assert_eq!(response.body(), calendar.render()?);

    let attachment = ical_attachment_with_method(&calendar, "invite.ics", IcalMethod::Request)?;
    assert_eq!(attachment.mime_type(), REQUEST);
    let component = CalendarFactory::create_calendar(&calendar)?;
    for error in [
        CalendarResponse::inline(&calendar)?
            .with_method(IcalMethod::Cancel)
            .err(),
        ical_attachment_with_method(&calendar, "invite.ics", IcalMethod::Cancel).err(),
        ical_component_attachment_with_method(&component, "invite.ics", IcalMethod::Cancel).err(),
    ] {
        assert!(matches!(
            error,
            Some(AdapterError::ConflictingMethod { calendar, mime: IcalMethod::Cancel })
                if calendar == "REQUEST"
        ));
    }
    let folded = concat!(
        "begin:vcalendar\r\n",
        "method;X-NOTE=\"a:b\":re\r\n quest\r\n",
        "BEGIN:VEVENT\r\nMETHOD:CANCEL\r\nEND:VEVENT\r\n",
        "end:vcalendar\r\n",
    );
    let response = CalendarResponse::from_ics(folded).with_method(IcalMethod::Request)?;
    assert_eq!(response.body(), folded);
    assert_eq!(response.content_type(), REQUEST);
    assert!(matches!(
        CalendarResponse::from_ics(folded).with_method(IcalMethod::Cancel),
        Err(AdapterError::ConflictingMethod { calendar, mime: IcalMethod::Cancel })
            if calendar == "request"
    ));
    Ok(())
}

#[tokio::test]
async fn component_responses_use_the_same_headers_and_body() -> TestResult {
    let component = CalendarFactory::create_calendar(&calendar()?)?;
    assert_response(
        CalendarResponse::inline_component(&component)?.into_response(),
        CONTENT_TYPE,
        "inline",
    )
    .await?;
    let renamed =
        CalendarResponse::download_component(&component, "calendar.ics")?.with_filename("planning.ics")?;
    assert_response(
        renamed.into_response(),
        CONTENT_TYPE,
        "attachment; filename=\"planning.ics\"",
    )
    .await
}

#[test]
fn http_and_mail_reject_invalid_filenames() -> TestResult {
    let calendar = calendar()?;
    let component = CalendarFactory::create_calendar(&calendar)?;
    for invalid in [
        "cal.ics\r\nX-Evil: 1",
        "a\0b.ics",
        "a\tb.ics",
        "a\x7fb.ics",
        "a\u{85}b.ics",
        "../cal.ics",
        "dir\\cal.ics",
        "a\"b.ics",
        "a;b.ics",
        "",
        "   ",
        "\u{2003}",
    ] {
        assert_invalid_filename(CalendarResponse::download(&calendar, invalid), invalid);
        assert_invalid_filename(CalendarResponse::download_component(&component, invalid), invalid);
        assert_invalid_filename(CalendarResponse::from_ics(ICS).with_filename(invalid), invalid);
        assert_invalid_filename(ical_attachment(&calendar, invalid), invalid);
        assert_invalid_filename(
            ical_attachment_with_method(&calendar, invalid, IcalMethod::Request),
            invalid,
        );
        assert_invalid_filename(ical_component_attachment(&component, invalid), invalid);
        assert_invalid_filename(
            ical_component_attachment_with_method(&component, invalid, IcalMethod::Request),
            invalid,
        );
    }
    Ok(())
}

fn assert_invalid_filename<T>(result: Result<T, AdapterError>, invalid: &str) {
    assert!(
        matches!(result, Err(AdapterError::InvalidFilename(filename)) if filename == invalid),
        "expected the filename {invalid:?} to be rejected"
    );
}

#[tokio::test]
async fn calendar_and_component_attachments_preserve_filename_mime_type_and_bytes() -> TestResult {
    let calendar = calendar()?;
    let component = CalendarFactory::create_calendar(&calendar)?;
    let filename = "Café planning.ics";
    let plain = ical_attachment(&calendar, filename)?;
    assert_attachment(&plain, filename, CONTENT_TYPE).await?;

    let request = ical_attachment_with_method(&calendar, filename, IcalMethod::Request)?;
    assert_attachment(&request, filename, REQUEST).await?;

    let plain_component = ical_component_attachment(&component, filename)?;
    assert_attachment(&plain_component, filename, CONTENT_TYPE).await?;

    let request_component = ical_component_attachment_with_method(&component, filename, IcalMethod::Request)?;
    assert_attachment(&request_component, filename, REQUEST).await?;

    let _message = Message::new()
        .subject("Planning meeting")
        .attach(plain)
        .attach(request)
        .attach(plain_component)
        .attach(request_component);
    Ok(())
}

async fn assert_attachment(attachment: &Attachment, filename: &str, content_type: &str) -> TestResult {
    assert_eq!(attachment.file_name(), filename);
    assert_eq!(attachment.mime_type(), content_type);
    let bytes = attachment.bytes().await.map_err(|error| error.to_string())?;
    assert_eq!(bytes.as_ref(), ICS.as_bytes());
    Ok(())
}

#[tokio::test]
async fn extension_trait_builds_responses_and_attachments() -> TestResult {
    let calendar = calendar()?;
    let filename = "planning.ics";
    assert_response(calendar.to_inline_response()?, CONTENT_TYPE, "inline").await?;
    assert_response(
        calendar.to_download_response(filename)?,
        CONTENT_TYPE,
        "attachment; filename=\"planning.ics\"",
    )
    .await?;
    assert_attachment(&calendar.to_mail_attachment(filename)?, filename, CONTENT_TYPE).await?;
    assert_attachment(
        &calendar.to_mail_attachment_with_method(filename, IcalMethod::Request)?,
        filename,
        REQUEST,
    )
    .await
}

#[test]
fn adapters_propagate_rendering_errors() -> TestResult {
    let event = Event::with_identity(
        UniqueIdentifier::new("invalid-recurrence"),
        Timestamp::from_unix_seconds(0)?,
    )
    .with_recurrence_rule(RecurrenceRule::new(RecurrenceFrequency::Weekly).with_interval(0));
    let calendar = Calendar::with_events([event]);
    assert!(matches!(
        CalendarResponse::inline(&calendar),
        Err(AdapterError::Ical(IcalError::InvalidRecurrenceRule))
    ));
    assert!(matches!(
        ical_attachment(&calendar, "calendar.ics"),
        Err(AdapterError::Ical(IcalError::InvalidRecurrenceRule))
    ));
    Ok(())
}

#[test]
fn scheduling_methods_use_their_ical_tokens() {
    for (method, token) in [
        (IcalMethod::Publish, "PUBLISH"),
        (IcalMethod::Request, "REQUEST"),
        (IcalMethod::Reply, "REPLY"),
        (IcalMethod::Add, "ADD"),
        (IcalMethod::Cancel, "CANCEL"),
        (IcalMethod::Refresh, "REFRESH"),
        (IcalMethod::Counter, "COUNTER"),
        (IcalMethod::DeclineCounter, "DECLINECOUNTER"),
    ] {
        assert_eq!(method.as_str(), token);
        assert_eq!(method.to_string(), token);
    }
}
