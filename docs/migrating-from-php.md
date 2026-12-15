# Migrating from PHP

Side-by-side examples, a full API mapping table, and every deliberate difference when moving from PHP's `eluceo/ical` 2.18.0 to `laravel-rust-ical`.

## Before and after

In PHP (`eluceo/ical`):

```php
$event = (new Event())
    ->setSummary('Project planning')
    ->setLocation(new Location('Conference Room 3B'))
    ->setOccurrence(new TimeSpan(
        new DateTime(new DateTimeImmutable('2027-01-26 09:00:00', new DateTimeZone('UTC')), true),
        new DateTime(new DateTimeImmutable('2027-01-26 10:00:00', new DateTimeZone('UTC')), true),
    ));

$calendar = new Calendar([$event]);
$ics = (string) (new CalendarFactory())->createCalendar($calendar);
```

In Rust (`laravel-rust-ical`):

```rust
use laravel_rust_ical::{Calendar, DateTime, Event, IcalError, Location, TimeSpan};

pub fn migrated_example() -> Result<String, IcalError> {
    let event = Event::new()?
        .with_summary("Project planning")
        .with_location(Location::new("Conference Room 3B"))
        .with_occurrence(TimeSpan::new(
            DateTime::utc(2027, 1, 26, 9, 0, 0)?,
            DateTime::utc(2027, 1, 26, 10, 0, 0)?,
        ));

    Calendar::with_events([event]).render()
}
```

## API mapping

| PHP (`eluceo/ical`) | Rust (`laravel-rust-ical` / `laravel-rust-ical-core`) |
| --- | --- |
| `new Calendar($events)` | `Calendar::with_events(events)` or `Calendar::new()` |
| `Calendar::setProductIdentifier($id)` | `Calendar::with_product_identifier(id)` |
| `Calendar::setCalName($name)` | `Calendar::with_cal_name(name)` |
| `Calendar::setCalDescription($desc)` | `Calendar::with_cal_description(desc)` |
| `Calendar::setPublishedTTL($interval)` | `Calendar::with_published_ttl(duration)` |
| `Calendar::setPublishedTTL(null)` | `Calendar::unset_published_ttl()` |
| `Calendar::addEvent($event)` | `Calendar::add_event(event)` |
| `Calendar::addTimeZone($tz)` | `Calendar::add_time_zone(tz)` |
| `new EventsGenerator($iter)` | `CalendarFactory::create_calendar_from_events(&cal, iter)` |
| `new Event($uid)` | `Event::new()?.with_unique_identifier(uid)` |
| `Event::touch($ts)` | `Event::touch(timestamp)` |
| `Event::setLastModified($ts)` | `Event::with_last_modified(timestamp)` |
| `Event::setLastModified(null)` | `Event::unset_last_modified()` |
| `Event::setSummary($s)` / `unsetSummary()` | `Event::with_summary(s)` / `Event::unset_summary()` |
| `Event::setDescription($d)` / `unsetDescription()` | `Event::with_description(d)` / `Event::unset_description()` |
| `Event::setHtmlDescription($h)` / `unsetHtmlDescription()` | `Event::with_html_description(h)` / `Event::unset_html_description()` |
| `Event::setUrl($uri)` / `unsetUrl()` | `Event::with_url(uri)` / `Event::unset_url()` |
| `Event::setOccurrence($occ)` | `Event::with_occurrence(occ)` (`SingleDay`, `MultiDay`, `TimeSpan`) |
| `Event::setLocation($loc)` | `Event::with_location(loc)` / `Event::unset_location()` |
| `Location::withGeographicPosition($geo)` | `Location::with_geographic_position(geo)` |
| `new Organizer($email, $cn, $dir, $sentBy)` | `Organizer::new(email).with_display_name(...).with_directory_entry(...).with_sent_by(...)` |
| `new Attendee($email)` + setters | `Attendee::new(email)` + fluent `with_*` / `add_*` builders |
| `Event::addCategory(new Category($c))` | `Event::add_category(Category::new(c))` |
| `Event::setStatus(EventStatus::CONFIRMED())` | `Event::with_status(EventStatus::Confirmed)` |
| `Event::setMsBusyStatus(MsBusyStatus::BUSY())` | `Event::with_ms_busy_status(MsBusyStatus::Busy)` |
| `new Attachment($uriOrBinary, $mime)` | `Attachment::from_uri(uri)` or `Attachment::from_binary(content)` + `.with_mime_type(mime)` |
| `new Alarm($action, $trigger)` | `Alarm::new(action, trigger)` + `.with_repeat(count, interval)` / `.without_repeat()` |
| `Date::add(new DateInterval("P1M"))` / `Date::add(new DateInterval("P1Y"))` | `Date::add_months(1)` / `Date::add_years(1)` |
| `TimeZone::createFromPhpDateTimeZone($tz, $b, $e)` | `TimeZone::from_iana(tzid, begin, end)` |
| `(new CalendarFactory())->createCalendar($cal)` | `CalendarFactory::create_calendar(&cal)` or `cal.render()` |
| `Component::withProperty($prop)` | `Component::with_property(prop)` |
| `new ContentLine($line)` | `ContentLine::new(line)` |
| `header('Content-Type: text/calendar...')` | `CalendarResponse::download(&cal, "cal.ics")` or `cal.to_download_response("cal.ics")` |

