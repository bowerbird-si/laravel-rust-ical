# laravel-rust-ical-core

Rust port of [`eluceo/ical`](https://github.com/markuspoerschke/iCal) with a framework-free domain model and RFC 5545 serializer. Community package, not affiliated with Laravel.

Build events and calendars with `Event` and `Calendar`, then call `Calendar::render` to produce iCalendar text. See the [main repository](https://github.com/bowerbird-si/laravel-rust-ical) for the guide and PHP parity evidence.

## Differences from PHP

- Text parameters strip ASCII controls and double quotes. Values containing a colon, semicolon or comma are enclosed in double quotes.
- Organizer `DIR` and `SENT-BY` URI parameters are enclosed in double quotes.
- Attendees emit `RSVP=TRUE` when a response is requested. False and unset values omit the parameter.
