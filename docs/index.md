# laravel-rust-ical

Rust port of [`eluceo/ical`](https://github.com/markuspoerschke/iCal): fluent RFC 5545 iCalendar generation for Laravel for Rust.

The package provides a framework-free domain and presentation crate (`laravel-rust-ical-core`) for building RFC 5545 `.ics` feeds, plus a Laravel for Rust adapter (`laravel-rust-ical`) with inline and download `text/calendar` HTTP responses and mail attachment helpers.

| If you want to… | Read |
| --- | --- |
| Install the crate and render your first calendar | [Getting started](getting-started.md) |
| Build calendars, events, attendees, attachments, and recurrence rules | [Calendars and events](calendars-and-events.md) |
| Configure timezones, daylight transitions, alarms, and deterministic tests | [Timezones and alarms](timezones-and-alarms.md) |
| Follow end-to-end recipes for routes, mail invites, streams, and CLIs | [Cookbook](cookbook.md) |
| Map `eluceo/ical` PHP calls and differences to Rust | [Migrating from PHP](migrating-from-php.md) |
| Diagnose validation errors, filename rejections, or client quirks | [Troubleshooting](troubleshooting.md) |
| Review escaping, parameter quoting, and header-safety guarantees | [Security](security.md) |

See the [README](../README.md#differences-from-php) for the summary of every deliberate difference from PHP.

Community package, not affiliated with Laravel.
