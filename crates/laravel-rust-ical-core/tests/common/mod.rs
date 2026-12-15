#![allow(missing_docs)]

use base64::{Engine as _, engine::general_purpose::STANDARD};

type ParseResult<T> = Result<T, String>;

#[derive(Debug, PartialEq, Eq)]
pub struct Parameter<'a> {
    pub name: &'a str,
    pub values: Vec<&'a str>,
    quoted: Vec<bool>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Line<'a> {
    pub name: &'a str,
    pub parameters: Vec<Parameter<'a>>,
    pub value: &'a str,
}

impl Line<'_> {
    fn parameter(&self, name: &str) -> Option<&str> {
        self.parameters
            .iter()
            .find(|parameter| parameter.name.eq_ignore_ascii_case(name))
            .and_then(|parameter| parameter.values.first().copied())
    }
}

pub fn unfold(input: &[u8]) -> ParseResult<Vec<String>> {
    let source = std::str::from_utf8(input).map_err(|error| error.to_string())?;
    if source.is_empty() || !source.ends_with("\r\n") {
        return Err("missing CRLF terminator".into());
    }
    let mut lines: Vec<String> = Vec::new();
    for physical in source[..source.len() - 2].split("\r\n") {
        if physical.is_empty() || physical.len() > 75 || physical.contains(['\r', '\n']) {
            return Err("invalid physical line".into());
        }
        if let Some(continuation) = physical.strip_prefix([' ', '\t']) {
            let previous = lines.last_mut().ok_or("orphaned continuation")?;
            previous.push_str(continuation);
        } else {
            lines.push(physical.to_owned());
        }
    }
    Ok(lines)
}

fn token(input: &str) -> (&str, &str) {
    let end = input
        .find(|ch: char| !ch.is_ascii_alphanumeric() && ch != '-')
        .unwrap_or(input.len());
    input.split_at(end)
}

pub fn parse_line(input: &str) -> ParseResult<Line<'_>> {
    if input.bytes().any(|byte| byte.is_ascii_control() && byte != b'\t') {
        return Err("control character in content line".into());
    }
    let (name, mut rest) = token(input);
    if name.is_empty() {
        return Err("missing property name".into());
    }
    let mut parameters = Vec::new();
    while let Some(tail) = rest.strip_prefix(';') {
        let (param_name, after_name) = token(tail);
        if param_name.is_empty() {
            return Err("missing parameter name".into());
        }
        rest = after_name
            .strip_prefix('=')
            .ok_or("missing parameter equals sign")?;
        let mut values = Vec::new();
        let mut quoted = Vec::new();
        loop {
            let is_quoted = rest.starts_with('"');
            if let Some(tail) = rest.strip_prefix('"') {
                let (value, remaining) = tail.split_once('"').ok_or("unclosed quoted parameter")?;
                values.push(value);
                rest = remaining;
            } else {
                let end = rest.find([';', ':', ',']).unwrap_or(rest.len());
                let (value, remaining) = rest.split_at(end);
                if value.contains('"') {
                    return Err("quote in unquoted parameter".into());
                }
                values.push(value);
                rest = remaining;
            }
            quoted.push(is_quoted);
            if let Some(remaining) = rest.strip_prefix(',') {
                rest = remaining;
            } else {
                break;
            }
        }
        parameters.push(Parameter {
            name: param_name,
            values,
            quoted,
        });
    }
    let value = rest.strip_prefix(':').ok_or("missing property value delimiter")?;
    let line = Line {
        name,
        parameters,
        value,
    };
    validate_value(&line)?;
    Ok(line)
}

pub fn validate(input: &[u8]) -> ParseResult<()> {
    let lines = unfold(input)?;
    let mut root = None;
    let mut stack: Vec<Component<'_>> = Vec::new();
    for line in &lines {
        let line = parse_line(line)?;
        if line.name.eq_ignore_ascii_case("BEGIN") || line.name.eq_ignore_ascii_case("END") {
            if !line.parameters.is_empty() || line.value.is_empty() || !token(line.value).1.is_empty() {
                return Err("invalid component boundary".into());
            }
            if line.name.eq_ignore_ascii_case("BEGIN") {
                stack.push(Component {
                    name: line.value,
                    properties: Vec::new(),
                    children: Vec::new(),
                });
                continue;
            }
            let component = stack.pop().ok_or("unexpected END")?;
            if !component.name.eq_ignore_ascii_case(line.value) {
                return Err("mismatched END".into());
            }
            if let Some(parent) = stack.last_mut() {
                parent.children.push(component);
            } else if root.replace(component).is_some() {
                return Err("multiple top-level components".into());
            }
        } else {
            stack
                .last_mut()
                .ok_or("property outside component")?
                .properties
                .push(line);
        }
    }
    if !stack.is_empty() {
        return Err("unclosed component".into());
    }
    root.ok_or("missing component")?.validate()
}

struct Component<'a> {
    name: &'a str,
    properties: Vec<Line<'a>>,
    children: Vec<Component<'a>>,
}

impl<'a> Component<'a> {
    fn lookup(&self, name: &str) -> Option<&str> {
        self.properties
            .iter()
            .find(|line| line.name.eq_ignore_ascii_case(name))
            .map(|line| line.value)
    }

