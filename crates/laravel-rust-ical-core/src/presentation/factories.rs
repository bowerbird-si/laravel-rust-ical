use crate::{
    Alarm, AlarmAction, AlarmTrigger, Attachment, Attendee, Calendar, EmailAddress, Event, IcalError,
    Location, Occurrence, Organizer, TimeZone, TimeZoneTransitionType, Transparency,
    domain::AttachmentContent,
};

use super::{Component, ContentLine, DateTimeValueKind, Parameter, Property, UtcOffset, Value};

fn text(value: impl Into<String>) -> Value {
    Value::Text(value.into())
}

fn property(name: &'static str, value: Value) -> Property {
    Property::known(name, value, Vec::new())
}

fn parameter(name: &'static str, value: impl Into<String>) -> Parameter {
    Parameter::known(name, text(value))
}

fn push_text(properties: &mut Vec<Property>, name: &'static str, value: Option<&str>) {
    if let Some(value) = value {
        properties.push(property(name, text(value)));
    }
}

fn push_parameter(parameters: &mut Vec<Parameter>, name: &'static str, value: Option<&str>) {
    if let Some(value) = value {
        parameters.push(parameter(name, value));
    }
}

/// Builds `VCALENDAR` components (PHP `CalendarFactory`).
pub struct CalendarFactory;

impl CalendarFactory {
    /// Builds a calendar from its stored events (PHP `CalendarFactory::createCalendar`).
    pub fn create_calendar(calendar: &Calendar) -> Result<Component, IcalError> {
        Self::from_event_refs(calendar, &calendar.events)
    }

    /// Builds a calendar from an event iterator (PHP `CalendarFactory` with `EventsGenerator`).
    /// The iterator supplies the events for this render and is consumed once.
    pub fn create_calendar_from_events(
        calendar: &Calendar,
        events: impl IntoIterator<Item = Event>,
    ) -> Result<Component, IcalError> {
        let components = events
            .into_iter()
            .map(|event| EventFactory::create_component(&event))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::finish(calendar, components))
    }

    /// Renders events one at a time into the calendar string (PHP `CalendarFactory` with `EventsGenerator`).
    pub fn render_calendar_from_events(
        calendar: &Calendar,
        events: impl IntoIterator<Item = Event>,
    ) -> Result<String, IcalError> {
        let mut result = String::new();
        ContentLine::new("BEGIN:VCALENDAR")?.append_to(&mut result);
        for property in Self::properties(calendar) {
            ContentLine::new(property.render()?)?.append_to(&mut result);
        }
        for event in events {
            EventFactory::create_component(&event)?.append_to(&mut result)?;
        }
        for zone in &calendar.time_zones {
            TimeZoneFactory::create_component(zone).append_to(&mut result)?;
        }
        ContentLine::new("END:VCALENDAR")?.append_to(&mut result);
        Ok(result)
    }

    fn from_event_refs<'a>(
        calendar: &Calendar,
        events: impl IntoIterator<Item = &'a Event>,
    ) -> Result<Component, IcalError> {
        let components = events
            .into_iter()
            .map(EventFactory::create_component)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::finish(calendar, components))
    }

    fn finish(calendar: &Calendar, mut components: Vec<Component>) -> Component {
        components.extend(calendar.time_zones.iter().map(TimeZoneFactory::create_component));
        Component::known("VCALENDAR", Self::properties(calendar), components)
    }

    fn properties(calendar: &Calendar) -> Vec<Property> {
        let mut properties = vec![
            property("PRODID", text(&calendar.prodid)),
            property("VERSION", text("2.0")),
            property("CALSCALE", text("GREGORIAN")),
        ];
        push_text(&mut properties, "X-WR-CALNAME", calendar.cal_name.as_deref());
        push_text(
            &mut properties,
            "X-WR-CALDESC",
            calendar.cal_description.as_deref(),
        );
        if let Some(ttl) = calendar.published_ttl {
            properties.push(property("X-PUBLISHED-TTL", Value::Duration(ttl)));
        }
        properties.extend_from_slice(&calendar.custom);
        properties
    }
}

