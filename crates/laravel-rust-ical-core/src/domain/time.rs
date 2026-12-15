use std::fmt;

use jiff::{Span, civil, tz};

use super::IcalError;

/// A Gregorian date without a time (PHP `Date`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(civil::Date);

impl Date {
    /// Creates a date such as `Date::new(2028, 2, 29)` (PHP `Date::__construct`).
    pub fn new(year: i16, month: u8, day: u8) -> Result<Self, IcalError> {
        if year < 0 {
            return Err(IcalError::InvalidDate);
        }
        civil::Date::new(year, month as i8, day as i8)
            .map(Self)
            .map_err(|_| IcalError::InvalidDate)
    }

    /// Parses a date written as `YYYY-MM-DD` (PHP `Date::__construct`).
    pub fn parse(input: &str) -> Result<Self, IcalError> {
        let bytes = input.as_bytes();
        if bytes.len() != 10
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || !bytes
                .iter()
                .enumerate()
                .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
        {
            return Err(IcalError::InvalidDate);
        }
        input
            .parse::<civil::Date>()
            .map(Self)
            .map_err(|_| IcalError::InvalidDate)
    }

    /// Adds signed calendar days (PHP `Date::add`).
    pub fn add_days(self, days: i64) -> Result<Self, IcalError> {
        let span = Span::new().try_days(days).map_err(|_| IcalError::InvalidDate)?;
        let result = self.0.checked_add(span).map_err(|_| IcalError::InvalidDate)?;
        Self::new(result.year(), result.month() as u8, result.day() as u8)
    }

    /// Adds signed calendar months (PHP `Date::add` with a month interval).
    ///
    /// Days beyond the end of the target month roll into the next month, as in PHP.
    ///
    /// ```
    /// use laravel_rust_ical_core::Date;
    ///
    /// assert_eq!(Date::new(2026, 1, 15)?.add_months(1)?, Date::new(2026, 2, 15)?);
    /// # Ok::<(), laravel_rust_ical_core::IcalError>(())
    /// ```
    pub fn add_months(self, months: i32) -> Result<Self, IcalError> {
        self.shift_months(i64::from(months))
    }

    /// Adds signed calendar years (PHP `Date::add` with a year interval).
    ///
    /// February 29 rolls into March 1 when the target year is not a leap year.
    ///
    /// ```
    /// use laravel_rust_ical_core::Date;
    ///
    /// assert_eq!(Date::new(2024, 2, 29)?.add_years(1)?, Date::new(2025, 3, 1)?);
    /// # Ok::<(), laravel_rust_ical_core::IcalError>(())
    /// ```
    pub fn add_years(self, years: i32) -> Result<Self, IcalError> {
        self.shift_months(i64::from(years) * 12)
    }

    fn shift_months(self, months: i64) -> Result<Self, IcalError> {
        let target = i64::from(self.year()) * 12 + i64::from(self.month()) - 1 + months;
        let year = i16::try_from(target.div_euclid(12)).map_err(|_| IcalError::InvalidDate)?;
        let month = (target.rem_euclid(12) + 1) as u8;
        Self::new(year, month, 1)?.add_days(i64::from(self.day()) - 1)
    }

    /// Adds a day-based interval (PHP `Date::add`). Any nonzero time component is rejected.
    pub fn add_duration(self, duration: &Duration) -> Result<Self, IcalError> {
        if duration.has_time_components() {
            return Err(IcalError::InvalidDuration);
        }
        let days =
            i64::try_from(duration.total_seconds / SECONDS_PER_DAY).map_err(|_| IcalError::InvalidDate)?;
        self.add_days(days)
    }

    /// Returns the year from the PHP `Date` value.
    pub fn year(self) -> i16 {
        self.0.year()
    }

    /// Returns the month from the PHP `Date` value.
    pub fn month(self) -> u8 {
        self.0.month() as u8
    }

    /// Returns the day of the month from the PHP `Date` value.
    pub fn day(self) -> u8 {
        self.0.day() as u8
    }
}

const SECONDS_PER_DAY: i128 = 86_400;

/// A signed interval in days, hours, minutes and seconds (PHP `DateInterval`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Duration {
    total_seconds: i128,
    has_time_components: bool,
}

impl Duration {
    /// Creates a zero interval (PHP `new DateInterval('PT0S')`).
    pub fn zero() -> Self {
        Self::from_seconds(0)
    }

    /// Creates a signed number of calendar days (PHP `DateInterval`).
    pub fn from_days(days: i64) -> Self {
        Self {
            total_seconds: i128::from(days) * SECONDS_PER_DAY,
            has_time_components: false,
        }
    }

