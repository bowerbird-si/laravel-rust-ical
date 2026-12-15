# Migrating from PHP

This page lists each eluceo/ical call and its Rust equivalent, for code moving from PHP.

| PHP | Rust |
| --- | --- |

## Differences from PHP

- Text parameters strip ASCII controls and double quotes. Values containing a colon, semicolon or comma are enclosed in double quotes.
- Organizer `DIR` and `SENT-BY` URI parameters are enclosed in double quotes.
- Attendees emit `RSVP=TRUE` when a response is requested. False and unset values omit the parameter.