/// Builds `VEVENT` components (PHP `EventFactory`).
pub struct EventFactory;

impl EventFactory {
    /// Builds a component with ordered properties and alarms (PHP `EventFactory::createComponent`).
    pub fn create_component(event: &Event) -> Result<Component, IcalError> {
        let mut properties = vec![
            property("UID", text(event.uid.as_str())),
            property("DTSTAMP", Value::DateTime(event.stamp.into())),
        ];
        if let Some(modified) = event.last_modified {
            properties.push(property("LAST-MODIFIED", Value::DateTime(modified.into())));
        }
        push_text(&mut properties, "SUMMARY", event.summary.as_deref());
        push_text(&mut properties, "DESCRIPTION", event.description.as_deref());
        if let Some(html) = &event.html_description {
            properties.push(Property::known(
                "X-ALT-DESC",
                text(html),
                vec![parameter("FMTTYPE", "text/html")],
            ));
        }
        if let Some(url) = &event.url {
            properties.push(property("URL", Value::Uri(url.clone())));
        }
        if let Some(occurrence) = &event.occurrence {
            add_occurrence(&mut properties, occurrence)?;
        }
        if let Some(location) = &event.location {
            add_location(&mut properties, location);
        }
        if let Some(organizer) = &event.organizer {
            properties.push(organizer_property(organizer));
        }
        properties.extend(event.attendees.iter().map(AttendeeFactory::create_property));
        if !event.categories.is_empty() {
            properties.push(property(
                "CATEGORIES",
                Value::List(
                    event
                        .categories
                        .iter()
                        .map(|category| text(category.as_str()))
                        .collect(),
                ),
            ));
        }
        push_text(
            &mut properties,
            "STATUS",
            event.status.map(|status| status.token()),
        );
        if let Some(status) = event.ms_busy_status {
            properties.push(property("X-MICROSOFT-CDO-BUSYSTATUS", text(status.token())));
            properties.push(property("X-MICROSOFT-CDO-INTENDEDSTATUS", text(status.token())));
        }
        properties.extend(event.attachments.iter().map(attachment_property));
        if let Some(transparency) = event.transparency {
            properties.push(property(
                "TRANSP",
                text(match transparency {
                    Transparency::Opaque => "OPAQUE",
                    Transparency::Transparent => "TRANSPARENT",
                }),
            ));
        }
        if let Some(rule) = &event.recurrence {
            let Some(occurrence) = &event.occurrence else {
                return Err(IcalError::InvalidRecurrenceRule);
            };
            rule.validate_occurrence(occurrence)?;
            properties.push(property("RRULE", Value::Raw(rule.render()?)));
        }
        properties.extend_from_slice(&event.custom);
        let alarms = event.alarms.iter().map(AlarmFactory::create_component).collect();
        Ok(Component::known("VEVENT", properties, alarms))
    }
}

fn add_occurrence(properties: &mut Vec<Property>, occurrence: &Occurrence) -> Result<(), IcalError> {
    let all_day = |name, date| Property::known(name, Value::Date(date), vec![parameter("VALUE", "DATE")]);
    match occurrence {
        Occurrence::SingleDay(day) => properties.push(all_day("DTSTART", day.date())),
        Occurrence::MultiDay(range) => {
            properties.push(all_day("DTSTART", range.first_day()));
            properties.push(all_day("DTEND", range.last_day().add_days(1)?));
        }
        Occurrence::TimeSpan(span) => {
            properties.push(DateTimeFactory::known_property(
                "DTSTART",
                span.begin().clone().into(),
            ));
            properties.push(DateTimeFactory::known_property(
                "DTEND",
                span.end().clone().into(),
            ));
        }
    }
    Ok(())
}