    /// Creates a signed number of hours (PHP `DateInterval`).
    pub fn from_hours(hours: i64) -> Self {
        Self::from_clock_seconds(i128::from(hours) * 3_600)
    }

    /// Creates a signed number of minutes (PHP `DateInterval`).
    pub fn from_minutes(minutes: i64) -> Self {
        Self::from_clock_seconds(i128::from(minutes) * 60)
    }

    /// Creates a signed number of seconds (PHP `DateInterval`).
    pub fn from_seconds(seconds: i64) -> Self {
        Self::from_clock_seconds(i128::from(seconds))
    }

    fn from_clock_seconds(total_seconds: i128) -> Self {
        Self {
            total_seconds,
            has_time_components: total_seconds != 0,
        }
    }

    /// Creates an interval from unsigned parts and a sign (PHP `DateInterval`).
    pub fn from_dhms(negative: bool, days: u64, hours: u64, minutes: u64, seconds: u64) -> Self {
        let clock = i128::from(hours) * 3_600 + i128::from(minutes) * 60 + i128::from(seconds);
        let total_seconds = i128::from(days) * SECONDS_PER_DAY + clock;
        Self {
            total_seconds: if negative { -total_seconds } else { total_seconds },
            has_time_components: clock != 0,
        }
    }

    /// Parses RFC 5545's ISO 8601 subset, such as `P1W` or `-PT15M` (PHP `DateInterval`).
    pub fn parse_iso8601(input: &str) -> Result<Self, IcalError> {
        let (negative, unsigned) = match input.as_bytes().first() {
            Some(b'-') => (true, &input[1..]),
            Some(b'+') => (false, &input[1..]),
            _ => (false, input),
        };
        let parts = unsigned.strip_prefix('P').ok_or(IcalError::InvalidDuration)?;
        if let Some(weeks) = parts.strip_suffix('W') {
            let days = i128::from(parse_units(weeks)?) * 7 * SECONDS_PER_DAY;
            return Ok(Self {
                total_seconds: if negative { -days } else { days },
                has_time_components: false,
            });
        }
        let (date, time) = parts
            .split_once('T')
            .map_or((parts, None), |(date, time)| (date, Some(time)));
        if time == Some("") || (date.is_empty() && time.is_none()) {
            return Err(IcalError::InvalidDuration);
        }
        let days = if date.is_empty() {
            0
        } else {
            parse_units(date.strip_suffix('D').ok_or(IcalError::InvalidDuration)?)?
        };
        let mut rest = time.unwrap_or_default();
        let hours = take_unit(&mut rest, 'H')?;
        let minutes = take_unit(&mut rest, 'M')?;
        let seconds = take_unit(&mut rest, 'S')?;
        if !rest.is_empty() {
            return Err(IcalError::InvalidDuration);
        }
        Ok(Self::from_dhms(negative, days, hours, minutes, seconds))
    }

    /// Returns the interval with the opposite sign (PHP `DateInterval::$invert`).
    pub fn negated(self) -> Self {
        Self {
            total_seconds: -self.total_seconds,
            ..self
        }
    }

    /// Reports whether a nonzero time part was supplied (PHP `DateInterval`).
    pub fn has_time_components(self) -> bool {
        self.has_time_components
    }

    /// Reports whether the interval is negative (PHP `DateInterval::$invert`).
    pub fn is_negative(self) -> bool {
        self.total_seconds < 0
    }

    /// Returns the absolute number of normalized days (PHP `DurationValue`).
    pub fn days(self) -> u128 {
        self.total_seconds.unsigned_abs() / SECONDS_PER_DAY as u128
    }

    /// Returns the normalized hours within a day (PHP `DurationValue`).
    pub fn hours(self) -> u8 {
        (self.total_seconds.unsigned_abs() / 3_600 % 24) as u8
    }

    /// Returns the normalized minutes within an hour (PHP `DurationValue`).
    pub fn minutes(self) -> u8 {
        (self.total_seconds.unsigned_abs() / 60 % 60) as u8
    }

    /// Returns the normalized seconds within a minute (PHP `DurationValue`).
    pub fn seconds(self) -> u8 {
        (self.total_seconds.unsigned_abs() % 60) as u8
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.total_seconds == 0 {
            return formatter.write_str("PT0S");
        }
        if self.is_negative() {
            formatter.write_str("-")?;
        }
        formatter.write_str("P")?;
        if self.days() != 0 {
            write!(formatter, "{}D", self.days())?;
        }
        let (hours, minutes, seconds) = (self.hours(), self.minutes(), self.seconds());
        let parts = [(hours, 'H'), (minutes, 'M'), (seconds, 'S')];
        if parts.iter().any(|&(number, _)| number != 0) {
            formatter.write_str("T")?;
            for (number, unit) in parts {
                if number != 0 || (unit == 'M' && hours != 0 && seconds != 0) {
                    write!(formatter, "{number}{unit}")?;
                }
            }
        }
        Ok(())
    }
}

