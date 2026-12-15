//! Differential tests against PHP 8.5 and eluceo/ical 2.18.0.

mod common;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use laravel_rust_ical_core::presentation::{
    AlarmFactory, CalendarFactory, Component, ContentLine, DateTimeFactory, DateTimeValueKind, EventFactory,
    Parameter, Property, TimeZoneFactory, UtcOffset, Value,
};
use laravel_rust_ical_core::*;
use serde::Deserialize;
use serde_json::{Value as Json, json};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct CaseSet {
    cases: Vec<Json>,
}

#[derive(Deserialize)]
struct FixtureSet {
    cases: Vec<Fixture>,
}

#[derive(Deserialize)]
struct Fixture {
    id: String,
    out: Json,
}

struct Case {
    id: String,
    input: Json,
    expected: Json,
}

fn cases(group: &str) -> TestResult<Vec<Case>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance");
    let inputs: CaseSet = serde_json::from_slice(&std::fs::read(path.join(format!("cases/{group}.json")))?)?;
    let fixtures: FixtureSet =
        serde_json::from_slice(&std::fs::read(path.join(format!("fixtures/{group}.json")))?)?;
    assert_eq!(fixtures.cases.len(), inputs.cases.len());
    inputs
        .cases
        .into_iter()
        .zip(fixtures.cases)
        .map(|(input, fixture)| {
            assert_eq!(string(&input, "id"), fixture.id);
            Ok(Case {
                id: fixture.id,
                input,
                expected: fixture.out,
            })
        })
        .collect()
}

fn string<'a>(input: &'a Json, field: &str) -> &'a str {
    match input[field].as_str() {
        Some(text) => text,
        None => panic!("missing string {field} in fixture input {input}"),
    }
}

fn number(input: &Json, field: &str) -> i64 {
    match input[field].as_i64() {
        Some(number) => number,
        None => panic!("missing integer {field} in fixture input {input}"),
    }
}

fn items<'a>(input: &'a Json, field: &str) -> &'a [Json] {
    input[field].as_array().map(Vec::as_slice).unwrap_or_default()
}

fn geo(input: &Json) -> Result<GeographicPosition, IcalError> {
    GeographicPosition::new(
        input["latitude"].as_f64().unwrap_or(f64::NAN),
        input["longitude"].as_f64().unwrap_or(f64::NAN),
    )
}

fn duration(input: &Json) -> TestResult<Duration> {
    if let Some(iso) = input["iso"].as_str() {
        return Ok(Duration::parse_iso8601(iso)?);
    }
    let (number, unit) = string(input, "date_string")
        .split_once(' ')
        .ok_or("missing duration unit")?;
    let count = number.parse()?;
    match unit {
        "days" => Ok(Duration::from_days(count)),
        "minutes" => Ok(Duration::from_minutes(count)),
        _ => Err(format!("unknown fixture duration unit {unit}").into()),
    }
}

fn date_time_parts(input: &Json) -> TestResult<(i16, u8, u8, u8, u8, u8)> {
    let (date, time) = string(input, "datetime").split_once(' ').ok_or("missing time")?;
    let date = Date::parse(date)?;
    let fields = time
        .split(':')
        .map(str::parse::<u8>)
        .collect::<Result<Vec<_>, _>>()?;
    let [hour, minute, second] = fields.as_slice() else {
        return Err("invalid time fields".into());
    };
    Ok((date.year(), date.month(), date.day(), *hour, *minute, *second))
}

fn timestamp(input: &Json) -> TestResult<Timestamp> {
    let (y, m, d, h, min, s) = date_time_parts(input)?;
    Ok(Timestamp::from_local_in_timezone(
        y,
        m,
        d,
        h,
        min,
        s,
        string(input, "timezone"),
    )?)
}

fn datetime(input: &Json) -> TestResult<DateTime> {
    let (y, m, d, h, min, s) = date_time_parts(input)?;
    if input["apply_timezone"] == true {
        Ok(DateTime::in_timezone(
            y,
            m,
            d,
            h,
            min,
            s,
            string(input, "timezone"),
        )?)
    } else {
        Ok(DateTime::floating(y, m, d, h, min, s)?)
    }
}

