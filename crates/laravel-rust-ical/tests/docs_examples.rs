//! Compiled verification tests for code examples in `docs/` and `docs/home.toml`.

use laravel::mail::Message;
use laravel_rust_ical::presentation::{CalendarFactory, Property, Value};
use laravel_rust_ical::{
    AdapterError, Alarm, AlarmAction, AlarmTrigger, Attendee, Calendar, CalendarLaravelExt, CalendarResponse,
    CalendarUserType, Date, DateTime, Duration, EmailAddress, Event, GeographicPosition, IcalError,
    IcalMethod, Location, MultiDay, Organizer, ParticipationStatus, RecurrenceFrequency, RecurrenceRule,
    RoleType, SingleDay, TimeSpan, TimeZone, Timestamp, Transparency, UniqueIdentifier, Weekday,
};

#[test]
fn getting_started_and_home_examples_compile_and_render() -> Result<(), AdapterError> {
    let event = Event::new()?
        .with_summary("Quarterly release")
        .with_occurrence(SingleDay::new(Date::new(2027, 3, 15)?));
    let response = Calendar::with_events([event]).to_download_response("quarterly-release.ics")?;
    assert_eq!(response.headers()["content-type"], "text/calendar; charset=utf-8");

    let invite_event = Event::new()?
        .with_summary("Launch readiness")
        .with_occurrence(SingleDay::new(Date::new(2027, 5, 20)?));
    let invite_calendar = Calendar::with_events([invite_event]).add_custom_property(Property::new(
        "METHOD",
        Value::Text("REQUEST".into()),
        Vec::new(),
    )?);
    let attachment = invite_calendar.to_mail_attachment_with_method("invite.ics", IcalMethod::Request)?;
    assert_eq!(
        attachment.mime_type(),
        "text/calendar; charset=utf-8; method=REQUEST"
    );
    let _message = Message::new()
        .subject("Launch readiness invite")
        .attach(attachment);

    Ok(())
}

#[test]
fn calendars_events_and_timezones_examples_work() -> Result<(), IcalError> {
    let begin = Timestamp::from_local_in_timezone(2027, 1, 1, 0, 0, 0, "Europe/Berlin")?;
    let end = Timestamp::from_local_in_timezone(2028, 1, 1, 0, 0, 0, "Europe/Berlin")?;
    let berlin = TimeZone::from_iana("Europe/Berlin", begin, end)?;

    let location = Location::new("100 Main Plaza")
        .with_title("Example HQ")
        .with_geographic_position(GeographicPosition::new(52.520008, 13.404954)?);
    let organizer =
        Organizer::new(EmailAddress::new("jane@example.com")?).with_display_name("Jane Van Placeholder");
    let attendee = Attendee::new(EmailAddress::new("alice@example.com")?)
        .with_calendar_user_type(CalendarUserType::Individual)
        .with_role(RoleType::RequiredParticipant)
        .with_participation_status(ParticipationStatus::NeedsAction)
        .with_response_needed(true)
        .with_display_name("Alice Example")
        .with_language("en-US");
    let alarm = Alarm::new(
        AlarmAction::Display {
            description: "Engineering sync in 10 minutes".into(),
        },
        AlarmTrigger::Relative {
            duration: Duration::from_minutes(10).negated(),
            related_to_end: false,
        },
    )
    .with_repeat(2, Duration::from_minutes(5));
    let rule = RecurrenceRule::new(RecurrenceFrequency::Weekly)
        .with_by_day([Weekday::Monday, Weekday::Wednesday])
        .with_count(10);

    let event = Event::new()?
        .with_unique_identifier(UniqueIdentifier::new("fixture-event-1"))
        .touch(Timestamp::from_utc(2027, 1, 10, 12, 0, 0)?)
        .with_summary("Engineering sync")
        .with_location(location)
        .with_organizer(organizer)
        .add_attendee(attendee)
        .with_occurrence(TimeSpan::new(
            DateTime::in_timezone(2027, 3, 1, 10, 0, 0, "Europe/Berlin")?,
            DateTime::in_timezone(2027, 3, 1, 10, 30, 0, "Europe/Berlin")?,
        ))
        .with_recurrence_rule(rule)
        .with_transparency(Transparency::Opaque)
        .add_alarm(alarm);

    let ics = Calendar::with_events([event])
        .with_product_identifier("-//example.org/team//1.0/EN")
        .with_cal_name("Team Schedule")
        .with_cal_description("Shared engineering milestones")
        .with_published_ttl(Duration::from_hours(1))
        .add_time_zone(berlin)
        .render()?;

    assert!(ics.contains("BEGIN:VTIMEZONE\r\n"));
    assert!(ics.contains("RRULE:FREQ=WEEKLY;COUNT=10;BYDAY=MO,WE\r\n"));
    assert!(ics.contains("TRANSP:OPAQUE\r\n"));
    assert!(ics.contains("BEGIN:VALARM\r\n"));
    Ok(())
}

#[test]
fn cookbook_recipes_compile_and_verify_outputs() -> Result<(), AdapterError> {
    let cal = Calendar::with_events([Event::new()?
        .with_summary("Annual Systems Conference")
        .with_occurrence(MultiDay::new(Date::new(2027, 9, 14)?, Date::new(2027, 9, 16)?))]);
    let download = CalendarResponse::download(&cal, "roadmap-révision.ics")?.into_response();
    assert!(
        download.headers()["content-disposition"]
            .to_str()
            .unwrap()
            .contains("filename*=UTF-8''roadmap-r%C3%A9vision.ics")
    );
    let ics = cal.render()?;
    assert!(ics.contains("DTSTART;VALUE=DATE:20270914\r\n"));
    assert!(ics.contains("DTEND;VALUE=DATE:20270917\r\n"));

    let template = Calendar::new()
        .with_product_identifier("-//example.org/feed//1.0/EN")
        .with_cal_name("Daily Releases");
    let stamp = Timestamp::from_utc(2027, 1, 1, 8, 0, 0)?;
    let stream_events = (1u8..=3)
        .map(|day| {
            Ok(
                Event::with_identity(UniqueIdentifier::new(format!("release-{day}")), stamp)
                    .with_summary(format!("Release window {day}"))
                    .with_occurrence(SingleDay::new(Date::new(2027, 1, day)?)),
            )
        })
        .collect::<Result<Vec<_>, IcalError>>()?;
    let stream_ics = CalendarFactory::render_calendar_from_events(&template, stream_events)?;
    assert!(stream_ics.contains("UID:release-1\r\n"));
    assert!(stream_ics.contains("UID:release-3\r\n"));
    Ok(())
}
