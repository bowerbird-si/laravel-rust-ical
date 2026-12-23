# Cookbook

End-to-end recipes for serving calendar downloads, sending iTIP mail invites, generating recurring timezone feeds, streaming large calendars, and running outside Laravel.

## Recipe 1: Serve an `.ics` download route

**Goal:** Return an event as a browser download with `text/calendar; charset=utf-8` and a UTF-8-safe `Content-Disposition` header from a Laravel for Rust handler.

**Setup:** Depends on `laravel-rust-ical` and `laravel-rust` `0.5`.

```rust
use laravel::http::Response;
use laravel_rust_ical::{
    AdapterError, Calendar, CalendarResponse, DateTime, EmailAddress, Event, Location, Organizer,
    TimeSpan,
};

pub fn export_meeting_route(organizer_address: &str) -> Result<Response, AdapterError> {
    let organizer = Organizer::new(EmailAddress::new(organizer_address)?)
        .with_display_name("Jane Van Placeholder");
    let event = Event::new()?
        .with_summary("Product roadmap review")
        .with_description("Topics:\n1. Milestones\n2. Release timeline")
        .with_location(Location::new("Conference Room 3B"))
        .with_organizer(organizer)
        .with_occurrence(TimeSpan::new(
            DateTime::utc(2027, 4, 15, 13, 0, 0)?,
            DateTime::utc(2027, 4, 15, 14, 0, 0)?,
        ));
    let calendar = Calendar::with_events([event]).with_cal_name("Product Roadmap");

    Ok(CalendarResponse::download(&calendar, "roadmap-révision.ics")?.into_response())
}
```

**How it works and pitfalls:** Non-ASCII filenames automatically emit both an ASCII `filename="..."` fallback and an RFC 5987 `filename*=UTF-8''...` parameter. Filenames containing control characters, path separators, quotes, or semicolons return `AdapterError::InvalidFilename`.

## Recipe 2: Attach an iTIP `REQUEST` invite to a `Mailable`

**Goal:** Send an email with an `.ics` attachment that calendar clients recognize as an actionable invitation.

**Setup:** Depends on `laravel-rust-ical` and `laravel-rust` `0.5`.

```rust
use laravel::mail::Message;
use laravel_rust_ical::presentation::{Property, Value};
use laravel_rust_ical::{
    AdapterError, Attendee, Calendar, CalendarLaravelExt, DateTime, EmailAddress, Event,
    IcalMethod, Organizer, ParticipationStatus, RoleType, TimeSpan,
};

pub fn build_invite_mail(
    host_address: &str,
    guest_address: &str,
) -> Result<Message, AdapterError> {
    let organizer = Organizer::new(EmailAddress::new(host_address)?)
        .with_display_name("Jane Van Placeholder");
    let attendee = Attendee::new(EmailAddress::new(guest_address)?)
        .with_role(RoleType::RequiredParticipant)
        .with_participation_status(ParticipationStatus::NeedsAction)
        .with_response_needed(true)
        .with_display_name("Alice Example");

    let event = Event::new()?
        .with_summary("Onboarding walkthrough")
        .with_organizer(organizer)
        .add_attendee(attendee)
        .with_occurrence(TimeSpan::new(
            DateTime::utc(2027, 5, 4, 15, 0, 0)?,
            DateTime::utc(2027, 5, 4, 15, 45, 0)?,
        ));

    let calendar = Calendar::with_events([event])
        .add_custom_property(Property::new("METHOD", Value::Text("REQUEST".into()), Vec::new())?);
    let attachment = calendar.to_mail_attachment_with_method("invite.ics", IcalMethod::Request)?;

    Ok(Message::new()
        .subject("Invitation: Onboarding walkthrough")
        .text("Please accept or decline the attached calendar invitation.")
        .attach(attachment))
}
```

**How it works and pitfalls:** Set the `METHOD:REQUEST` property on the `Calendar` AND pass `IcalMethod::Request` to `to_mail_attachment_with_method`. Calendar clients require the MIME `method=REQUEST` parameter and the `VCALENDAR` `METHOD` property to match.

## Recipe 3: Build a recurring timezone-aware meeting

**Goal:** Schedule a weekly meeting anchored to `Europe/Berlin` with bundled `VTIMEZONE` transitions, `TRANSP:OPAQUE`, and a 10-minute reminder.

