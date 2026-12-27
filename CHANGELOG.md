# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-ical = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-ical = "0.4"
```

If you use only `laravel-rust-ical-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-ical = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-ical = "0.3"
```

If you use only `laravel-rust-ical-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-ical = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-ical = "0.2"
```

If you use only `laravel-rust-ical-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.0] - 2026-12-15

Requires `laravel-rust` 0.3 for `laravel-rust-ical` (`laravel-rust-ical-core` is framework-free).

### Added

- Framework-free `laravel-rust-ical-core` crate porting the `eluceo/ical` 2.18.0 RFC 5545 domain model (`Calendar`, `Event`, `TimeZone` with bundled IANA transitions, `Alarm`, `Attendee`, `Organizer`, `Location`, `GeographicPosition`, `Attachment`, `Category`, `EventStatus`, `MsBusyStatus`, `Date`, `DateTime`, `Timestamp`, `Duration`, `EmailAddress`, `Uri`) and presentation layer (`Component`, `Property`, `Parameter`, `ContentLine` 75-octet UTF-8 folding, value types, and factories).
- Typed RFC 5545 recurrence rule (`RecurrenceRule`), transparency (`Transparency`), custom property builders, email alarm recipient builders (`Alarm::add_attendee`), and streaming event rendering (`CalendarFactory::render_calendar_from_events`).
- Strict RFC 5545 serialization safeguards: text escaping and control-character stripping, parameter quoting for `:`, `;`, and `,`, quoted `Organizer` `DIR`/`SENT-BY` URIs, RFC 6068 `mailto:` encoding, `TZOFFSETFROM`-based `VTIMEZONE` onset times, `PT1H0M2S` duration formatting (matches [markuspoerschke/iCal#795](https://github.com/markuspoerschke/iCal/issues/795)), and `UNTIL`/`DTSTART` validation.
- `laravel-rust-ical` adapter crate for Laravel for Rust 0.3 providing `CalendarResponse` (`IntoResponse`), `ical_response`, `ical_download`, `ical_attachment`, `ical_attachment_with_method`, `CalendarLaravelExt`, `IcalMethod`, MIME/calendar `METHOD` conflict checks, and RFC 5987 UTF-8 filename encoding.
- 110 PHP 8.5 conformance fixtures (`eluceo/ical` 2.18.0), strict RFC 5545 ABNF parser test suite, user documentation, cookbook, and migration guide.