fn point_in_time(input: &Json) -> TestResult<DateTimeValueKind> {
    match string(input, "kind") {
        "datetime" => Ok(datetime(input)?.into()),
        "timestamp" => Ok(timestamp(input)?.into()),
        other => Err(format!("unexpected point in time {other}").into()),
    }
}

fn binary(input: &Json) -> TestResult<BinaryContent> {
    Ok(BinaryContent::new(
        STANDARD.decode(string(input, "bytes_base64"))?,
    ))
}

fn value(input: &Json) -> TestResult<Value> {
    Ok(match string(input, "type") {
        "text" => Value::Text(string(input, "value").into()),
        "boolean" => Value::Boolean(input["value"].as_bool().ok_or("missing boolean")?),
        "integer" => Value::Integer(number(input, "value")),
        "duration" => Value::Duration(duration(&input["interval"])?),
        "date" => Value::Date(Date::parse(string(input, "date"))?),
        "datetime" => Value::DateTime(point_in_time(&input["point_in_time"])?),
        "geo" => Value::Geo(geo(input)?),
        "apple_geo" => Value::AppleLocationGeo(geo(input)?),
        "binary" => Value::Binary(binary(input)?),
        "uri" => Value::Uri(Uri::new(string(input, "uri"))?),
        "quoted_uri" => Value::QuotedUri(Uri::new(string(input, "uri"))?),
        "list" => Value::List(
            items(input, "values")
                .iter()
                .map(value)
                .collect::<TestResult<_>>()?,
        ),
        "utc_offset" => Value::UtcOffset(UtcOffset::from_seconds(number(input, "seconds").try_into()?)),
        other => return Err(format!("unexpected value {other}").into()),
    })
}

fn parameter(input: &Json) -> TestResult<Parameter> {
    Ok(Parameter::new(string(input, "name"), value(&input["value"])?)?)
}

fn property(input: &Json) -> TestResult<Property> {
    let params = items(input, "parameters")
        .iter()
        .map(parameter)
        .collect::<TestResult<_>>()?;
    Ok(Property::new(
        string(input, "name"),
        value(&input["value"])?,
        params,
    )?)
}

fn component(input: &Json) -> TestResult<Component> {
    let properties = items(input, "properties")
        .iter()
        .map(property)
        .collect::<TestResult<_>>()?;
    let components = items(input, "components")
        .iter()
        .map(component)
        .collect::<TestResult<_>>()?;
    let mut component = Component::new(string(input, "name"), properties, components)?;
    for item in items(input, "extra_properties") {
        component = component.with_property(property(item)?);
    }
    Ok(component)
}

fn time_zone(input: &Json) -> TestResult<TimeZone> {
    let tzid = string(input, "tzid");
    if input["mode"] == "iana" {
        return Ok(TimeZone::from_iana(
            tzid,
            timestamp(&input["begin"])?,
            timestamp(&input["end"])?,
        )?);
    }
    let mut zone = TimeZone::new(tzid);
    for transition in items(input, "transitions") {
        let kind = match string(transition, "type") {
            "STANDARD" => TimeZoneTransitionType::Standard,
            "DAYLIGHT" => TimeZoneTransitionType::Daylight,
            other => return Err(format!("unexpected transition {other}").into()),
        };
        zone = zone.add_transition(TimeZoneTransition::new(
            kind,
            datetime(&transition["from"])?,
            number(transition, "offset_from").try_into()?,
            number(transition, "offset_to").try_into()?,
            string(transition, "name"),
        ));
    }
    Ok(zone)
}

fn alarm(input: &Json) -> TestResult<Alarm> {
    let action = &input["action"];
    let trigger = &input["trigger"];
    let action = match string(action, "type") {
        "audio" => AlarmAction::Audio,
        "display" => AlarmAction::Display {
            description: string(action, "description").into(),
        },
        "email" => AlarmAction::Email {
            summary: string(action, "summary").into(),
            description: string(action, "description").into(),
        },
        other => return Err(format!("unexpected action {other}").into()),
    };
    let trigger = match string(trigger, "type") {
        "absolute" => AlarmTrigger::Absolute(timestamp(&trigger["timestamp"])?),
        "relative" => AlarmTrigger::Relative {
            duration: duration(&trigger["interval"])?,
            related_to_end: trigger["related"] == "end",
        },
        other => return Err(format!("unexpected trigger {other}").into()),
    };
    let mut alarm = Alarm::new(action, trigger);
    let repeat = &input["repeat"];
    if !repeat.is_null() {
        alarm = alarm.with_repeat(
            number(repeat, "count").try_into()?,
            duration(&repeat["interval"])?,
        );
        if repeat["then_clear"] == true {
            alarm = alarm.without_repeat();
        }
    }
    Ok(alarm)
}

