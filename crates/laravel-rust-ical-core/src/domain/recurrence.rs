use crate::presentation::{DateTimeValueKind, Value};

use super::{Date, DateTime, IcalError, Occurrence, Timestamp};

/// RFC 5545 recurrence frequency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecurrenceFrequency {
    /// Repeats every second.
    Secondly,
    /// Repeats every minute.
    Minutely,
    /// Repeats every hour.
    Hourly,
    /// Repeats every day.
    Daily,
    /// Repeats every week.
    Weekly,
    /// Repeats every month.
    Monthly,
    /// Repeats every year.
    Yearly,
}

impl RecurrenceFrequency {
    fn token(self) -> &'static str {
        match self {
            Self::Secondly => "SECONDLY",
            Self::Minutely => "MINUTELY",
            Self::Hourly => "HOURLY",
            Self::Daily => "DAILY",
            Self::Weekly => "WEEKLY",
            Self::Monthly => "MONTHLY",
            Self::Yearly => "YEARLY",
        }
    }
}

/// A day of the week for RFC 5545 recurrence rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Weekday {
    /// Monday (`MO`).
    Monday,
    /// Tuesday (`TU`).
    Tuesday,
    /// Wednesday (`WE`).
    Wednesday,
    /// Thursday (`TH`).
    Thursday,
    /// Friday (`FR`).
    Friday,
    /// Saturday (`SA`).
    Saturday,
    /// Sunday (`SU`).
    Sunday,
}

impl Weekday {
    fn token(self) -> &'static str {
        match self {
            Self::Monday => "MO",
            Self::Tuesday => "TU",
            Self::Wednesday => "WE",
            Self::Thursday => "TH",
            Self::Friday => "FR",
            Self::Saturday => "SA",
            Self::Sunday => "SU",
        }
    }
}

/// A builder for the supported parts of an RFC 5545 recurrence rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurrenceRule {
    frequency: RecurrenceFrequency,
    interval: Option<u32>,
    count: Option<u32>,
    until: Option<RecurrenceEnd>,
    by_day: Vec<Weekday>,
    by_month: Vec<u8>,
    by_month_day: Vec<i8>,
    week_start: Option<Weekday>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RecurrenceEnd {
    Date(Date),
    Timestamp(Timestamp),
    Local(DateTime),
}

impl RecurrenceRule {
    /// Creates a rule with the required frequency.
    pub fn new(frequency: RecurrenceFrequency) -> Self {
        Self {
            frequency,
            interval: None,
            count: None,
            until: None,
            by_day: Vec::new(),
            by_month: Vec::new(),
            by_month_day: Vec::new(),
            week_start: None,
        }
    }

    /// Sets a positive interval between occurrences.
    pub fn with_interval(mut self, interval: u32) -> Self {
        self.interval = Some(interval);
        self
    }

    /// Limits the series to a positive number of occurrences.
    pub fn with_count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }

    /// Sets the inclusive end as a UTC instant.
    pub fn with_until(mut self, until: Timestamp) -> Self {
        self.until = Some(RecurrenceEnd::Timestamp(until));
        self
    }

    /// Sets the inclusive end of an all-day series.
    pub fn with_until_date(mut self, until: Date) -> Self {
        self.until = Some(RecurrenceEnd::Date(until));
        self
    }

    /// Sets the inclusive end of a floating series, using a floating date-time.
    pub fn with_until_local(mut self, until: DateTime) -> Self {
        self.until = Some(RecurrenceEnd::Local(until));
        self
    }

    /// Filters by weekday, for example `[Weekday::Monday, Weekday::Wednesday]`.
    pub fn with_by_day(mut self, days: impl IntoIterator<Item = Weekday>) -> Self {
        self.by_day = days.into_iter().collect();
        self
    }

    /// Filters by month, from 1 through 12.
    pub fn with_by_month(mut self, months: impl IntoIterator<Item = u8>) -> Self {
        self.by_month = months.into_iter().collect();
        self
    }

    /// Filters by month day, using negative numbers to count from the end.
    pub fn with_by_month_day(mut self, days: impl IntoIterator<Item = i8>) -> Self {
        self.by_month_day = days.into_iter().collect();
        self
    }

    /// Sets the first weekday for recurrence calculations.
    pub fn with_week_start(mut self, day: Weekday) -> Self {
        self.week_start = Some(day);
        self
    }

    pub(crate) fn validate_occurrence(&self, occurrence: &Occurrence) -> Result<(), IcalError> {
        let compatible = match (&self.until, occurrence) {
            (None, _) => true,
            (Some(RecurrenceEnd::Date(_)), Occurrence::SingleDay(_) | Occurrence::MultiDay(_)) => true,
            (Some(RecurrenceEnd::Timestamp(_)), Occurrence::TimeSpan(span)) => span.begin().has_time_zone(),
            (Some(RecurrenceEnd::Local(_)), Occurrence::TimeSpan(span)) => !span.begin().has_time_zone(),
            _ => false,
        };
        if compatible {
            Ok(())
        } else {
            Err(IcalError::InvalidRecurrenceRule)
        }
    }

    /// Validates the parts and produces an RFC 5545 `RRULE` value.
    pub fn render(&self) -> Result<String, IcalError> {
        if self
            .interval
            .is_some_and(|value| value == 0 || value > i32::MAX as u32)
            || self
                .count
                .is_some_and(|value| value == 0 || value > i32::MAX as u32)
            || (self.count.is_some() && self.until.is_some())
            || self.by_month.iter().any(|month| !(1..=12).contains(month))
            || self
                .by_month_day
                .iter()
                .any(|day| *day == 0 || !(-31..=31).contains(day))
            || (self.frequency == RecurrenceFrequency::Weekly && !self.by_month_day.is_empty())
            || matches!(&self.until, Some(RecurrenceEnd::Local(until)) if until.has_time_zone())
        {
            return Err(IcalError::InvalidRecurrenceRule);
        }
        let mut parts = vec![format!("FREQ={}", self.frequency.token())];
        if let Some(interval) = self.interval {
            parts.push(format!("INTERVAL={interval}"));
        }
        if let Some(count) = self.count {
            parts.push(format!("COUNT={count}"));
        }
        if let Some(until) = &self.until {
            let value = match until {
                RecurrenceEnd::Date(date) => Value::Date(*date),
                RecurrenceEnd::Timestamp(timestamp) => Value::DateTime((*timestamp).into()),
                RecurrenceEnd::Local(local) => Value::DateTime(DateTimeValueKind::from(local.clone())),
            };
            parts.push(format!("UNTIL={}", value.render()?));
        }
        append_list(
            &mut parts,
            "BYDAY",
            self.by_day.iter().map(|day| day.token().to_owned()),
        );
        append_list(
            &mut parts,
            "BYMONTH",
            self.by_month.iter().map(ToString::to_string),
        );
        append_list(
            &mut parts,
            "BYMONTHDAY",
            self.by_month_day.iter().map(ToString::to_string),
        );
        if let Some(day) = self.week_start {
            parts.push(format!("WKST={}", day.token()));
        }
        Ok(parts.join(";"))
    }
}

fn append_list(parts: &mut Vec<String>, name: &str, values: impl Iterator<Item = String>) {
    let values = values.collect::<Vec<_>>();
    if !values.is_empty() {
        parts.push(format!("{name}={}", values.join(",")));
    }
}
