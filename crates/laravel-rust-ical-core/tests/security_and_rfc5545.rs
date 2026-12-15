//! Serialization boundaries and RFC 5545 extensions.

mod common;

use std::collections::HashSet;

use laravel_rust_ical_core::presentation::{Component, ContentLine, Parameter, Property, Value};
use laravel_rust_ical_core::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn text_fields_cannot_create_content_lines_or_components() -> TestResult {
    let input = "text\r\nBEGIN:X-INJECTED\r\nX-INJECTED:value\r\nEND:X-INJECTED\0\u{7f}";
    let escaped = "text\\nBEGIN:X-INJECTED\\nX-INJECTED:value\\nEND:X-INJECTED";
    let event = Event::new()?
        .with_unique_identifier(UniqueIdentifier::new(input))
        .with_summary(input)
        .with_description(input)
        .with_html_description(input)
        .with_location(Location::new(input))
        .add_category(Category::new(input))
        .add_alarm(
            Alarm::new(
                AlarmAction::Email {
                    summary: input.into(),
                    description: input.into(),
                },
                AlarmTrigger::Absolute(Timestamp::from_utc(2026, 12, 15, 9, 0, 0)?),
            )
            .add_attendee(Attendee::new(EmailAddress::new("guest@example.test")?)),
        );
    let zone = TimeZone::new(input).add_transition(TimeZoneTransition::new(
        TimeZoneTransitionType::Standard,
        DateTime::floating(2026, 1, 1, 0, 0, 0)?,
        3600,
        3600,
        input,
    ));
    let output = Calendar::with_events([event])
        .with_product_identifier(input)
        .with_cal_name(input)
        .with_cal_description(input)
        .add_time_zone(zone)
        .render()?;
    common::validate(output.as_bytes())?;
    let lines = common::unfold(output.as_bytes())?;
    let mut found = Vec::new();
    for line in &lines {
        let line = common::parse_line(line)?;
        if matches!(line.name, "BEGIN" | "END") {
            assert_ne!(line.value, "X-INJECTED");
        }
        assert_ne!(line.name, "X-INJECTED");
        if line.value == escaped {
            found.push(line.name);
        }
    }
    assert_eq!(
        found,
        [
            "PRODID",
            "X-WR-CALNAME",
            "X-WR-CALDESC",
            "UID",
            "SUMMARY",
            "DESCRIPTION",
            "X-ALT-DESC",
            "LOCATION",
            "CATEGORIES",
            "SUMMARY",
            "DESCRIPTION",
            "TZID",
            "TZNAME",
        ]
    );
    Ok(())
}

#[test]
fn parameters_quote_delimiters_and_strip_controls_and_quotes() -> TestResult {
    let input = "team:\"core\";,\r\nX-INJECTED\0\t\u{7f}";
    let clean = "team:core;,X-INJECTED";
    let guest = EmailAddress::new("guest@example.test")?;
    let organizer = Organizer::new(EmailAddress::new("owner@example.test")?)
        .with_display_name(input)
        .with_directory_entry(Uri::new("ldap://example.test/o=Team,c=US")?)
        .with_sent_by(EmailAddress::new("delegate@example.test")?);
    let event = Event::new()?
        .with_location(
            Location::new(input)
                .with_title(input)
                .with_geographic_position(GeographicPosition::new(12., -34.)?),
        )
        .with_organizer(organizer)
        .add_attendee(Attendee::new(guest).with_display_name(input).with_language(input))
        .add_attachment(Attachment::from_uri(Uri::new("https://example.test/file")?).with_mime_type(input));
    let output = Calendar::with_events([event]).render()?;
    common::validate(output.as_bytes())?;
    let unfolded = common::unfold(output.as_bytes())?;
    let parsed = unfolded
        .iter()
        .map(|line| common::parse_line(line))
        .collect::<Result<Vec<_>, _>>()?;
    for (property, names) in [
        ("X-APPLE-STRUCTURED-LOCATION", &["X-ADDRESS", "X-TITLE"][..]),
        ("ORGANIZER", &["CN"][..]),
        ("ATTENDEE", &["CN", "LANGUAGE"][..]),
        ("ATTACH", &["FMTTYPE"][..]),
    ] {
        let line = parsed
            .iter()
            .find(|line| line.name == property)
            .ok_or("missing property")?;
        for name in names {
            let param = line
                .parameters
                .iter()
                .find(|param| param.name == *name)
                .ok_or("missing parameter")?;
            assert_eq!(param.values, [clean]);
        }
    }
    let organizer = unfolded
        .iter()
        .find(|line| line.starts_with("ORGANIZER"))
        .ok_or("missing organizer")?;
    assert_eq!(
        organizer,
        concat!(
            "ORGANIZER;CN=\"team:core;,X-INJECTED\";DIR=\"ldap://example.test/o=Team,c=US\";",
            "SENT-BY=\"mailto:delegate@example.test\":mailto:owner@example.test",
        )
    );
    assert!(!parsed.iter().any(|line| line.name == "X-INJECTED"));
    Ok(())
}