**Setup:** Works with either `laravel-rust-ical` or `laravel-rust-ical-core`.

```rust
use laravel_rust_ical_core::{
    Alarm, AlarmAction, AlarmTrigger, Calendar, DateTime, Duration, Event, IcalError,
    RecurrenceFrequency, RecurrenceRule, TimeSpan, TimeZone, Timestamp, Transparency, Weekday,
};

pub fn recurring_berlin_calendar() -> Result<String, IcalError> {
    let begin = Timestamp::from_local_in_timezone(2027, 1, 1, 0, 0, 0, "Europe/Berlin")?;
    let end = Timestamp::from_local_in_timezone(2028, 1, 1, 0, 0, 0, "Europe/Berlin")?;
    let berlin = TimeZone::from_iana("Europe/Berlin", begin, end)?;

    let rule = RecurrenceRule::new(RecurrenceFrequency::Weekly)
        .with_by_day([Weekday::Monday, Weekday::Wednesday])
        .with_count(10);

    let alarm = Alarm::new(
        AlarmAction::Display {
            description: "Engineering sync in 10 minutes".into(),
        },
        AlarmTrigger::Relative {
            duration: Duration::from_minutes(10).negated(),
            related_to_end: false,
        },
    );

    let event = Event::new()?
        .with_summary("Engineering sync")
        .with_occurrence(TimeSpan::new(
            DateTime::in_timezone(2027, 3, 1, 10, 0, 0, "Europe/Berlin")?,
            DateTime::in_timezone(2027, 3, 1, 10, 30, 0, "Europe/Berlin")?,
        ))
        .with_recurrence_rule(rule)
        .with_transparency(Transparency::Opaque)
        .add_alarm(alarm);

    Calendar::with_events([event]).add_time_zone(berlin).render()
}
```

**How it works and pitfalls:** Cover the full date span of the recurrence series in `TimeZone::from_iana` so both winter (`STANDARD`) and summer (`DAYLIGHT`) transitions are included in `VTIMEZONE`.

## Recipe 4: Stream a large event feed from an iterator

**Goal:** Render many events directly from an iterator without collecting them into `Calendar::with_events`.

**Setup:** Uses `CalendarFactory::render_calendar_from_events` from `laravel_rust_ical::presentation` (or `laravel_rust_ical_core::presentation`).

```rust
use laravel_rust_ical_core::presentation::CalendarFactory;
use laravel_rust_ical_core::{Calendar, Date, Event, IcalError, SingleDay, Timestamp, UniqueIdentifier};

pub fn render_event_stream(days: u8) -> Result<String, IcalError> {
    let template = Calendar::new()
        .with_product_identifier("-//example.org/feed//1.0/EN")
        .with_cal_name("Daily Releases");
    let stamp = Timestamp::from_utc(2027, 1, 1, 8, 0, 0)?;

    let events = (1..=days)
        .map(|day| {
            Ok(Event::with_identity(
                UniqueIdentifier::new(format!("release-{day}")),
                stamp,
            )
            .with_summary(format!("Release window {day}"))
            .with_occurrence(SingleDay::new(Date::new(2027, 1, day)?)))
        })
        .collect::<Result<Vec<_>, IcalError>>()?;

    CalendarFactory::render_calendar_from_events(&template, events)
}
```

**How it works and pitfalls:** `CalendarFactory::render_calendar_from_events` consumes any `IntoIterator<Item = Event>`, so you can pass a lazy iterator directly when dates are already validated.

## Recipe 5: Generate calendars in a CLI or worker without Laravel

**Goal:** Produce an `.ics` file in a standalone Rust binary without pulling in `laravel-rust`.

**Setup:** Depend only on `laravel-rust-ical-core`.

```rust
use laravel_rust_ical_core::{Calendar, Date, Event, IcalError, MultiDay};

pub fn render_conference_ics() -> Result<String, IcalError> {
    let event = Event::new()?
        .with_summary("Annual Systems Conference")
        .with_occurrence(MultiDay::new(
            Date::new(2027, 9, 14)?,
            Date::new(2027, 9, 16)?,
        ));
    Calendar::with_events([event]).render()
}
```

**How it works and pitfalls:** `MultiDay` automatically adds one day to `last_day` when serializing `DTEND;VALUE=DATE`, producing `DTSTART;VALUE=DATE:20270914` and `DTEND;VALUE=DATE:20270917`.