fn add_location(properties: &mut Vec<Property>, location: &Location) {
    properties.push(property("LOCATION", text(&location.text)));
    if let Some(geo) = location.geo {
        properties.push(property("GEO", Value::Geo(geo)));
        properties.push(Property::known(
            "X-APPLE-STRUCTURED-LOCATION",
            Value::AppleLocationGeo(geo),
            vec![
                parameter("VALUE", "URI"),
                parameter("X-ADDRESS", &location.text),
                Parameter::known("X-APPLE-RADIUS", Value::Integer(49)),
                parameter("X-TITLE", &location.title),
            ],
        ));
    }
}

fn organizer_property(organizer: &Organizer) -> Property {
    let mut parameters = Vec::new();
    push_parameter(&mut parameters, "CN", organizer.display_name.as_deref());
    if let Some(uri) = &organizer.directory_entry {
        parameters.push(Parameter::known("DIR", Value::QuotedUri(uri.clone())));
    }
    if let Some(email) = &organizer.sent_by {
        parameters.push(Parameter::known("SENT-BY", Value::QuotedUri(email.to_uri())));
    }
    Property::known("ORGANIZER", Value::Uri(organizer.email.to_uri()), parameters)
}

fn attachment_property(attachment: &Attachment) -> Property {
    let mut parameters = Vec::new();
    push_parameter(&mut parameters, "FMTTYPE", attachment.mime_type.as_deref());
    let value = match &attachment.content {
        AttachmentContent::Uri(uri) => Value::Uri(uri.clone()),
        AttachmentContent::Binary(binary) => {
            parameters.push(parameter("ENCODING", "BASE64"));
            parameters.push(parameter("VALUE", "BINARY"));
            Value::Binary(binary.clone())
        }
    };
    Property::known("ATTACH", value, parameters)
}

/// Builds `ATTENDEE` properties (PHP `AttendeeFactory`).
pub struct AttendeeFactory;

impl AttendeeFactory {
    /// Builds an attendee with ordered parameters (PHP `AttendeeFactory::createProperty`).
    pub fn create_property(attendee: &Attendee) -> Property {
        let mut parameters = Vec::new();
        push_parameter(
            &mut parameters,
            "CUTYPE",
            attendee.calendar_user_type.map(|value| value.token()),
        );
        add_addresses(
            &mut parameters,
            "MEMBER",
            attendee.members.iter().map(crate::Member::email_address),
        );
        push_parameter(&mut parameters, "ROLE", attendee.role.map(|value| value.token()));
        push_parameter(
            &mut parameters,
            "PARTSTAT",
            attendee.participation_status.map(|value| value.token()),
        );
        if attendee.rsvp == Some(true) {
            parameters.push(Parameter::known("RSVP", Value::Boolean(true)));
        }
        add_addresses(&mut parameters, "DELEGATED-TO", &attendee.delegated_to);
        add_addresses(&mut parameters, "DELEGATED-FROM", &attendee.delegated_from);
        add_addresses(&mut parameters, "SENT-BY", &attendee.sent_by);
        push_parameter(&mut parameters, "CN", attendee.display_name.as_deref());
        if let Some(uri) = &attendee.dir {
            parameters.push(Parameter::known("DIR", Value::QuotedUri(uri.clone())));
        }
        push_parameter(&mut parameters, "LANGUAGE", attendee.language.as_deref());
        Property::known("ATTENDEE", Value::Uri(attendee.email.to_uri()), parameters)
    }
}

fn add_addresses<'a>(
    parameters: &mut Vec<Parameter>,
    name: &'static str,
    addresses: impl IntoIterator<Item = &'a EmailAddress>,
) {
    let values: Vec<_> = addresses
        .into_iter()
        .map(|email| Value::QuotedUri(email.to_uri()))
        .collect();
    if !values.is_empty() {
        parameters.push(Parameter::known(name, Value::List(values)));
    }
}

/// Builds `VALARM` components (PHP `AlarmFactory`).
pub struct AlarmFactory;