#[test]
fn validates_names_and_literal_content_lines() {
    for name in ["", "A\r\nB", "A:B", "A;B", "A=B", "A B", "A.B", "é"] {
        assert_eq!(
            Component::new(name, vec![], vec![]),
            Err(IcalError::InvalidComponentName)
        );
        assert_eq!(
            Property::new(name, Value::Text("x".into()), vec![]),
            Err(IcalError::InvalidPropertyName)
        );
        assert_eq!(
            Parameter::new(name, Value::Text("x".into())),
            Err(IcalError::InvalidParameterName)
        );
    }
    for input in [
        "X-NAME:value\r\nX-INJECTED:1",
        "X-NAME:value\n",
        "X-NAME:\rvalue",
        "\0",
        "\u{7f}",
    ] {
        assert_eq!(ContentLine::new(input), Err(IcalError::InvalidContentLine));
        assert_eq!(
            Value::Raw(input.into()).render(),
            Err(IcalError::InvalidContentLine)
        );
        assert_eq!(
            Property::new("X-NAME", Value::Raw(input.into()), vec![]),
            Err(IcalError::InvalidContentLine)
        );
        assert_eq!(
            Parameter::new("X-NAME", Value::List(vec![Value::Raw(input.into())])),
            Err(IcalError::InvalidContentLine)
        );
    }
    assert!(ContentLine::new("X-NAME:a\tb").is_ok());
    assert_eq!(
        Value::Raw("a\tb".into()).render(),
        Err(IcalError::InvalidContentLine)
    );
}

#[test]
fn rejects_invalid_uri_email_and_timezone_inputs() -> TestResult {
    for uri in [
        "https://example.test/\r\nX-INJECTED:1",
        "https://example.test/\"quoted\"",
        "https://example.test/<x>",
        "https://example.test/a b",
        "https://example.test/\x01",
        "https://example.test/\u{7f}",
        "noscheme",
        "1https://example.test",
        "https:",
        "http://",
        "https:///path",
        "http://:80",
        "https://user@:443",
        "https://[]/path",
        "https://example.com/%ZZ",
        "https://example.com/%2",
        "https://example.com/%",
    ] {
        assert_eq!(Uri::new(uri), Err(IcalError::InvalidUri), "{uri:?}");
    }
    for email in [
        "",
        "guest@",
        "@example.test",
        "guest@example",
        "guest@@example.test",
        "\"guest\"@example.test",
        "guest other@example.test",
        "guest@example.test\r\nX-INJECTED:1",
        "guest@example.test\0",
        "guest@-example.test",
        "guest..other@example.test",
    ] {
        assert_eq!(
            EmailAddress::new(email),
            Err(IcalError::InvalidEmail),
            "{email:?}"
        );
    }
    for tzid in ["", " ", "Example\r\nX-INJECTED:1", "Example\x01", "Example\u{7f}"] {
        assert_eq!(
            DateTime::in_timezone(2026, 12, 15, 0, 0, 0, tzid),
            Err(IcalError::InvalidTimeZone)
        );
    }

    assert_eq!(Uri::new("example://resource")?.as_str(), "example://resource");
    assert_eq!(
        EmailAddress::new("guest+ics@example.test")?.to_uri().as_str(),
        "mailto:guest+ics@example.test"
    );
    Ok(())
}