fn event_occurrence(input: &Json) -> TestResult<Occurrence> {
    match string(input, "type") {
        "single_day" => Ok(SingleDay::new(Date::parse(string(input, "date"))?).into()),
        "multi_day" => Ok(MultiDay::new(
            Date::parse(string(input, "first_day"))?,
            Date::parse(string(input, "last_day"))?,
        )
        .into()),
        "time_span" => Ok(TimeSpan::new(datetime(&input["begin"])?, datetime(&input["end"])?).into()),
        other => Err(format!("unexpected occurrence {other}").into()),
    }
}

fn location(input: &Json) -> TestResult<Location> {
    let mut location = Location::new(string(input, "location"));
    if let Some(title) = input["title"].as_str() {
        location = location.with_title(title);
    }
    if !input["geo"].is_null() {
        location = location.with_geographic_position(geo(&input["geo"])?);
    }
    Ok(location)
}

fn organizer(input: &Json) -> TestResult<Organizer> {
    let mut organizer = Organizer::new(EmailAddress::new(string(input, "email"))?);
    if let Some(name) = input["display_name"].as_str() {
        organizer = organizer.with_display_name(name);
    }
    if let Some(dir) = input["dir"].as_str() {
        organizer = organizer.with_directory_entry(Uri::new(dir)?);
    }
    if let Some(sender) = input["sent_by"].as_str() {
        organizer = organizer.with_sent_by(EmailAddress::new(sender)?);
    }
    Ok(organizer)
}

fn address(input: &Json) -> TestResult<EmailAddress> {
    Ok(EmailAddress::new(input.as_str().ok_or("missing email string")?)?)
}

fn attendee(input: &Json) -> TestResult<Attendee> {
    let mut attendee = Attendee::new(address(&input["email"])?);
    if let Some(value) = input["cutype"].as_str() {
        attendee = attendee.with_calendar_user_type(match value {
            "INDIVIDUAL" => CalendarUserType::Individual,
            "GROUP" => CalendarUserType::Group,
            "RESOURCE" => CalendarUserType::Resource,
            "ROOM" => CalendarUserType::Room,
            "UNKNOWN" => CalendarUserType::Unknown,
            other => return Err(format!("unexpected calendar user type {other}").into()),
        });
    }
    for member in items(input, "members") {
        attendee = attendee.add_member(Member::new(address(member)?));
    }
    if let Some(value) = input["role"].as_str() {
        attendee = attendee.with_role(match value {
            "CHAIR" => RoleType::Chair,
            "REQ-PARTICIPANT" => RoleType::RequiredParticipant,
            "OPT-PARTICIPANT" => RoleType::OptionalParticipant,
            "NON-PARTICIPANT" => RoleType::NonParticipant,
            other => return Err(format!("unexpected participant role {other}").into()),
        });
    }
    if let Some(value) = input["partstat"].as_str() {
        attendee = attendee.with_participation_status(match value {
            "ACCEPTED" => ParticipationStatus::Accepted,
            "NEEDS-ACTION" => ParticipationStatus::NeedsAction,
            "DECLINED" => ParticipationStatus::Declined,
            "TENTATIVE" => ParticipationStatus::Tentative,
            "DELEGATED" => ParticipationStatus::Delegated,
            "COMPLETED" => ParticipationStatus::Completed,
            "IN-PROCESS" => ParticipationStatus::InProcess,
            other => return Err(format!("unexpected participation status {other}").into()),
        });
    }
    if let Some(rsvp) = input["rsvp"].as_bool() {
        attendee = attendee.with_response_needed(rsvp);
    }
    for email in items(input, "delegated_to") {
        attendee = attendee.add_delegated_to(address(email)?);
    }
    for email in items(input, "delegated_from") {
        attendee = attendee.add_delegated_from(address(email)?);
    }
    for email in items(input, "sent_by") {
        attendee = attendee.add_sent_by(address(email)?);
    }
    if let Some(name) = input["display_name"].as_str() {
        attendee = attendee.with_display_name(name);
    }
    if let Some(uri) = input["dir"].as_str() {
        attendee = attendee.with_directory_entry_reference(Uri::new(uri)?);
    }
    if let Some(language) = input["language"].as_str() {
        attendee = attendee.with_language(language);
    }
    Ok(attendee)
}

