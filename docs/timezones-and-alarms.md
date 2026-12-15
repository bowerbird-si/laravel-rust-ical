# Timezones and alarms

Control floating, UTC, and `TZID`-qualified date-times, build `VTIMEZONE` daylight-saving transitions from the bundled IANA database, and attach `VALARM` reminders.

## Floating, UTC, and zoned date-times

RFC 5545 distinguishes three date-time forms. Choosing the right constructor ensures calendar clients interpret event times accurately:

| Constructor | Rendered property | When to use |
| --- | --- | --- |
| `DateTime::floating(y, m, d, h, min, s)` | `DTSTART:20270615T090000` | Local wall-clock time independent of timezone |
| `DateTime::utc(y, m, d, h, min, s)` | `DTSTART:20270615T090000Z` | Fixed instant in UTC (never carries `TZID`) |
| `DateTime::in_timezone(y, m, d, h, min, s, "Europe/Berlin")` | `DTSTART;TZID=Europe/Berlin:20270615T090000` | Local time anchored to a `VTIMEZONE` component |

`Timestamp` values (`DTSTAMP`, `LAST-MODIFIED`, and absolute alarm triggers) always serialize in UTC with a trailing `Z`. Use `Timestamp::from_local_in_timezone` to convert a local wall-clock time in an IANA timezone to a UTC `Timestamp`.

## Building `VTIMEZONE` definitions

When events use `DateTime::in_timezone`, include the matching `TimeZone` component on the `Calendar`. `TimeZone::from_iana` queries the bundled IANA timezone database (`jiff` with `tzdb-bundle-always`) so it works identically on hosts without `/usr/share/zoneinfo`:

```rust
use laravel_rust_ical::{Calendar, IcalError, TimeZone, Timestamp};

pub fn calendar_with_berlin_timezone() -> Result<Calendar, IcalError> {
    let begin = Timestamp::from_local_in_timezone(2027, 1, 1, 0, 0, 0, "Europe/Berlin")?;
    let end = Timestamp::from_local_in_timezone(2028, 1, 1, 0, 0, 0, "Europe/Berlin")?;
    let berlin = TimeZone::from_iana("Europe/Berlin", begin, end)?;

    Ok(Calendar::new().add_time_zone(berlin))
}
```

`TimeZone::from_iana` emits the initial state at `begin` and each `STANDARD` and `DAYLIGHT` transition inside `(begin, end)`. The initial state uses the offset active at `begin` for both offset fields. Each subsequent transition uses the previous offset (`TZOFFSETFROM`) to express its local `DTSTART`. For example, Berlin's spring 2020 observance starts at `20200329T020000` with `TZOFFSETFROM:+0100`, which reconstructs the onset at 01:00 UTC. This differs from the PHP fixture's post-transition wall time. [RFC 5545 section 3.6.5](https://www.rfc-editor.org/rfc/rfc5545.html#section-3.6.5)

You can also construct transitions manually with `TimeZone::new("Europe/Example").add_transition(TimeZoneTransition::new(...))`.

## Alarms (`VALARM`)

Attach one or more `Alarm` values to an `Event` with `add_alarm`. Each alarm combines an `AlarmAction` with an `AlarmTrigger`:

- **Actions:** `AlarmAction::Audio`, `AlarmAction::Display { description }`, and `AlarmAction::Email { summary, description }`.
- **Email recipients:** RFC 5545 section 3.6.6 requires at least one `ATTENDEE` on an `ACTION:EMAIL` alarm. Use `Alarm::add_attendee` to add a recipient or `Alarm::with_attendees` to replace the recipient list. Leaving the list empty retains the PHP `EmailAction` output.
- **Relative triggers:** `AlarmTrigger::Relative { duration, related_to_end: false }` fires relative to `DTSTART` (set `related_to_end: true` to emit `TRIGGER;RELATED=END:...`).
- **Absolute triggers:** `AlarmTrigger::Absolute(Timestamp)` emits `TRIGGER;VALUE=DATE-TIME:YYYYMMDDTHHMMSSZ`.
- **Repeats:** Chain `.with_repeat(count, interval)` to emit `REPEAT` and `DURATION` together, or `.without_repeat()` to clear them.

```rust
use laravel_rust_ical::{Alarm, AlarmAction, AlarmTrigger, Duration, Event, IcalError};

pub fn event_with_reminder() -> Result<Event, IcalError> {
    let alarm = Alarm::new(
        AlarmAction::Display {
            description: "Meeting starts in 15 minutes".into(),
        },
        AlarmTrigger::Relative {
            duration: Duration::from_minutes(15).negated(),
            related_to_end: false,
        },
    )
    .with_repeat(2, Duration::from_minutes(5));

    Ok(Event::new()?
        .with_summary("Weekly sync")
        .add_alarm(alarm))
}
```

## Deterministic tests

`Event::new()` generates a random 32-character lowercase hex `UID` from OS randomness and sets `DTSTAMP` to the current UTC instant. In tests that snapshot or compare `.ics` output, pin both values with `with_unique_identifier` and `touch`:

```rust
use laravel_rust_ical::{Event, IcalError, Timestamp, UniqueIdentifier};

pub fn deterministic_event() -> Result<Event, IcalError> {
    Ok(Event::new()?
        .with_unique_identifier(UniqueIdentifier::new("fixture-event-1"))
        .touch(Timestamp::from_utc(2027, 1, 10, 12, 0, 0)?)
        .with_summary("Deterministic snapshot"))
}
```