#[test]
fn serializes_uris_without_text_escaping_or_mailto_header_delimiters() -> TestResult {
    let url = "https://example.org/events?a=1,2;b=3";
    let email = EmailAddress::new("guest?subject=#value%2F&x/y^z@example.test")?;
    let mailto = "mailto:guest%3Fsubject%3D%23value%252F%26x%2Fy%5Ez@example.test";
    assert_eq!(email.to_uri().as_str(), mailto);
    assert_eq!(Uri::new(mailto)?, email.to_uri());
    assert!(Uri::new("https://user@[::1]:443/%2f").is_ok());

    let event = Event::new()?
        .with_url(Uri::new(url)?)
        .add_attendee(Attendee::new(email));
    let output = Calendar::with_events([event]).render()?;
    common::validate(output.as_bytes())?;
    let lines = common::unfold(output.as_bytes())?;
    assert!(lines.contains(&format!("URL:{url}")));
    assert!(lines.contains(&format!("ATTENDEE:{mailto}")));
    Ok(())
}

#[test]
fn checks_recurrence_until_against_the_start_type() -> TestResult {
    let date = Date::new(2026, 12, 15)?;
    let timestamp = Timestamp::from_utc(2026, 12, 15, 9, 0, 0)?;
    let local = DateTime::floating(2026, 12, 15, 9, 0, 0)?;
    let utc = DateTime::utc(2026, 12, 15, 9, 0, 0)?;
    let zoned = DateTime::in_timezone(2026, 12, 15, 9, 0, 0, "Europe/Berlin")?;
    let rule = RecurrenceRule::new(RecurrenceFrequency::Daily);
    let rules = [
        (rule.clone().with_until_date(date), "20261215"),
        (rule.clone().with_until(timestamp), "20261215T090000Z"),
        (rule.with_until_local(local.clone()), "20261215T090000"),
    ];
    let occurrences: [(Occurrence, usize); 5] = [
        (SingleDay::new(date).into(), 0),
        (MultiDay::new(date, date).into(), 0),
        (TimeSpan::new(utc.clone(), utc).into(), 1),
        (TimeSpan::new(zoned.clone(), zoned).into(), 1),
        (TimeSpan::new(local.clone(), local).into(), 2),
    ];
    for (occurrence, valid_index) in occurrences {
        for (index, (rule, until)) in rules.iter().enumerate() {
            let event = Event::new()?
                .with_occurrence(occurrence.clone())
                .with_recurrence_rule(rule.clone());
            let rendered = Calendar::with_events([event]).render();
            if index == valid_index {
                let output = rendered?;
                assert!(output.contains(&format!("RRULE:FREQ=DAILY;UNTIL={until}\r\n")));
                common::validate(output.as_bytes())?;
            } else {
                assert_eq!(rendered, Err(IcalError::InvalidRecurrenceRule));
            }
        }
    }
    Ok(())
}

#[test]
fn email_alarms_render_recipients_and_strict_durations() -> TestResult {
    use laravel_rust_ical_core::presentation::AlarmFactory;

    let alarm = Alarm::new(
        AlarmAction::Email {
            summary: "Reminder".into(),
            description: "Meeting soon".into(),
        },
        AlarmTrigger::Absolute(Timestamp::from_utc(2026, 12, 15, 9, 0, 0)?),
    )
    .with_repeat(2, Duration::from_seconds(3602));
    let output = AlarmFactory::create_component(&alarm).render()?;
    assert_eq!(
        common::validate(output.as_bytes()),
        Err("EMAIL VALARM requires ATTENDEE".into())
    );

    let alarm = alarm
        .add_attendee(Attendee::new(EmailAddress::new("old@example.test")?))
        .with_attendees([Attendee::new(EmailAddress::new("first@example.test")?)])
        .add_attendee(Attendee::new(EmailAddress::new("second@example.test")?));
    let output = AlarmFactory::create_component(&alarm).render()?;
    common::validate(output.as_bytes())?;
    assert!(output.contains(concat!(
        "DURATION:PT1H0M2S\r\n",
        "ATTENDEE:mailto:first@example.test\r\n",
        "ATTENDEE:mailto:second@example.test\r\n",
    )));
    assert!(!output.contains("old@example.test"));
    Ok(())
}

#[test]
fn clears_published_ttl_and_last_modified() -> TestResult {
    let stamp = Timestamp::from_utc(2026, 12, 15, 9, 0, 0)?;
    let event = Event::with_identity(UniqueIdentifier::new("stamp"), stamp);
    let baseline = Calendar::with_events([event.clone()]).render()?;
    let calendar = Calendar::with_events([event.with_last_modified(stamp).unset_last_modified()])
        .with_published_ttl(Duration::from_days(1))
        .unset_published_ttl();
    assert_eq!(calendar.render()?, baseline);
    Ok(())
}