fn attachment(input: &Json) -> TestResult<Attachment> {
    let mut attachment = match string(input, "type") {
        "uri" => Attachment::from_uri(Uri::new(string(input, "uri"))?),
        "binary" => Attachment::from_binary(binary(input)?),
        other => return Err(format!("unexpected attachment {other}").into()),
    };
    if let Some(mime) = input["mime_type"].as_str() {
        attachment = attachment.with_mime_type(mime);
    }
    Ok(attachment)
}

fn event(input: &Json) -> TestResult<Event> {
    let mut event = Event::with_identity(
        UniqueIdentifier::new(string(input, "uid")),
        timestamp(&input["touched_at"])?,
    );
    if !input["last_modified"].is_null() {
        event = event.with_last_modified(timestamp(&input["last_modified"])?);
    }
    if let Some(summary) = input["summary"].as_str() {
        event = event.with_summary(summary);
    }
    if let Some(description) = input["description"].as_str() {
        event = event.with_description(description);
    }
    if let Some(html) = input["html_description"].as_str() {
        event = event.with_html_description(html);
    }
    if let Some(url) = input["url"].as_str() {
        event = event.with_url(Uri::new(url)?);
    }
    if !input["occurrence"].is_null() {
        event = event.with_occurrence(event_occurrence(&input["occurrence"])?);
    }
    if !input["location"].is_null() {
        event = event.with_location(location(&input["location"])?);
    }
    if !input["organizer"].is_null() {
        event = event.with_organizer(organizer(&input["organizer"])?);
    }
    for item in items(input, "attendees") {
        event = event.add_attendee(attendee(item)?);
    }
    for category in items(input, "categories") {
        event = event.add_category(Category::new(category.as_str().ok_or("missing category")?));
    }
    if let Some(status) = input["status"].as_str() {
        event = event.with_status(match status {
            "CANCELLED" => EventStatus::Cancelled,
            "CONFIRMED" => EventStatus::Confirmed,
            "TENTATIVE" => EventStatus::Tentative,
            other => return Err(format!("unexpected event status {other}").into()),
        });
    }
    if let Some(status) = input["ms_busy_status"].as_str() {
        event = event.with_ms_busy_status(match status {
            "FREE" => MsBusyStatus::Free,
            "TENTATIVE" => MsBusyStatus::Tentative,
            "BUSY" => MsBusyStatus::Busy,
            "OOF" => MsBusyStatus::Oof,
            other => return Err(format!("unexpected event busy status {other}").into()),
        });
    }
    for item in items(input, "attachments") {
        event = event.add_attachment(attachment(item)?);
    }
    for item in items(input, "alarms") {
        event = event.add_alarm(alarm(item)?);
    }
    if input["unset_summary"] == true {
        event = event.unset_summary();
    }
    if input["unset_description"] == true {
        event = event.unset_description();
    }
    if input["unset_html_description"] == true {
        event = event.unset_html_description();
    }
    if input["unset_url"] == true {
        event = event.unset_url();
    }
    if input["unset_status"] == true {
        event = event.unset_status();
    }
    if input["unset_ms_busy_status"] == true {
        event = event.unset_ms_busy_status();
    }
    Ok(event)
}

fn calendar(input: &Json) -> TestResult<String> {
    let mut calendar = Calendar::new();
    if let Some(prodid) = input["prodid"].as_str() {
        calendar = calendar.with_product_identifier(prodid);
    }
    if let Some(name) = input["cal_name"].as_str() {
        calendar = calendar.with_cal_name(name);
    }
    if let Some(description) = input["cal_description"].as_str() {
        calendar = calendar.with_cal_description(description);
    }
    if !input["published_ttl"].is_null() {
        calendar = calendar.with_published_ttl(duration(&input["published_ttl"])?);
    }
    for item in items(input, "timezones") {
        calendar = calendar.add_time_zone(time_zone(item)?);
    }
    let events = items(input, "events")
        .iter()
        .map(event)
        .collect::<TestResult<Vec<_>>>()?;
    if input["use_generator"] == true {
        let component =
            CalendarFactory::create_calendar_from_events(&calendar, events.iter().cloned())?.render()?;
        let streamed = CalendarFactory::render_calendar_from_events(&calendar, events)?;
        assert_eq!(component, streamed);
        return Ok(streamed);
    }
    for event in events {
        calendar = calendar.add_event(event);
    }
    Ok(calendar.render()?)
}