    fn required_property(&self, name: &str) -> ParseResult<&Line<'a>> {
        let mut matches = self
            .properties
            .iter()
            .filter(|line| line.name.eq_ignore_ascii_case(name));
        let property = matches
            .next()
            .ok_or_else(|| format!("{} requires {name}", self.name))?;
        if matches.next().is_some() {
            return Err(format!("{} repeats {name}", self.name));
        }
        Ok(property)
    }

    fn require(&self, name: &str) -> ParseResult<&str> {
        Ok(self.required_property(name)?.value)
    }

    fn validate(&self) -> ParseResult<()> {
        match self.name.to_ascii_uppercase().as_str() {
            "VCALENDAR" => {
                self.require("PRODID")?;
                if self.require("VERSION")? != "2.0" {
                    return Err("invalid VERSION".into());
                }
            }
            "VEVENT" => {
                self.require("UID")?;
                self.require("DTSTAMP")?;
                if self.lookup("RRULE").is_some() && self.lookup("DTSTART").is_none() {
                    return Err("VEVENT with RRULE requires DTSTART".into());
                }
            }
            "VTIMEZONE" => {
                self.require("TZID")?;
                if !self.children.iter().any(|child| {
                    child.name.eq_ignore_ascii_case("STANDARD") || child.name.eq_ignore_ascii_case("DAYLIGHT")
                }) {
                    return Err("VTIMEZONE requires STANDARD or DAYLIGHT".into());
                }
            }
            "STANDARD" | "DAYLIGHT" => {
                let start = self.required_property("DTSTART")?;
                if start.value.len() != 15 || start.parameter("TZID").is_some() {
                    return Err("observance start must be local".into());
                }
                self.require("TZOFFSETFROM")?;
                self.require("TZOFFSETTO")?;
            }
            "VALARM" => {
                self.require("TRIGGER")?;
                match self.require("ACTION")?.to_ascii_uppercase().as_str() {
                    "AUDIO" => {
                        if self.lookup("ATTENDEE").is_some() {
                            return Err("AUDIO VALARM forbids ATTENDEE".into());
                        }
                    }
                    "DISPLAY" => {
                        self.require("DESCRIPTION")?;
                        if self.lookup("ATTENDEE").is_some() {
                            return Err("DISPLAY VALARM forbids ATTENDEE".into());
                        }
                    }
                    "EMAIL" => {
                        self.require("DESCRIPTION")?;
                        self.require("SUMMARY")?;
                        let attendees: Vec<_> = self
                            .properties
                            .iter()
                            .filter(|line| line.name.eq_ignore_ascii_case("ATTENDEE"))
                            .collect();
                        if attendees.is_empty() {
                            return Err("EMAIL VALARM requires ATTENDEE".into());
                        }
                        if attendees.iter().any(|line| !line.parameters.is_empty()) {
                            return Err("EMAIL VALARM ATTENDEE must be a bare calendar address".into());
                        }
                    }
                    _ => {}
                }
                match (self.lookup("REPEAT"), self.lookup("DURATION")) {
                    (Some(_), Some(_)) => {
                        self.require("REPEAT")?;
                        self.require("DURATION")?;
                    }
                    (None, None) => {}
                    _ => return Err("REPEAT and DURATION must occur together".into()),
                }
            }
            _ => {}
        }
        self.children.iter().try_for_each(Self::validate)
    }
}

fn validate_value(line: &Line<'_>) -> ParseResult<()> {
    for parameter in &line.parameters {
        match parameter.name.to_ascii_uppercase().as_str() {
            "DIR" | "SENT-BY" | "MEMBER" | "DELEGATED-TO" | "DELEGATED-FROM" => {
                if !parameter.quoted.iter().all(|quoted| *quoted)
                    || !parameter.values.iter().all(|value| uri(value))
                {
                    return Err(format!("{} requires quoted URIs", parameter.name));
                }
            }
            "RSVP" if parameter.values.len() != 1 || !boolean(parameter.values[0]) => {
                return Err("invalid RSVP".into());
            }
            _ => {}
        }
    }
    let name = line.name.to_ascii_uppercase();
    let value = line.value;
    let kind = line.parameter("VALUE").map(str::to_ascii_uppercase);
    let tzid = line.parameter("TZID").is_some();
    let valid = match (name.as_str(), kind.as_deref()) {
        ("DTSTAMP" | "LAST-MODIFIED" | "CREATED", _) | ("TRIGGER", Some("DATE-TIME")) => {
            !tzid && value.ends_with(['Z', 'z']) && date_time(value)
        }
        (_, Some("DATE")) => !tzid && value.split(',').all(date),
        ("DTSTART" | "DTEND" | "RECURRENCE-ID", _) | (_, Some("DATE-TIME")) => value
            .split(',')
            .all(|value| date_time(value) && !(tzid && value.ends_with(['Z', 'z']))),
        ("TZOFFSETFROM" | "TZOFFSETTO", _) | (_, Some("UTC-OFFSET")) => utc_offset(value),
        ("TRIGGER" | "DURATION" | "X-PUBLISHED-TTL", _) | (_, Some("DURATION")) => {
            !tzid && value.split(',').all(duration)
        }
        ("GEO", _) => value
            .split_once(';')
            .is_some_and(|(lat, lon)| float_in_range(lat, 90.) && float_in_range(lon, 180.)),
        (_, Some("BOOLEAN")) => value.split(',').all(boolean),
        ("REPEAT" | "SEQUENCE" | "PRIORITY", _) | (_, Some("INTEGER")) => value.split(',').all(integer),
        (_, Some("BINARY")) => {
            line.parameter("ENCODING")
                .is_some_and(|encoding| encoding.eq_ignore_ascii_case("BASE64"))
                && STANDARD.decode(value).is_ok()
        }
        ("ATTACH" | "ATTENDEE" | "ORGANIZER" | "URL", _) | (_, Some("URI")) => uri(value),
        ("TRANSP", _) => value.eq_ignore_ascii_case("OPAQUE") || value.eq_ignore_ascii_case("TRANSPARENT"),
        _ => true,
    };
    if valid {
        Ok(())
    } else {
        Err(format!("invalid {} value: {value}", line.name))
    }
}

