# Calendars and events

Build RFC 5545 calendars, all-day and timed events, locations, organizers, attendees, attachments, recurrence rules, and custom properties with typed builders.

## Calendar metadata

`Calendar::new()` defaults `PRODID` to `-//eluceo/ical//2.0/EN`, `VERSION` to `2.0`, and `CALSCALE` to `GREGORIAN`. Optional calendar-level properties set client display metadata and refresh intervals:

```rust
use laravel_rust_ical::{Calendar, Duration, IcalError};

pub fn build_team_calendar() -> Result<Calendar, IcalError> {
    Ok(Calendar::new()
        .with_product_identifier("-//example.org/team//1.0/EN")
        .with_cal_name("Team Schedule")
        .with_cal_description("Shared engineering milestones")
        .with_published_ttl(Duration::from_hours(1)))
}
```

| Method | RFC / extension property | Default |
| --- | --- | --- |
| `with_product_identifier` | `PRODID` | `-//eluceo/ical//2.0/EN` |
| `with_cal_name` | `X-WR-CALNAME` | omitted |
| `with_cal_description` | `X-WR-CALDESC` | omitted |
| `with_published_ttl` | `X-PUBLISHED-TTL` | omitted |
| `add_event` / `with_events` | `VEVENT` components | empty |
| `add_time_zone` | `VTIMEZONE` components (emitted after events) | empty |
| `add_custom_property` | Extra property on `VCALENDAR` | empty |

## Event occurrences

Every `Event` accepts one of three `Occurrence` types:

- `SingleDay::new(Date)` emits `DTSTART;VALUE=DATE:YYYYMMDD`.
- `MultiDay::new(first, last)` emits `DTSTART;VALUE=DATE` and an exclusive `DTEND;VALUE=DATE` set to `last + 1 day`, following RFC 5545 section 3.6.1.
- `TimeSpan::new(begin, end)` emits `DTSTART` and `DTEND` as floating, UTC (`Z`), or `TZID`-qualified date-times.

```rust
use laravel_rust_ical::{Date, DateTime, Event, IcalError, MultiDay, SingleDay, TimeSpan};

pub fn occurrence_examples() -> Result<(Event, Event, Event), IcalError> {
    let holiday = Event::new()?
        .with_summary("Company holiday")
        .with_occurrence(SingleDay::new(Date::new(2027, 5, 1)?));

    let offsite = Event::new()?
        .with_summary("Annual offsite")
        .with_occurrence(MultiDay::new(
            Date::new(2027, 6, 10)?,
            Date::new(2027, 6, 12)?,
        ));

    let standup = Event::new()?
        .with_summary("Daily standup")
        .with_occurrence(TimeSpan::new(
            DateTime::in_timezone(2027, 6, 15, 9, 30, 0, "Europe/Berlin")?,
            DateTime::in_timezone(2027, 6, 15, 9, 45, 0, "Europe/Berlin")?,
        ));

    Ok((holiday, offsite, standup))
}
```

## Locations, organizers, and attendees

Attach structured location metadata with `Location` and `GeographicPosition`. When coordinates are present, the serializer emits `LOCATION`, `GEO`, and `X-APPLE-STRUCTURED-LOCATION` with `VALUE=URI`, `X-ADDRESS`, `X-APPLE-RADIUS=49`, and `X-TITLE`.

`Organizer` accepts an `EmailAddress` plus optional display name (`CN`), directory URI (`DIR`), and delegate email (`SENT-BY`). `Attendee` supports all RFC 5545 parameters (`CUTYPE`, `MEMBER`, `ROLE`, `PARTSTAT`, `RSVP`, `DELEGATED-TO`, `DELEGATED-FROM`, `SENT-BY`, `CN`, `DIR`, and `LANGUAGE`) emitted in deterministic order:

```rust
use laravel_rust_ical::{
    Attendee, CalendarUserType, EmailAddress, Event, GeographicPosition, IcalError, Location,
    Organizer, ParticipationStatus, RoleType,
};

pub fn build_attended_event(
    organizer_address: &str,
    attendee_address: &str,
) -> Result<Event, IcalError> {
    let location = Location::new("100 Main Plaza")
        .with_title("Example HQ")
        .with_geographic_position(GeographicPosition::new(52.520008, 13.404954)?);

    let organizer = Organizer::new(EmailAddress::new(organizer_address)?)
        .with_display_name("Jane Van Placeholder");

    let attendee = Attendee::new(EmailAddress::new(attendee_address)?)
        .with_calendar_user_type(CalendarUserType::Individual)
        .with_role(RoleType::RequiredParticipant)
        .with_participation_status(ParticipationStatus::NeedsAction)
        .with_response_needed(true)
        .with_display_name("Alice Example")
        .with_language("en-US");

    Ok(Event::new()?
        .with_summary("Design review")
        .with_location(location)
        .with_organizer(organizer)
        .add_attendee(attendee))
}
```

## Categories, status, transparency, attachments, and recurrence

- **Categories:** `add_category(Category::new("Engineering"))` renders a comma-separated `CATEGORIES` list.
- **Status:** `with_status(EventStatus::Confirmed)` renders `STATUS` (`CANCELLED`, `CONFIRMED`, `TENTATIVE`); `with_ms_busy_status(MsBusyStatus::Busy)` renders Outlook's `X-MICROSOFT-CDO-BUSYSTATUS` and `X-MICROSOFT-CDO-INTENDEDSTATUS`.
- **Transparency:** `with_transparency(Transparency::Transparent)` renders `TRANSP:TRANSPARENT` or `TRANSP:OPAQUE`.
- **Attachments:** `Attachment::from_uri(Uri)` emits `ATTACH`, and `Attachment::from_binary(BinaryContent)` emits Base64 with `ENCODING=BASE64;VALUE=BINARY` plus optional `FMTTYPE`.
- **Recurrence rules:** `RecurrenceRule::new(RecurrenceFrequency::Weekly)` supports `with_interval`, `with_count`, `with_until` / `with_until_date` / `with_until_local`, `with_by_day`, `with_by_month`, `with_by_month_day`, and `with_week_start`. Calling both `with_count` and `with_until*` returns `IcalError::InvalidRecurrenceRule` per RFC 5545 section 3.3.10. Match `UNTIL` to the occurrence start. Use `with_until_date` for all-day events, `with_until_local` for floating events, and `with_until` for UTC or `TZID` events.
- **Custom properties:** Use `add_custom_property(Property::new(...))` on `Event` or `Calendar`, or `Component::with_property(...)` on the presentation layer to add `METHOD`, `SEQUENCE`, or vendor `X-` properties.

## Streaming events

When generating large feeds from a database cursor or iterator, use `CalendarFactory::create_calendar_from_events` or `CalendarFactory::render_calendar_from_events` instead of storing every `Event` inside `Calendar`. This matches PHP's `EventsGenerator`.
