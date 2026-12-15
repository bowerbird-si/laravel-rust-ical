# Troubleshooting

Diagnose and resolve common validation errors, filename rejections, timezone offsets, and calendar client display issues in `laravel-rust-ical`.

## Common failures

| Symptom | Cause | Fix |
| --- | --- | --- |
| `IcalError::InvalidEmail` | Email address is empty, lacks `@` or a valid domain, or contains whitespace, quotes, or control characters | Validate user input before passing it to `EmailAddress::new` and trim surrounding whitespace |
| `IcalError::InvalidUri` | URI lacks an RFC 3986 scheme (`scheme:...`) or contains whitespace, double quotes, angle brackets, or control characters | Percent-encode spaces and reserved characters before constructing `Uri::new` |
| `IcalError::InvalidGeographicPosition` | Latitude is outside `-90.0..=90.0`, longitude is outside `-180.0..=180.0`, or either value is `NaN`/infinite | Check coordinate bounds and `.is_finite()` before calling `GeographicPosition::new` |
| `IcalError::InvalidDate` or `IcalError::InvalidDateTime` | Calendar date does not exist (such as February 30) or time fields are out of range | Validate dates before calling `Date::new` or `DateTime::utc` / `DateTime::in_timezone` |
| `IcalError::InvalidDuration` | Malformed ISO-8601 duration string, or a duration with hours/minutes/seconds passed to `Date::add_duration` | Use ISO-8601 strings such as `P1D` or `-PT15M`, and pass day-only durations to `Date::add_duration` |
| `IcalError::InvalidTimeZone` | Unknown IANA timezone identifier or `end < begin` in `TimeZone::from_iana` | Pass a canonical IANA identifier such as `Europe/Berlin` and ensure `end` is at or after `begin` |
| `IcalError::InvalidRecurrenceRule` | Both `with_count` and `with_until*` were set on `RecurrenceRule`, or an interval/day/month value was zero or out of range | Set at most one of `with_count` or `with_until*` and use positive intervals (`>= 1`) |
| `IcalError::InvalidComponentName`, `InvalidPropertyName`, `InvalidParameterName` | Name is empty or contains characters outside ASCII letters, digits, and `-` | Use standard RFC 5545 tokens or `X-` names containing only `[A-Za-z0-9-]` |
| `IcalError::InvalidContentLine` | Raw `ContentLine::new` or `Value::Raw` contained `\r`, `\n`, or another ASCII control character | Use `Value::text(...)` for free text so newlines are escaped to `\n`, or strip control characters first |
| `AdapterError::InvalidFilename` | Filename passed to download or mail helpers is blank or contains `/`, `\`, `"`, `;`, or control characters | Pass a bare basename such as `invite.ics` rather than a full path |

## FAQ

### Why do my snapshot tests fail on `UID` and `DTSTAMP`?

`Event::new()` generates a fresh random `UID` and stamps `DTSTAMP` with the current UTC time. In tests, pin both with `.with_unique_identifier(UniqueIdentifier::new("..."))` and `.touch(Timestamp::from_utc(...)?)`.

### Why does a calendar client ignore my email invite's Accept/Decline buttons?

Calendar clients require both a `METHOD:REQUEST` property inside `VCALENDAR` and a matching `text/calendar; charset=utf-8; method=REQUEST` MIME header on the attachment. Set `Calendar::add_custom_property(Property::new("METHOD", Value::Text("REQUEST".into()), Vec::new())?)` and use `to_mail_attachment_with_method("invite.ics", IcalMethod::Request)`.

### Why are my long lines wrapped with a leading space?

RFC 5545 section 3.1 limits physical lines to 75 octets. `ContentLine::render` folds lines at 75 UTF-8 bytes using `\r\n ` without splitting multi-byte UTF-8 characters. Compliant clients unfold `\r\n ` automatically before parsing values.

### Why did `DTSTART` render with `Z` instead of `TZID=UTC`?

RFC 5545 section 3.2.19 forbids applying `TZID` to UTC date-times. Both `DateTime::utc(...)` and `DateTime::in_timezone(..., "UTC")` render as `YYYYMMDDTHHMMSSZ` without a `TZID` parameter.