fn expect_component(case: &Case, output: &str) -> TestResult {
    assert_eq!(json!(output), case.expected, "{}", case.id);
    common::validate(output.as_bytes()).map_err(|error| format!("{}: {error}", case.id).into())
}

#[test]
fn calendars_match_php() -> TestResult {
    let cases = cases("calendars")?;
    assert_eq!(cases.len(), 5);
    for case in cases {
        let output = calendar(&case.input["calendar"])?;
        if case.id == "calendar-full-with-timezone" {
            let php = case.expected.as_str().ok_or("missing PHP calendar")?;
            let expected = php
                .replace("DTSTART:20260329T030000", "DTSTART:20260329T020000")
                .replace("DTSTART:20261025T020000", "DTSTART:20261025T030000");
            assert_eq!(output, expected);
            common::validate(output.as_bytes())?;
        } else {
            expect_component(&case, &output)?;
        }
    }
    Ok(())
}

#[test]
fn alarms_match_php() -> TestResult {
    let cases = cases("alarms")?;
    assert_eq!(cases.len(), 6);
    for case in cases {
        let output = AlarmFactory::create_component(&alarm(&case.input["alarm"])?).render()?;
        if case.id == "alarm-email-absolute" {
            assert_eq!(json!(output), case.expected);
            assert_eq!(
                common::validate(output.as_bytes()),
                Err("EMAIL VALARM requires ATTENDEE".into())
            );
        } else {
            expect_component(&case, &output)?;
        }
    }
    Ok(())
}

#[test]
fn timezones_match_php() -> TestResult {
    let cases = cases("timezones")?;
    assert_eq!(cases.len(), 5);
    for case in cases {
        let input = &case.input["timezone"];
        let output = TimeZoneFactory::create_component(&time_zone(input)?).render()?;
        let transitions: &[(&str, &str, &str, &str, &str)] = match case.id.as_str() {
            "timezone-iana-europe-berlin-2020" => &[
                (
                    "20200329T030000",
                    "20200329T020000",
                    "+0100",
                    "+0200",
                    "2020-03-29T01:00:00Z",
                ),
                (
                    "20201025T020000",
                    "20201025T030000",
                    "+0200",
                    "+0100",
                    "2020-10-25T01:00:00Z",
                ),
            ],
            "timezone-iana-america-new-york-2020" => &[
                (
                    "20200308T030000",
                    "20200308T020000",
                    "-0500",
                    "-0400",
                    "2020-03-08T07:00:00Z",
                ),
                (
                    "20201101T010000",
                    "20201101T020000",
                    "-0400",
                    "-0500",
                    "2020-11-01T06:00:00Z",
                ),
            ],
            "timezone-iana-australia-lord-howe-2020" => &[
                (
                    "20200405T013000",
                    "20200405T020000",
                    "+1100",
                    "+1030",
                    "2020-04-04T15:00:00Z",
                ),
                (
                    "20201004T023000",
                    "20201004T020000",
                    "+1030",
                    "+1100",
                    "2020-10-03T15:30:00Z",
                ),
            ],
            _ => {
                expect_component(&case, &output)?;
                continue;
            }
        };
        let mut expected = case.expected.as_str().ok_or("missing PHP timezone")?.to_owned();
        for &(php_start, rfc_start, offset_from, offset_to, utc) in transitions {
            let utc: jiff::Timestamp = utc.parse()?;
            assert_eq!(
                observance_utc(&expected, php_start, "TZOFFSETTO", offset_to)?,
                utc
            );
            assert_eq!(
                observance_utc(&output, rfc_start, "TZOFFSETFROM", offset_from)?,
                utc
            );
            expected = expected.replace(&format!("DTSTART:{php_start}"), &format!("DTSTART:{rfc_start}"));

            let zone = TimeZone::from_iana(
                string(input, "tzid"),
                timestamp(&input["begin"])?,
                Timestamp::from_unix_seconds(utc.as_second())?,
            )?;
            let bounded = TimeZoneFactory::create_component(&zone).render()?;
            assert!(
                !bounded.contains(&format!("DTSTART:{rfc_start}\r\n")),
                "{}",
                case.id
            );
        }
        assert_eq!(output, expected, "{}", case.id);
        common::validate(output.as_bytes())?;
    }
    Ok(())
}