## Differences from PHP

1. **RFC 5545 text parameter quoting:** Text parameters strip ASCII control characters and double quotes (`"`). Values containing a colon (`:`), semicolon (`;`), or comma (`,`) are enclosed in double quotes per RFC 5545 section 3.1.
2. **Quoted organizer URI parameters:** `Organizer` `DIR` and `SENT-BY` URI parameters are enclosed in double quotes per RFC 5545 sections 3.2.6 and 3.2.18, matching `Attendee`.
3. **Attendee `RSVP` parameter:** `Attendee::with_response_needed(true)` emits `RSVP=TRUE`. Passing `false` or leaving it unset omits `RSVP` per RFC 5545 section 3.2.17.
4. **IANA transition onsets:** `TimeZone::from_iana` expresses each `DTSTART` in the local time given by `TZOFFSETFROM`. Subtracting that offset reconstructs the exact UTC onset. The end bound is exclusive for transitions. [RFC 5545 section 3.6.5](https://www.rfc-editor.org/rfc/rfc5545.html#section-3.6.5)
5. **Event URL encoding:** `Event::with_url` renders a URI value with commas and semicolons preserved verbatim. [RFC 5545 section 3.8.4.6](https://www.rfc-editor.org/rfc/rfc5545.html#section-3.8.4.6)
6. **Mailto addresses and URI validation:** `EmailAddress::to_uri` percent-encodes reserved characters in the address, including `%`, `?`, and `#`. `Uri::new` requires two ASCII hex digits after each percent sign and a nonempty host following `://`. [RFC 6068 section 2](https://www.rfc-editor.org/rfc/rfc6068.html#section-2)
7. **Duration formatting:** Durations with nonzero hours and seconds include a minutes field even when minutes are zero, as in `PT1H0M2S`. [RFC 5545 section 3.3.6](https://www.rfc-editor.org/rfc/rfc5545.html#section-3.3.6) · [Upstream issue #795](https://github.com/markuspoerschke/iCal/issues/795)

## Migration traps

- **Validation returns `Result`:** Constructors such as `EmailAddress::new`, `Uri::new`, `GeographicPosition::new`, `Date::new`, and `TimeZone::from_iana` return `Result<_, IcalError>` instead of throwing `InvalidArgumentException`.
- **Immutable value builders:** Fluent builders take `self` by value and return `Self`, so chain calls or rebind the returned value (`let event = event.with_summary("...");`).
- **Explicit timezone ranges:** `TimeZone::from_iana` always requires both `begin` and `end` `Timestamp` bounds (PHP deprecated omitting them in `eluceo/ical` 2.1.0).
- **Email alarm recipients:** Use `Alarm::add_attendee` to satisfy the RFC 5545 requirement for at least one recipient. An empty recipient list preserves the PHP `EmailAction` rendering.
- **Calendar date arithmetic:** Out-of-range days roll forward into the next month, following PHP. For example, February 29, 2024 plus one year yields March 1, 2025.
- **Scheduling methods:** `CalendarResponse::with_method` returns a `Result`. Both HTTP responses and mail attachments reject a MIME method that conflicts with the calendar's `METHOD` property.