#[test]
fn folds_utf8_at_physical_octet_limits_and_unfolds_losslessly() -> TestResult {
    for ch in ['A', 'é', '€', '😀'] {
        for offset in 71..=76 {
            let logical = format!(
                "SUMMARY:{}{ch}{}",
                "a".repeat(offset - "SUMMARY:".len()),
                "😀".repeat(70)
            );
            let output = ContentLine::new(&logical)?.render();
            let physical: Vec<_> = output.split_terminator("\r\n").collect();
            assert!(physical.len() >= 4);
            for (index, line) in physical.iter().enumerate() {
                assert!(line.len() <= 75);
                if index > 0 {
                    assert!(line.starts_with(' '));
                }
            }
            assert_eq!(common::unfold(output.as_bytes())?, [logical]);
        }
    }
    Ok(())
}

#[test]
fn renders_recurrence_transparency_and_custom_properties() -> TestResult {
    let rule = RecurrenceRule::new(RecurrenceFrequency::Weekly)
        .with_interval(2)
        .with_count(5)
        .with_by_day([Weekday::Monday, Weekday::Wednesday])
        .with_by_month([1, 2])
        .with_week_start(Weekday::Sunday);
    let event = Event::new()?
        .with_occurrence(SingleDay::new(Date::new(2026, 12, 15)?))
        .with_transparency(Transparency::Transparent)
        .with_recurrence_rule(rule)
        .add_custom_property(Property::new(
            "x-source",
            Value::Text("planning;office".into()),
            vec![],
        )?);
    let output = Calendar::with_events([event])
        .add_custom_property(Property::new(
            "X-ACTIVE",
            Value::Boolean(true),
            vec![Parameter::new("VALUE", Value::Text("BOOLEAN".into()))?],
        )?)
        .render()?;
    common::validate(output.as_bytes())?;
    assert!(output.contains("TRANSP:TRANSPARENT\r\n"));
    assert!(output.contains("RRULE:FREQ=WEEKLY;INTERVAL=2;COUNT=5;BYDAY=MO,WE;BYMONTH=1,2;WKST=SU\r\n"));
    assert!(output.contains("X-SOURCE:planning\\;office\r\n"));
    assert!(output.contains("X-ACTIVE;VALUE=BOOLEAN:TRUE\r\n"));

    let until = Timestamp::from_utc(2027, 1, 15, 9, 30, 0)?;
    assert_eq!(
        RecurrenceRule::new(RecurrenceFrequency::Monthly)
            .with_until(until)
            .with_by_month_day([-1, 15])
            .render()?,
        "FREQ=MONTHLY;UNTIL=20270115T093000Z;BYMONTHDAY=-1,15"
    );
    assert_eq!(
        RecurrenceRule::new(RecurrenceFrequency::Daily)
            .with_until_date(Date::new(2027, 1, 15)?)
            .render()?,
        "FREQ=DAILY;UNTIL=20270115"
    );
    assert_eq!(
        RecurrenceRule::new(RecurrenceFrequency::Daily)
            .with_until_local(DateTime::floating(2027, 1, 15, 9, 30, 0)?)
            .render()?,
        "FREQ=DAILY;UNTIL=20270115T093000"
    );
    for invalid in [
        RecurrenceRule::new(RecurrenceFrequency::Weekly).with_interval(0),
        RecurrenceRule::new(RecurrenceFrequency::Weekly).with_count(0),
        RecurrenceRule::new(RecurrenceFrequency::Weekly)
            .with_count(4)
            .with_until(until),
        RecurrenceRule::new(RecurrenceFrequency::Weekly).with_by_month_day([14]),
        RecurrenceRule::new(RecurrenceFrequency::Daily).with_by_month([0, 13]),
        RecurrenceRule::new(RecurrenceFrequency::Monthly).with_by_month_day([0, -32]),
        RecurrenceRule::new(RecurrenceFrequency::Monthly)
            .with_until_local(DateTime::utc(2027, 1, 15, 9, 30, 0)?),
    ] {
        assert_eq!(invalid.render(), Err(IcalError::InvalidRecurrenceRule));
    }
    Ok(())
}