fn observance_utc(
    output: &str,
    start: &str,
    offset_property: &str,
    offset: &str,
) -> TestResult<jiff::Timestamp> {
    let (_, observance) = output
        .split_once(&format!("DTSTART:{start}\r\n"))
        .ok_or("missing observance DTSTART")?;
    let actual_offset = observance
        .lines()
        .take_while(|line| !line.starts_with("END:"))
        .filter_map(|line| line.split_once(':'))
        .find_map(|(name, value)| (name == offset_property).then_some(value))
        .ok_or("missing observance offset")?;
    assert_eq!(actual_offset, offset);
    Ok(jiff::Timestamp::strptime(
        "%Y%m%dT%H%M%S%z",
        format!("{start}{actual_offset}"),
    )?)
}

#[test]
fn events_match_php() -> TestResult {
    let cases = cases("events")?;
    assert_eq!(cases.len(), 27);
    for case in cases.iter().filter(|case| !case.id.ends_with("-php-reference")) {
        expect_component(
            case,
            &EventFactory::create_component(&event(&case.input["event"])?)?.render()?,
        )?;
    }
    assert_eq!(
        cases
            .iter()
            .filter(|case| case.id.ends_with("-php-reference"))
            .count(),
        2
    );
    Ok(())
}

#[test]
fn organizer_quotes_directory_and_sender_uris() -> TestResult {
    let case = cases("events")?
        .into_iter()
        .find(|case| case.id == "event-organizer-with-dir-and-sentby-php-reference")
        .ok_or("missing organizer fixture")?;
    let output = EventFactory::create_component(&event(&case.input["event"])?)?.render()?;
    assert_eq!(
        case.expected,
        json!(concat!(
            "BEGIN:VEVENT\r\nUID:event-org-full-1\r\nDTSTAMP:20260110T112233Z\r\n",
            "ORGANIZER;CN=Jane Van Placeholder;DIR=example://directory-entry;SENT-BY=mai\r\n",
            " lto:delegate@example.com:mailto:organizer@example.com\r\nEND:VEVENT\r\n",
        ))
    );
    assert_eq!(
        output,
        concat!(
            "BEGIN:VEVENT\r\nUID:event-org-full-1\r\nDTSTAMP:20260110T112233Z\r\n",
            "ORGANIZER;CN=Jane Van Placeholder;DIR=\"example://directory-entry\";SENT-BY=\"\r\n",
            " mailto:delegate@example.com\":mailto:organizer@example.com\r\nEND:VEVENT\r\n",
        )
    );
    common::validate(output.as_bytes())?;
    Ok(())
}

#[test]
fn attendee_omits_false_rsvp() -> TestResult {
    let case = cases("events")?
        .into_iter()
        .find(|case| case.id == "event-attendee-rsvp-false-php-reference")
        .ok_or("missing RSVP fixture")?;
    let output = EventFactory::create_component(&event(&case.input["event"])?)?.render()?;
    assert_eq!(
        case.expected,
        json!(concat!(
            "BEGIN:VEVENT\r\nUID:event-att-rsvp-false-1\r\nDTSTAMP:20260110T112233Z\r\n",
            "ATTENDEE;RSVP=TRUE:mailto:alice@example.com\r\nEND:VEVENT\r\n",
        ))
    );
    assert_eq!(
        output,
        concat!(
            "BEGIN:VEVENT\r\nUID:event-att-rsvp-false-1\r\nDTSTAMP:20260110T112233Z\r\n",
            "ATTENDEE:mailto:alice@example.com\r\nEND:VEVENT\r\n",
        )
    );
    common::validate(output.as_bytes())?;
    Ok(())
}

