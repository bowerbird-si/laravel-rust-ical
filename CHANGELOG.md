# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

### Added

- The package scaffold.
- Email alarm recipient builders that emit `ATTENDEE` properties. Empty recipient lists retain the PHP rendering.
- Builders to clear `X-PUBLISHED-TTL` and `LAST-MODIFIED`, plus PHP-compatible month and year arithmetic on `Date`.
- A PHP fixture covering the order of two stored calendar events.

### Fixed

- IANA timezone transitions use `TZOFFSETFROM` to express their exact onset and exclude transitions at the end bound.
- Event URLs preserve URI punctuation, email addresses encode reserved `mailto:` characters, and URI validation rejects malformed percent escapes and empty authority hosts.
- Event rendering validates recurrence `UNTIL` against the type of `DTSTART`. Durations include `0M` between nonzero hours and seconds. [Upstream issue #795](https://github.com/markuspoerschke/iCal/issues/795)
- HTTP responses and mail attachments reject conflicts between the requested MIME method and the calendar's `METHOD` property.
- The security guide describes the trusted-input boundary and the distinct control-character rules for content lines and raw values.