#[test]
fn generates_unique_ids_and_default_event_timestamps() -> TestResult {
    let mut ids = HashSet::new();
    for _ in 0..256 {
        let id = UniqueIdentifier::random()?;
        assert_eq!(id.as_str().len(), 32);
        assert!(
            id.as_str()
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        );
        assert!(ids.insert(id));
    }
    let before = Timestamp::now().unix_seconds();
    let output = Calendar::with_events([Event::new()?, Event::new()?]).render()?;
    let after = Timestamp::now().unix_seconds();
    common::validate(output.as_bytes())?;
    let lines = common::unfold(output.as_bytes())?;
    let stamps: Vec<_> = lines
        .iter()
        .filter_map(|line| line.strip_prefix("DTSTAMP:"))
        .collect();
    let uids: Vec<_> = lines
        .iter()
        .filter_map(|line| line.strip_prefix("UID:"))
        .collect();
    assert_eq!(stamps.len(), 2);
    assert_eq!(uids.len(), 2);
    assert_ne!(uids[0], uids[1]);
    for uid in uids {
        assert_eq!(uid.len(), 32);
        assert!(uid.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')));
    }
    for stamp in stamps {
        let instant = Timestamp::from_utc(
            stamp[..4].parse()?,
            stamp[4..6].parse()?,
            stamp[6..8].parse()?,
            stamp[9..11].parse()?,
            stamp[11..13].parse()?,
            stamp[13..15].parse()?,
        )?;
        assert!((before..=after).contains(&instant.unix_seconds()));
    }
    Ok(())
}

#[test]
fn event_replacement_builders_and_explicit_stamp() -> TestResult {
    let event = Event::new()?
        .with_unique_identifier(UniqueIdentifier::new("replacement-builders"))
        .touch(Timestamp::from_utc(2026, 12, 15, 9, 0, 0)?)
        .with_location(Location::new("temporary"))
        .unset_location()
        .with_organizer(Organizer::new(EmailAddress::new("original@example.test")?))
        .unset_organizer()
        .add_attendee(Attendee::new(EmailAddress::new("old@example.test")?))
        .with_attendees([Attendee::new(EmailAddress::new("new@example.test")?)])
        .add_category(Category::new("old"))
        .with_categories([Category::new("new")])
        .with_transparency(Transparency::Opaque);
    let output = Calendar::with_events([event]).render()?;
    common::validate(output.as_bytes())?;
    assert!(output.contains("UID:replacement-builders\r\nDTSTAMP:20261215T090000Z\r\n"));
    assert!(output.contains("ATTENDEE:mailto:new@example.test\r\nCATEGORIES:new\r\nTRANSP:OPAQUE\r\n"));
    for omitted in ["LOCATION", "ORGANIZER", "old"] {
        assert!(!output.contains(omitted));
    }
    Ok(())
}

#[test]
fn timezone_range_uses_previous_offset_at_a_boundary() -> TestResult {
    let boundary = Timestamp::from_utc(2020, 3, 29, 1, 0, 0)?;
    let before = Timestamp::from_unix_seconds(boundary.unix_seconds() - 1)?;
    let zone = TimeZone::from_iana("Europe/Berlin", before, boundary)?;
    let output = Calendar::new().add_time_zone(zone).render()?;
    common::validate(output.as_bytes())?;
    assert!(!output.contains("BEGIN:DAYLIGHT"));

    let after = Timestamp::from_unix_seconds(boundary.unix_seconds() + 1)?;
    let zone = TimeZone::from_iana("Europe/Berlin", before, after)?;
    let output = Calendar::new().add_time_zone(zone).render()?;
    common::validate(output.as_bytes())?;
    let (_, daylight) = output
        .split_once("BEGIN:DAYLIGHT\r\n")
        .ok_or("missing DAYLIGHT")?;
    let start = daylight
        .lines()
        .find_map(|line| line.strip_prefix("DTSTART:"))
        .ok_or("missing DTSTART")?;
    let offset_from = daylight
        .lines()
        .find_map(|line| line.strip_prefix("TZOFFSETFROM:"))
        .ok_or("missing TZOFFSETFROM")?;
    assert_eq!((start, offset_from), ("20200329T020000", "+0100"));
    let reconstructed_utc = jiff::Timestamp::strptime("%Y%m%dT%H%M%S%z", format!("{start}{offset_from}"))?;
    assert_eq!(reconstructed_utc.as_second(), boundary.unix_seconds());

    let zone = TimeZone::from_iana("Europe/Berlin", boundary, boundary)?;
    let output = Calendar::new().add_time_zone(zone).render()?;
    common::validate(output.as_bytes())?;
    assert_eq!(output.matches("BEGIN:DAYLIGHT").count(), 1);
    assert!(
        output.contains("DTSTART:20200329T030000\r\nTZNAME:CEST\r\nTZOFFSETTO:+0200\r\nTZOFFSETFROM:+0200")
    );
    Ok(())
}

#[test]
fn rejects_invalid_date_and_duration_formats() -> TestResult {
    for input in ["", "2026-2-01", "2026-02-29", "2026-02-01junk", "２０２６-02-01"] {
        assert!(Date::parse(input).is_err(), "{input}");
    }
    for input in ["P", "PT", "P1DT", "P1W2D", "P1M", "PT1S2M", "P٣D", "-PT-1M"] {
        assert!(Duration::parse_iso8601(input).is_err(), "{input}");
    }
    let leap_day = Date::parse("2028-02-29")?;
    assert_eq!(
        leap_day.add_duration(&Duration::from_days(1).negated())?,
        Date::new(2028, 2, 28)?
    );
    assert!(leap_day.add_duration(&Duration::from_hours(24)).is_err());
    assert_eq!(Duration::zero().negated().to_string(), "PT0S");
    assert_eq!(Duration::from_seconds(90).to_string(), "PT1M30S");
    assert_eq!(Duration::from_minutes(-15).to_string(), "-PT15M");
    Ok(())
}

#[test]
fn date_month_and_year_arithmetic_matches_php_rollover() -> TestResult {
    assert_eq!(
        Date::parse("2026-01-15")?.add_months(1)?,
        Date::parse("2026-02-15")?
    );
    assert_eq!(
        Date::parse("2026-01-31")?.add_months(1)?,
        Date::parse("2026-03-03")?
    );
    assert_eq!(
        Date::parse("2026-03-31")?.add_months(-1)?,
        Date::parse("2026-03-03")?
    );
    assert_eq!(
        Date::parse("2024-02-29")?.add_years(1)?,
        Date::parse("2025-03-01")?
    );
    assert_eq!(
        Date::parse("9999-12-01")?.add_months(1),
        Err(IcalError::InvalidDate)
    );
    assert_eq!(
        Date::parse("0000-01-01")?.add_years(i32::MIN),
        Err(IcalError::InvalidDate)
    );
    Ok(())
}

#[test]
fn recurrence_requires_dtstart_and_alarm_attendees_are_email_only_bare_addresses() -> TestResult {
    let without_start = Event::with_identity(
        UniqueIdentifier::new("no-start"),
        Timestamp::from_utc(2026, 12, 15, 0, 0, 0)?,
    )
    .with_recurrence_rule(RecurrenceRule::new(RecurrenceFrequency::Daily).with_count(2));
    assert_eq!(
        Calendar::with_events([without_start]).render(),
        Err(IcalError::InvalidRecurrenceRule)
    );

    let attendee =
        Attendee::new(EmailAddress::new("alert@example.test")?).with_display_name("Alert Recipient");
    let display_alarm = Alarm::new(
        AlarmAction::Display {
            description: "Heads up".into(),
        },
        AlarmTrigger::Relative {
            duration: Duration::from_minutes(-10),
            related_to_end: false,
        },
    )
    .add_attendee(attendee.clone());
    let email_alarm = Alarm::new(
        AlarmAction::Email {
            summary: "Heads up".into(),
            description: "Starts soon".into(),
        },
        AlarmTrigger::Absolute(Timestamp::from_utc(2026, 12, 15, 8, 50, 0)?),
    )
    .add_attendee(attendee);

    let event = Event::with_identity(
        UniqueIdentifier::new("alarm-rules"),
        Timestamp::from_utc(2026, 12, 15, 0, 0, 0)?,
    )
    .with_occurrence(SingleDay::new(Date::new(2026, 12, 15)?))
    .add_alarm(display_alarm)
    .add_alarm(email_alarm);
    let ics = Calendar::with_events([event]).render()?;
    common::validate(ics.as_bytes()).map_err(|err| format!("{err}\n{ics}"))?;
    assert_eq!(ics.matches("ATTENDEE:mailto:alert@example.test\r\n").count(), 1);
    assert!(!ics.contains("CN=Alert Recipient"));
    Ok(())
}