fn parse_units(input: &str) -> Result<u64, IcalError> {
    if !input.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(IcalError::InvalidDuration);
    }
    input.parse().map_err(|_| IcalError::InvalidDuration)
}

fn take_unit(rest: &mut &str, unit: char) -> Result<u64, IcalError> {
    let Some((number, remainder)) = rest.split_once(unit) else {
        return Ok(0);
    };
    let number = parse_units(number)?;
    *rest = remainder;
    Ok(number)
}

fn civil_datetime(
    year: i16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
) -> Result<civil::DateTime, IcalError> {
    if year < 0 {
        return Err(IcalError::InvalidDateTime);
    }
    civil::DateTime::new(
        year,
        month as i8,
        day as i8,
        hour as i8,
        minute as i8,
        second as i8,
        0,
    )
    .map_err(|_| IcalError::InvalidDateTime)
}

fn components(datetime: civil::DateTime) -> (i16, u8, u8, u8, u8, u8) {
    (
        datetime.year(),
        datetime.month() as u8,
        datetime.day() as u8,
        datetime.hour() as u8,
        datetime.minute() as u8,
        datetime.second() as u8,
    )
}

/// A UTC instant rendered at whole-second precision (PHP `Timestamp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(jiff::Timestamp);

impl Timestamp {
    /// Reads the current instant (PHP `Timestamp` created from the current PHP time).
    pub fn now() -> Self {
        Self(jiff::Timestamp::now())
    }

    /// Creates an instant from UTC components (PHP `Timestamp::__construct`).
    pub fn from_utc(
        year: i16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, IcalError> {
        let datetime = civil_datetime(year, month, day, hour, minute, second)?;
        tz::TimeZone::UTC
            .to_timestamp(datetime)
            .map(Self)
            .map_err(|_| IcalError::InvalidDateTime)
    }

    /// Creates an instant from Unix seconds (PHP `Timestamp::__construct`).
    pub fn from_unix_seconds(seconds: i64) -> Result<Self, IcalError> {
        let timestamp = jiff::Timestamp::from_second(seconds).map_err(|_| IcalError::InvalidDateTime)?;
        if tz::TimeZone::UTC.to_datetime(timestamp).year() < 0 {
            return Err(IcalError::InvalidDateTime);
        }
        Ok(Self(timestamp))
    }

    /// Converts local wall time in an IANA zone to a UTC instant (PHP `Timestamp::__construct`).
    ///
    /// For an ambiguous time the earlier instant is selected. For a skipped time
    /// the pre-transition offset is used, moving forward by the gap.
    pub fn from_local_in_timezone(
        year: i16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        tzid: &str,
    ) -> Result<Self, IcalError> {
        let datetime = civil_datetime(year, month, day, hour, minute, second)?;
        let zone = tz::TimeZone::get(tzid).map_err(|_| IcalError::InvalidTimeZone)?;
        let timestamp = zone
            .to_timestamp(datetime)
            .map_err(|_| IcalError::InvalidDateTime)?;
        Self::from_unix_seconds(timestamp.as_second())
    }

    /// Returns Unix seconds from the PHP `Timestamp` value.
    pub fn unix_seconds(self) -> i64 {
        self.0.as_second()
    }

    /// Returns UTC year, month, day, hour, minute and second (PHP `Timestamp::getDateTime`).
    pub fn utc_components(self) -> (i16, u8, u8, u8, u8, u8) {
        components(tz::TimeZone::UTC.to_datetime(self.0))
    }
}

/// A wall-clock date-time with optional timezone (PHP `DateTime`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DateTime {
    datetime: civil::DateTime,
    tzid: Option<String>,
}

