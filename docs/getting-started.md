# Getting started

Install `laravel-rust-ical`, generate your first RFC 5545 `.ics` calendar, and return it from a Laravel for Rust route or mail attachment in minutes.

## Prerequisites

- Rust 1.99 or newer (edition 2024)
- Laravel for Rust `0.3` (only when using the `laravel-rust-ical` adapter; `laravel-rust-ical-core` has no framework dependency)

## Installation

Add the adapter crate to your Laravel for Rust application:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-ical laravel-rust-ical
```

If you only need `.ics` generation in a CLI, background worker, or non-Laravel service, depend on the framework-free core crate instead:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-ical laravel-rust-ical-core
```

## Minimal example

Build an `Event`, place it in a `Calendar`, and call `render()` to produce CRLF-terminated, 75-octet-folded RFC 5545 output:

```rust
use laravel_rust_ical::{
    AdapterError, Calendar, CalendarLaravelExt, DateTime, EmailAddress, Event, Location, Organizer,
    TimeSpan,
};

pub fn build_planning_calendar(organizer_address: &str) -> Result<String, AdapterError> {
    let organizer = Organizer::new(EmailAddress::new(organizer_address)?)
        .with_display_name("Jane Van Placeholder");
    let meeting = Event::new()?
        .with_summary("Project planning")
        .with_location(Location::new("Conference Room 3B"))
        .with_organizer(organizer)
        .with_occurrence(TimeSpan::new(
            DateTime::utc(2027, 1, 26, 9, 0, 0)?,
            DateTime::utc(2027, 1, 26, 10, 0, 0)?,
        ));
    let calendar = Calendar::with_events([meeting]);

    let _response = calendar.to_download_response("project-planning.ics")?;
    let _attachment = calendar.to_mail_attachment("project-planning.ics")?;
    Ok(calendar.render()?)
}
```

## Returning a calendar from a Laravel route

`CalendarResponse` implements `laravel::http::IntoResponse`, so route handlers can return it directly or use the `CalendarLaravelExt` helper methods:

```rust
use laravel::http::Response;
use laravel_rust_ical::{AdapterError, Calendar, CalendarLaravelExt, Date, Event, SingleDay};

pub fn download_calendar() -> Result<Response, AdapterError> {
    let event = Event::new()?
        .with_summary("Quarterly release")
        .with_occurrence(SingleDay::new(Date::new(2027, 3, 15)?));
    Calendar::with_events([event]).to_download_response("quarterly-release.ics")
}
```

`to_download_response` sets `Content-Type: text/calendar; charset=utf-8` and `Content-Disposition: attachment; filename="quarterly-release.ics"`. Use `to_inline_response` for subscription feeds served with `Content-Disposition: inline`.

## Attaching a calendar to mail

Use `to_mail_attachment` or `to_mail_attachment_with_method` to attach an `.ics` file to a `laravel::mail::Message`:

```rust
use laravel::mail::Message;
use laravel_rust_ical::{AdapterError, Calendar, CalendarLaravelExt, IcalMethod};

pub fn build_invite_email(calendar: &Calendar) -> Result<Message, AdapterError> {
    let attachment = calendar.to_mail_attachment_with_method("invite.ics", IcalMethod::Request)?;
    Ok(Message::new()
        .subject("Project planning invite")
        .attach(attachment))
}
```

## Next

- Explore all domain builders in [Calendars and events](calendars-and-events.md).
- Learn how `VTIMEZONE` blocks and `VALARM` reminders work in [Timezones and alarms](timezones-and-alarms.md).
- Browse complete patterns in the [Cookbook](cookbook.md).