#[test]
fn presentation_values_match_php() -> TestResult {
    let cases: Vec<_> = cases("presentation")?
        .into_iter()
        .filter(|case| case.input["fn"] == "render_value")
        .collect();
    assert_eq!(cases.len(), 34);
    for case in cases {
        assert_eq!(
            json!(value(&case.input["value"])?.render()?),
            case.expected,
            "{}",
            case.id
        );
    }
    Ok(())
}

#[test]
fn presentation_content_matches_php() -> TestResult {
    let cases: Vec<_> = cases("presentation")?
        .into_iter()
        .filter(|case| case.input["fn"] != "render_value")
        .collect();
    assert_eq!(cases.len(), 15);
    for case in cases {
        let input = &case.input;
        let output = match string(input, "fn") {
            "render_parameter" => {
                let output = parameter(&input["parameter"])?.render()?;
                common::parse_line(&format!("X-CUSTOM;{output}:value"))?;
                if case.id == "parameter-colon-php-reference" {
                    assert_eq!(case.expected, json!("CN=Team: Core"));
                    assert_eq!(output, "CN=\"Team: Core\"");
                    continue;
                }
                output
            }
            "render_datetime_property" => {
                let output = DateTimeFactory::create_property(
                    string(input, "property_name"),
                    point_in_time(&input["point_in_time"])?,
                )?
                .render()?;
                common::parse_line(&output)?;
                output
            }
            "render_property" => {
                let output = property(&input["property"])?.render()?;
                common::parse_line(&output)?;
                output
            }
            "render_component" => {
                let output = component(&input["component"])?.render()?;
                for line in common::unfold(output.as_bytes())? {
                    common::parse_line(&line)?;
                }
                let result = common::validate(output.as_bytes());
                assert_eq!(result, Err("VEVENT requires UID".into()), "{}", case.id);
                output
            }
            "render_content_line" => {
                let output = ContentLine::new(string(input, "line"))?.render();
                let unfolded = common::unfold(output.as_bytes())?;
                assert_eq!(unfolded, [string(input, "line")]);
                common::parse_line(&unfolded[0])?;
                output
            }
            other => return Err(format!("unexpected presentation fixture {other}").into()),
        };
        assert_eq!(json!(output), case.expected, "{}", case.id);
    }
    Ok(())
}

#[test]
fn validation_matches_php() -> TestResult {
    let cases = cases("validation")?;
    assert_eq!(cases.len(), 18);
    for case in cases {
        let input = &case.input;
        let (actual, error) = match string(input, "fn") {
            "validate_email" => (
                EmailAddress::new(string(input, "email")).map(
                    |email| json!({"ok": true, "email": email.as_str(), "uri": email.to_uri().as_str()}),
                ),
                IcalError::InvalidEmail,
            ),
            "validate_uri" => (
                Uri::new(string(input, "uri")).map(|uri| json!({"ok": true, "uri": uri.as_str()})),
                IcalError::InvalidUri,
            ),
            "validate_geo" => (
                geo(input)
                    .map(|geo| json!({"ok": true, "latitude": geo.latitude(), "longitude": geo.longitude()})),
                IcalError::InvalidGeographicPosition,
            ),
            "date_add" => {
                let start = Date::parse(string(input, "date"))?;
                let interval = duration(&input["interval"])?;
                let result = start.add_duration(&interval).map(|date| {
                    json!({"ok": true, "date": format!("{:04}{:02}{:02}", date.year(), date.month(), date.day())})
                });
                (result, IcalError::InvalidDuration)
            }
            other => return Err(format!("unexpected validation fixture {other}").into()),
        };
        if case.expected["ok"] == true {
            let actual = actual?;
            if input["fn"] == "validate_geo" {
                assert_eq!(
                    actual["latitude"].as_f64(),
                    case.expected["latitude"].as_f64(),
                    "{}",
                    case.id
                );
                assert_eq!(
                    actual["longitude"].as_f64(),
                    case.expected["longitude"].as_f64(),
                    "{}",
                    case.id
                );
                assert_eq!(actual["ok"], case.expected["ok"], "{}", case.id);
            } else {
                assert_eq!(actual, case.expected, "{}", case.id);
            }
        } else {
            assert!(
                case.expected["error"]
                    .as_str()
                    .is_some_and(|error| !error.is_empty())
            );
            assert_eq!(actual, Err(error), "{}", case.id);
        }
    }
    Ok(())
}