impl DateTime {
    /// Creates a floating time, like PHP `DateTime` with `applyTimeZone: false`.
    pub fn floating(
        year: i16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, IcalError> {
        Ok(Self {
            datetime: civil_datetime(year, month, day, hour, minute, second)?,
            tzid: None,
        })
    }

    /// Creates a UTC wall-clock time, like PHP `DateTime` with timezone application enabled.
    pub fn utc(year: i16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Result<Self, IcalError> {
        Self::in_timezone(year, month, day, hour, minute, second, "UTC")
    }

    /// Associates wall time with an IANA or calendar-defined zone (PHP `DateTime`).
    pub fn in_timezone(
        year: i16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        tzid: impl Into<String>,
    ) -> Result<Self, IcalError> {
        let tzid = tzid.into();
        if tzid.trim().is_empty() || tzid.chars().any(char::is_control) {
            return Err(IcalError::InvalidTimeZone);
        }
        Ok(Self {
            datetime: civil_datetime(year, month, day, hour, minute, second)?,
            tzid: Some(tzid),
        })
    }

    /// Reports whether a zone is set (PHP `DateTime::hasDateTimeZone`).
    pub fn has_time_zone(&self) -> bool {
        self.tzid.is_some()
    }

    /// Reports whether the zone is explicitly UTC (PHP `DateTimeValue`).
    pub fn is_utc(&self) -> bool {
        self.time_zone_id() == Some("UTC")
    }

    /// Borrows the zone identifier, when present (PHP `DateTime::getDateTimeZone`).
    pub fn time_zone_id(&self) -> Option<&str> {
        self.tzid.as_deref()
    }

    /// Returns wall-clock components (PHP `DateTime::getDateTime`).
    pub fn components(&self) -> (i16, u8, u8, u8, u8, u8) {
        components(self.datetime)
    }
}

/// Timezone observance type (PHP `TimeZoneTransitionType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TimeZoneTransitionType {
    /// Standard time (PHP `STANDARD`).
    Standard,
    /// Daylight time (PHP `DAYLIGHT`).
    Daylight,
}

/// A timezone observance starting at a wall-clock time (PHP `TimeZoneTransition`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZoneTransition {
    pub(crate) kind: TimeZoneTransitionType,
    pub(crate) from: DateTime,
    pub(crate) offset_from: i32,
    pub(crate) offset_to: i32,
    pub(crate) name: String,
}

impl TimeZoneTransition {
    /// Creates an observance with offsets specified in seconds (PHP `TimeZoneTransition::__construct`).
    pub fn new(
        kind: TimeZoneTransitionType,
        mut from: DateTime,
        offset_from: i32,
        offset_to: i32,
        name: impl Into<String>,
    ) -> Self {
        from.tzid = None;
        Self {
            kind,
            from,
            offset_from,
            offset_to,
            name: name.into(),
        }
    }
}

/// An iCalendar timezone definition (PHP `TimeZone`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZone {
    pub(crate) tzid: String,
    pub(crate) transitions: Vec<TimeZoneTransition>,
}

impl TimeZone {
    /// Creates an empty definition for an identifier (PHP `TimeZone::__construct`).
    pub fn new(tzid: impl Into<String>) -> Self {
        Self {
            tzid: tzid.into(),
            transitions: Vec::new(),
        }
    }

    /// Appends an observance (PHP `TimeZone::addTransition`).
    pub fn add_transition(mut self, transition: TimeZoneTransition) -> Self {
        self.transitions.push(transition);
        self
    }

    /// Replaces the observances (PHP `TimeZone::setTransitions`).
    pub fn with_transitions(mut self, transitions: impl IntoIterator<Item = TimeZoneTransition>) -> Self {
        self.transitions = transitions.into_iter().collect();
        self
    }

    /// Adds the initial state at `begin` and transitions strictly between `begin` and `end`
    /// (PHP `TimeZone::createFromPhpDateTimeZone`).
    ///
    /// Each observance expresses its start in local time using its `TZOFFSETFROM`.
    pub fn from_iana(tzid: &str, begin: Timestamp, end: Timestamp) -> Result<Self, IcalError> {
        if end.unix_seconds() < begin.unix_seconds() {
            return Err(IcalError::InvalidTimeZone);
        }
        let zone = tz::TimeZone::get(tzid).map_err(|_| IcalError::InvalidTimeZone)?;
        let start =
            jiff::Timestamp::from_second(begin.unix_seconds()).map_err(|_| IcalError::InvalidDateTime)?;
        let observances = zone
            .following(start)
            .map(|transition| transition.timestamp())
            .take_while(|timestamp| timestamp.as_second() < end.unix_seconds());
        let transitions = std::iter::once(start)
            .chain(observances)
            .map(|timestamp| {
                let info = zone.to_offset_info(timestamp);
                let offset_from = if timestamp == start {
                    info.offset()
                } else {
                    let before = jiff::Timestamp::from_second(timestamp.as_second() - 1)
                        .map_err(|_| IcalError::InvalidDateTime)?;
                    zone.to_offset(before)
                };
                let kind = if info.dst().is_dst() {
                    TimeZoneTransitionType::Daylight
                } else {
                    TimeZoneTransitionType::Standard
                };
                let datetime = offset_from.to_datetime(timestamp);
                if datetime.year() < 0 {
                    return Err(IcalError::InvalidDateTime);
                }
                Ok(TimeZoneTransition::new(
                    kind,
                    DateTime { datetime, tzid: None },
                    offset_from.seconds(),
                    info.offset().seconds(),
                    info.abbreviation(),
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::new(tzid).with_transitions(transitions))
    }
}
