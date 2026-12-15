# Security

How `laravel-rust-ical` prevents content-line, parameter, and HTTP header injection when serializing application and user-supplied data into RFC 5545 `.ics` feeds.

## Trust boundaries

Applications often place user-supplied strings into event titles, descriptions, locations, display names, URLs, and download filenames. `laravel-rust-ical` treats those inputs as untrusted data at serialization time and enforces structural RFC 5545 and HTTP header boundaries so user values cannot create new iCalendar properties, components, parameters, or HTTP headers.

## Guarantees enforced by this package

- **Text value escaping and control stripping:** `Value::Text` escapes backslashes (`\\`), semicolons (`\;`), commas (`\,`), and line feeds (`\n`), and strips `\r` and all other forbidden ASCII control characters (`0x00`–`0x09`, `0x0B`–`0x1F`, `0x7F`). User text cannot inject raw CRLF line breaks or new properties such as `BEGIN:VALARM`.
- **RFC 5545 parameter quoting:** `Parameter` removes ASCII control characters and double quotes (`"`) from text parameter values and encloses values containing `:`, `;`, or `,` in double quotes. `Organizer` and `Attendee` URI parameters (`DIR`, `SENT-BY`, `MEMBER`, `DELEGATED-TO`, `DELEGATED-FROM`) are enclosed in double quotes.
- **Strict identifier and content-line validation:** `Component::new`, `Property::new`, and `Parameter::new` restrict names to ASCII alphanumeric characters and `-` (`[A-Za-z0-9-]+`). `ContentLine::new` and `Value::Raw` reject `\r`, `\n`, and all ASCII control characters other than horizontal tab (`\t`).
- **URI and email validation:** `EmailAddress::new` and `Uri::new` reject control characters, whitespace, double quotes, and malformed syntax before values reach `ATTENDEE`, `ORGANIZER`, `URL`, or `ATTACH`.
- **UTF-8-safe line folding:** `ContentLine::render` folds lines at 75 physical octets using UTF-8 character boundaries (`floor_char_boundary`), preventing broken multi-byte sequences across fold boundaries.
- **HTTP header and filename safety:** `CalendarResponse` and the mail attachment helpers reject blank filenames and filenames containing path separators (`/`, `\`), quotes (`"`), semicolons (`;`), or control characters with `AdapterError::InvalidFilename`. Non-ASCII filenames are encoded with RFC 5987 `filename*=UTF-8''...` alongside a safe ASCII fallback.
- **No `unsafe` code:** Both `laravel-rust-ical-core` and `laravel-rust-ical` enforce `#![forbid(unsafe_code)]`.

## Responsibilities that remain with your application

- **Authorization and feed access control:** Calendar subscription URLs often use bearer tokens or signed routes. Authenticate requests or use high-entropy unguessable tokens for private feeds.
- **Attachment size limits:** `Attachment::from_binary` embeds Base64 bytes directly inside the `.ics` payload. Enforce application-level byte limits before embedding user-uploaded files, and remember `laravel::mail` caps total email attachments at 25 MiB.
- **HTML descriptions (`X-ALT-DESC`):** `Event::with_html_description` escapes iCalendar text syntax only; sanitize untrusted HTML before storing or rendering it for calendar clients.
- **URI scheme allowlists:** `Uri::new` accepts any syntactically valid RFC 3986 URI scheme (such as `https:`, `ldap:`, or `mailto:`). Restrict untrusted URLs to `https://` at your application boundary when required.

## Reporting a vulnerability

See the [security policy](../SECURITY.md) for how to report a vulnerability privately.