impl AlarmFactory {
    /// Builds the action, trigger, repeat and attendee properties (PHP `AlarmFactory::createComponent`).
    pub fn create_component(alarm: &Alarm) -> Component {
        let mut properties = match &alarm.action {
            AlarmAction::Audio => vec![property("ACTION", text("AUDIO"))],
            AlarmAction::Display { description } => vec![
                property("ACTION", text("DISPLAY")),
                property("DESCRIPTION", text(description)),
            ],
            AlarmAction::Email { summary, description } => vec![
                property("ACTION", text("EMAIL")),
                property("SUMMARY", text(summary)),
                property("DESCRIPTION", text(description)),
            ],
        };
        properties.push(match alarm.trigger {
            AlarmTrigger::Relative {
                duration,
                related_to_end,
            } => Property::known(
                "TRIGGER",
                Value::Duration(duration),
                if related_to_end {
                    vec![parameter("RELATED", "END")]
                } else {
                    Vec::new()
                },
            ),
            AlarmTrigger::Absolute(timestamp) => Property::known(
                "TRIGGER",
                Value::DateTime(timestamp.into()),
                vec![parameter("VALUE", "DATE-TIME")],
            ),
        });
        if let Some((count, duration)) = alarm.repeat {
            properties.push(property("REPEAT", Value::Integer(i64::from(count))));
            properties.push(property("DURATION", Value::Duration(duration)));
        }
        if matches!(alarm.action, AlarmAction::Email { .. }) {
            properties.extend(
                alarm
                    .attendees
                    .iter()
                    .map(|attendee| property("ATTENDEE", Value::Uri(attendee.email_address().to_uri()))),
            );
        }
        Component::known("VALARM", properties, Vec::new())
    }
}

/// Builds `VTIMEZONE` components (PHP `TimeZoneFactory`).
pub struct TimeZoneFactory;

impl TimeZoneFactory {
    /// Builds a timezone and its observances (PHP `TimeZoneFactory::createComponents`).
    pub fn create_component(zone: &TimeZone) -> Component {
        let transitions = zone
            .transitions
            .iter()
            .map(|transition| {
                let name = match transition.kind {
                    TimeZoneTransitionType::Standard => "STANDARD",
                    TimeZoneTransitionType::Daylight => "DAYLIGHT",
                };
                Component::known(
                    name,
                    vec![
                        DateTimeFactory::known_property("DTSTART", transition.from.clone().into()),
                        property("TZNAME", text(&transition.name)),
                        property(
                            "TZOFFSETTO",
                            Value::UtcOffset(UtcOffset::from_seconds(transition.offset_to)),
                        ),
                        property(
                            "TZOFFSETFROM",
                            Value::UtcOffset(UtcOffset::from_seconds(transition.offset_from)),
                        ),
                    ],
                    Vec::new(),
                )
            })
            .collect();
        Component::known("VTIMEZONE", vec![property("TZID", text(&zone.tzid))], transitions)
    }
}

/// Builds a property with a date-time value and an optional `TZID` (PHP `DateTimeFactory`).
pub struct DateTimeFactory;

impl DateTimeFactory {
    /// Creates a property such as `DTSTART` from a wall-clock time or instant
    /// (PHP `DateTimeFactory::createProperty`).
    pub fn create_property(name: &str, value: impl Into<DateTimeValueKind>) -> Result<Property, IcalError> {
        let value = value.into();
        let parameters = Self::parameters(&value);
        Property::new(name, Value::DateTime(value), parameters)
    }

    fn known_property(name: &'static str, value: DateTimeValueKind) -> Property {
        let parameters = Self::parameters(&value);
        Property::known(name, Value::DateTime(value), parameters)
    }

    fn parameters(value: &DateTimeValueKind) -> Vec<Parameter> {
        value
            .tzid()
            .map(|tzid| parameter("TZID", tzid))
            .into_iter()
            .collect()
    }
}