fn digits(value: &[u8]) -> bool {
    !value.is_empty() && value.iter().all(u8::is_ascii_digit)
}

fn decimal(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .fold(0, |number, digit| number * 10 + u32::from(digit - b'0'))
}

fn date(value: &str) -> bool {
    let value = value.as_bytes();
    if value.len() != 8 || !digits(value) {
        return false;
    }
    let year = decimal(&value[..4]);
    let month = decimal(&value[4..6]);
    let day = decimal(&value[6..]);
    let end = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100)) => 29,
        2 => 28,
        _ => return false,
    };
    (1..=end).contains(&day)
}

fn date_time(value: &str) -> bool {
    let (day, time) = value
        .split_once('T')
        .or_else(|| value.split_once('t'))
        .unwrap_or_default();
    let time = time.strip_suffix(['Z', 'z']).unwrap_or(time).as_bytes();
    date(day)
        && time.len() == 6
        && digits(time)
        && decimal(&time[..2]) < 24
        && decimal(&time[2..4]) < 60
        && decimal(&time[4..]) <= 60
}

fn utc_offset(value: &str) -> bool {
    let Some(offset) = value.strip_prefix(['+', '-']) else {
        return false;
    };
    let bytes = offset.as_bytes();
    matches!(bytes.len(), 4 | 6)
        && digits(bytes)
        && decimal(&bytes[..2]) < 24
        && decimal(&bytes[2..4]) < 60
        && (bytes.len() == 4 || decimal(&bytes[4..]) < 60)
        && !(value.starts_with('-') && decimal(bytes) == 0)
}

fn duration(value: &str) -> bool {
    let value = value
        .strip_prefix(['+', '-'])
        .unwrap_or(value)
        .to_ascii_uppercase();
    let Some(value) = value.strip_prefix('P') else {
        return false;
    };
    if let Some(weeks) = value.strip_suffix('W') {
        return digits(weeks.as_bytes());
    }
    let (date, time) = value
        .split_once('T')
        .map_or((value, None), |(date, time)| (date, Some(time)));
    let day_valid = date.strip_suffix('D').is_some_and(|days| digits(days.as_bytes()));
    match time {
        None => day_valid,
        Some(clock) if date.is_empty() || day_valid => {
            let (after_hours, hours) = duration_part(clock, 'H');
            let (after_minutes, minutes) = duration_part(after_hours, 'M');
            let (after_seconds, seconds) = duration_part(after_minutes, 'S');
            after_seconds.is_empty() && (hours || minutes || seconds) && !(hours && seconds && !minutes)
        }
        Some(_) => false,
    }
}

fn duration_part(value: &str, unit: char) -> (&str, bool) {
    match value.split_once(unit) {
        Some((digits_part, rest)) if digits(digits_part.as_bytes()) => (rest, true),
        _ => (value, false),
    }
}

fn float_in_range(value: &str, bound: f64) -> bool {
    let value = value.strip_prefix(['+', '-']).unwrap_or(value);
    let syntax = value.split_once('.').map_or_else(
        || digits(value.as_bytes()),
        |(whole, fraction)| digits(whole.as_bytes()) && digits(fraction.as_bytes()),
    );
    syntax && value.parse::<f64>().is_ok_and(|value| value <= bound)
}

fn boolean(value: &str) -> bool {
    value.eq_ignore_ascii_case("TRUE") || value.eq_ignore_ascii_case("FALSE")
}

fn integer(value: &str) -> bool {
    digits(value.strip_prefix(['+', '-']).unwrap_or(value).as_bytes()) && value.parse::<i32>().is_ok()
}

fn uri(value: &str) -> bool {
    value.split_once(':').is_some_and(|(scheme, rest)| {
        scheme.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            && scheme
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"+.-".contains(&byte))
            && !rest.is_empty()
            && !rest
                .chars()
                .any(|ch| ch.is_control() || ch.is_whitespace() || matches!(ch, '"' | '<' | '>'))
    })
}
