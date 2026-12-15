use crate::presentation::{CalendarFactory, Property};

use super::{
    BinaryContent, Category, Date, DateTime, Duration, EmailAddress, GeographicPosition, IcalError, Member,
    RecurrenceRule, TimeZone, Timestamp, UniqueIdentifier, Uri,
};

/// Kind of calendar user (PHP `CalendarUserType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CalendarUserType {
    /// The `INDIVIDUAL` value (PHP `CalendarUserType`).
    Individual,
    /// The `GROUP` value (PHP `CalendarUserType`).
    Group,
    /// The `RESOURCE` value (PHP `CalendarUserType`).
    Resource,
    /// The `ROOM` value (PHP `CalendarUserType`).
    Room,
    /// The `UNKNOWN` value (PHP `CalendarUserType`).
    Unknown,
}

impl CalendarUserType {
    pub(crate) fn token(self) -> &'static str {
        match self {
            Self::Individual => "INDIVIDUAL",
            Self::Group => "GROUP",
            Self::Resource => "RESOURCE",
            Self::Room => "ROOM",
            Self::Unknown => "UNKNOWN",
        }
    }
}

/// Event confirmation status (PHP `EventStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventStatus {
    /// The `TENTATIVE` value (PHP `EventStatus`).
    Tentative,
    /// The `CONFIRMED` value (PHP `EventStatus`).
    Confirmed,
    /// The `CANCELLED` value (PHP `EventStatus`).
    Cancelled,
}

impl EventStatus {
    pub(crate) fn token(self) -> &'static str {
        match self {
            Self::Tentative => "TENTATIVE",
            Self::Confirmed => "CONFIRMED",
            Self::Cancelled => "CANCELLED",
        }
    }
}

/// Microsoft calendar busy status (PHP `MsBusyStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MsBusyStatus {
    /// The `FREE` value (PHP `MsBusyStatus`).
    Free,
    /// The `TENTATIVE` value (PHP `MsBusyStatus`).
    Tentative,
    /// The `BUSY` value (PHP `MsBusyStatus`).
    Busy,
    /// The `OOF` value (PHP `MsBusyStatus`).
    Oof,
}

impl MsBusyStatus {
    pub(crate) fn token(self) -> &'static str {
        match self {
            Self::Free => "FREE",
            Self::Tentative => "TENTATIVE",
            Self::Busy => "BUSY",
            Self::Oof => "OOF",
        }
    }
}

/// State of participation (PHP `ParticipationStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParticipationStatus {
    /// The `ACCEPTED` value (PHP `ParticipationStatus`).
    Accepted,
    /// The `DECLINED` value (PHP `ParticipationStatus`).
    Declined,
    /// The `TENTATIVE` value (PHP `ParticipationStatus`).
    Tentative,
    /// The `DELEGATED` value (PHP `ParticipationStatus`).
    Delegated,
    /// The `COMPLETED` value (PHP `ParticipationStatus`).
    Completed,
    /// The `NEEDS-ACTION` value (PHP `ParticipationStatus`).
    NeedsAction,
    /// The `IN-PROCESS` value (PHP `ParticipationStatus`).
    InProcess,
}

impl ParticipationStatus {
    pub(crate) fn token(self) -> &'static str {
        match self {
            Self::Accepted => "ACCEPTED",
            Self::Declined => "DECLINED",
            Self::Tentative => "TENTATIVE",
            Self::Delegated => "DELEGATED",
            Self::Completed => "COMPLETED",
            Self::NeedsAction => "NEEDS-ACTION",
            Self::InProcess => "IN-PROCESS",
        }
    }
}

/// Role of an attendee (PHP `RoleType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoleType {
    /// The `CHAIR` value (PHP `RoleType`).
    Chair,
    /// The `REQ-PARTICIPANT` value (PHP `RoleType`).
    RequiredParticipant,
    /// The `OPT-PARTICIPANT` value (PHP `RoleType`).
    OptionalParticipant,
    /// The `NON-PARTICIPANT` value (PHP `RoleType`).
    NonParticipant,
}

impl RoleType {
    pub(crate) fn token(self) -> &'static str {
        match self {
            Self::Chair => "CHAIR",
            Self::RequiredParticipant => "REQ-PARTICIPANT",
            Self::OptionalParticipant => "OPT-PARTICIPANT",
            Self::NonParticipant => "NON-PARTICIPANT",
        }
    }
}

/// Whether the event blocks time in free/busy searches (RFC 5545 `TRANSP`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Transparency {
    /// The event blocks time.
    Opaque,
    /// The event leaves time available.
    Transparent,
}

/// An all-day occurrence (PHP `SingleDay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SingleDay(pub(crate) Date);

impl SingleDay {
    /// Creates a single all-day occurrence (PHP `SingleDay::__construct`).
    pub fn new(date: Date) -> Self {
        Self(date)
    }

    /// Returns the day (PHP `SingleDay::getDate`).
    pub fn date(self) -> Date {
        self.0
    }
}

/// A range of whole days with an inclusive last day (PHP `MultiDay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiDay {
    pub(crate) first: Date,
    pub(crate) last: Date,
}

impl MultiDay {
    /// Creates a range of whole days (PHP `MultiDay::__construct`).
    pub fn new(first: Date, last: Date) -> Self {
        Self { first, last }
    }

    /// Returns the first day (PHP `MultiDay::getFirstDay`).
    pub fn first_day(self) -> Date {
        self.first
    }

    /// Returns the inclusive last day (PHP `MultiDay::getLastDay`).
    pub fn last_day(self) -> Date {
        self.last
    }
}

/// An occurrence with a start and end date-time (PHP `TimeSpan`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeSpan {
    pub(crate) begin: DateTime,
    pub(crate) end: DateTime,
}

impl TimeSpan {
    /// Creates a timed occurrence (PHP `TimeSpan::create`).
    pub fn new(begin: DateTime, end: DateTime) -> Self {
        Self { begin, end }
    }

    /// Borrows the start (PHP `TimeSpan::getBegin`).
    pub fn begin(&self) -> &DateTime {
        &self.begin
    }

    /// Borrows the end (PHP `TimeSpan::getEnd`).
    pub fn end(&self) -> &DateTime {
        &self.end
    }
}

/// The time or dates occupied by an event (PHP `Occurrence`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Occurrence {
    /// One day (PHP `SingleDay`).
    SingleDay(SingleDay),
    /// An inclusive range of days (PHP `MultiDay`).
    MultiDay(MultiDay),
    /// Start and end date-times (PHP `TimeSpan`).
    TimeSpan(TimeSpan),
}

impl From<SingleDay> for Occurrence {
    fn from(value: SingleDay) -> Self {
        Self::SingleDay(value)
    }
}

impl From<MultiDay> for Occurrence {
    fn from(value: MultiDay) -> Self {
        Self::MultiDay(value)
    }
}

impl From<TimeSpan> for Occurrence {
    fn from(value: TimeSpan) -> Self {
        Self::TimeSpan(value)
    }
}

/// An event location with optional geographic data (PHP `Location`).
#[derive(Debug, Clone, PartialEq)]
pub struct Location {
    pub(crate) text: String,
    pub(crate) title: String,
    pub(crate) geo: Option<GeographicPosition>,
}

impl Location {
    /// Sets the location text (PHP `Location::__construct`).
    pub fn new(location: impl Into<String>) -> Self {
        Self {
            text: location.into(),
            title: String::new(),
            geo: None,
        }
    }

    /// Sets the optional title (PHP `Location::__construct`).
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Adds latitude and longitude (PHP `Location::withGeographicPosition`).
    pub fn with_geographic_position(mut self, position: GeographicPosition) -> Self {
        self.geo = Some(position);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AttachmentContent {
    Uri(Uri),
    Binary(BinaryContent),
}

/// An external or embedded attachment (PHP `Attachment`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub(crate) content: AttachmentContent,
    pub(crate) mime_type: Option<String>,
}

impl Attachment {
    /// Creates a URI attachment (PHP `Attachment::__construct` with `Uri`).
    pub fn from_uri(uri: Uri) -> Self {
        Self {
            content: AttachmentContent::Uri(uri),
            mime_type: None,
        }
    }

    /// Creates an embedded attachment (PHP `Attachment::__construct` with `BinaryContent`).
    pub fn from_binary(binary: BinaryContent) -> Self {
        Self {
            content: AttachmentContent::Binary(binary),
            mime_type: None,
        }
    }

    /// Sets the media type, such as `"application/pdf"` (PHP `Attachment::__construct`).
    pub fn with_mime_type(mut self, mime_type: impl Into<String>) -> Self {
        self.mime_type = Some(mime_type.into());
        self
    }
}

/// An event organizer (PHP `Organizer`).
#[derive(Debug, Clone, PartialEq)]
pub struct Organizer {
    pub(crate) email: EmailAddress,
    pub(crate) display_name: Option<String>,
    pub(crate) directory_entry: Option<Uri>,
    pub(crate) sent_by: Option<EmailAddress>,
}

impl Organizer {
    /// Creates a organizer identified by email (PHP `Organizer::__construct`).
    pub fn new(email: EmailAddress) -> Self {
        Self {
            email,
            display_name: None,
            directory_entry: None,
            sent_by: None,
        }
    }

    /// Borrows the email address (PHP `Organizer::getEmailAddress`).
    pub fn email_address(&self) -> &EmailAddress {
        &self.email
    }

    /// Sets the display name (PHP `Organizer::__construct`).
    pub fn with_display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    /// Sets the directory entry (PHP `Organizer::__construct`).
    pub fn with_directory_entry(mut self, value: Uri) -> Self {
        self.directory_entry = Some(value);
        self
    }

    /// Sets the sent by (PHP `Organizer::__construct`).
    pub fn with_sent_by(mut self, value: EmailAddress) -> Self {
        self.sent_by = Some(value);
        self
    }
}

/// An event participant (PHP `Attendee`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attendee {
    pub(crate) email: EmailAddress,
    pub(crate) calendar_user_type: Option<CalendarUserType>,
    pub(crate) role: Option<RoleType>,
    pub(crate) participation_status: Option<ParticipationStatus>,
    pub(crate) rsvp: Option<bool>,
    pub(crate) display_name: Option<String>,
    pub(crate) dir: Option<Uri>,
    pub(crate) language: Option<String>,
    pub(crate) members: Vec<Member>,
    pub(crate) delegated_to: Vec<EmailAddress>,
    pub(crate) delegated_from: Vec<EmailAddress>,
    pub(crate) sent_by: Vec<EmailAddress>,
}

impl Attendee {
    /// Creates a attendee identified by email (PHP `Attendee::__construct`).
    pub fn new(email: EmailAddress) -> Self {
        Self {
            email,
            calendar_user_type: None,
            role: None,
            participation_status: None,
            rsvp: None,
            display_name: None,
            dir: None,
            language: None,
            members: Vec::new(),
            delegated_to: Vec::new(),
            delegated_from: Vec::new(),
            sent_by: Vec::new(),
        }
    }

    /// Borrows the email address (PHP `Attendee::getEmailAddress`).
    pub fn email_address(&self) -> &EmailAddress {
        &self.email
    }

    /// Sets the calendar user type (PHP `Attendee::setCalendarUserType`).
    pub fn with_calendar_user_type(mut self, value: CalendarUserType) -> Self {
        self.calendar_user_type = Some(value);
        self
    }

    /// Sets the role (PHP `Attendee::setRole`).
    pub fn with_role(mut self, value: RoleType) -> Self {
        self.role = Some(value);
        self
    }

    /// Sets the participation status (PHP `Attendee::setParticipationStatus`).
    pub fn with_participation_status(mut self, value: ParticipationStatus) -> Self {
        self.participation_status = Some(value);
        self
    }

    /// Sets the rsvp (PHP `Attendee::setResponseNeededFromAttendee`).
    pub fn with_response_needed(mut self, value: bool) -> Self {
        self.rsvp = Some(value);
        self
    }

    /// Sets the display name (PHP `Attendee::setDisplayName`).
    pub fn with_display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    /// Sets the dir (PHP `Attendee::setDirectoryEntryReference`).
    pub fn with_directory_entry_reference(mut self, value: Uri) -> Self {
        self.dir = Some(value);
        self
    }

    /// Sets the language (PHP `Attendee::setLanguage`).
    pub fn with_language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    /// Appends a value to members (PHP `Attendee::addMember`).
    pub fn add_member(mut self, value: Member) -> Self {
        self.members.push(value);
        self
    }

    /// Appends a value to delegated to (PHP `Attendee::addDelegatedTo`).
    pub fn add_delegated_to(mut self, value: EmailAddress) -> Self {
        self.delegated_to.push(value);
        self
    }

    /// Appends a value to delegated from (PHP `Attendee::addDelegatedFrom`).
    pub fn add_delegated_from(mut self, value: EmailAddress) -> Self {
        self.delegated_from.push(value);
        self
    }

    /// Appends a value to sent by (PHP `Attendee::addSentBy`).
    pub fn add_sent_by(mut self, value: EmailAddress) -> Self {
        self.sent_by.push(value);
        self
    }
}

/// The action performed when an alarm triggers (PHP `Alarm\\Action`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlarmAction {
    /// Plays an audio alarm (PHP `AudioAction`).
    Audio,
    /// Displays text (PHP `DisplayAction`).
    Display {
        /// Text to display (PHP `DisplayAction::getDescription`).
        description: String,
    },
    /// Sends an email (PHP `EmailAction`).
    ///
    /// RFC 5545 section 3.6.6 requires at least one recipient. Use
    /// [`Alarm::add_attendee`] to add an `ATTENDEE` property. An empty recipient list
    /// retains the PHP rendering.
    Email {
        /// Email subject (PHP `EmailAction::getSummary`).
        summary: String,
        /// Email body (PHP `EmailAction::getDescription`).
        description: String,
    },
}

/// When an alarm triggers (PHP `Alarm\\Trigger`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlarmTrigger {
    /// An offset from the occurrence (PHP `RelativeTrigger`).
    Relative {
        /// Signed offset (PHP `RelativeTrigger::getDuration`).
        duration: Duration,
        /// Whether to measure from the end (PHP `RelativeTrigger::isRelatedToEnd`).
        related_to_end: bool,
    },
    /// A fixed instant (PHP `AbsoluteDateTimeTrigger`).
    Absolute(Timestamp),
}

/// An event reminder (PHP `Alarm`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alarm {
    pub(crate) action: AlarmAction,
    pub(crate) trigger: AlarmTrigger,
    pub(crate) repeat: Option<(u32, Duration)>,
    pub(crate) attendees: Vec<Attendee>,
}

impl Alarm {
    /// Creates an alarm with an action and trigger (PHP `Alarm::__construct`).
    pub fn new(action: AlarmAction, trigger: AlarmTrigger) -> Self {
        Self {
            action,
            trigger,
            repeat: None,
            attendees: Vec::new(),
        }
    }

    /// Appends a recipient to an email alarm (RFC 5545 section 3.6.6).
    /// Only `AlarmAction::Email` emits recipients, serialized as bare `ATTENDEE:mailto:...` properties.
    /// PHP `EmailAction` has no recipient builder.
    ///
    /// ```
    /// use laravel_rust_ical_core::{Alarm, AlarmAction, AlarmTrigger, Attendee, EmailAddress, Timestamp};
    ///
    /// let alarm = Alarm::new(
    ///     AlarmAction::Email { summary: "Reminder".into(), description: "Meeting soon".into() },
    ///     AlarmTrigger::Absolute(Timestamp::from_utc(2026, 12, 15, 9, 0, 0)?),
    /// ).add_attendee(Attendee::new(EmailAddress::new("guest@example.test")?));
    /// # Ok::<(), laravel_rust_ical_core::IcalError>(())
    /// ```
    pub fn add_attendee(mut self, attendee: Attendee) -> Self {
        self.attendees.push(attendee);
        self
    }

    /// Replaces the recipients of an email alarm, for example `alarm.with_attendees([recipient])`.
    /// Only `AlarmAction::Email` emits recipients, serialized as bare `ATTENDEE:mailto:...` properties.
    /// PHP `EmailAction` has no recipient builder.
    pub fn with_attendees(mut self, attendees: impl IntoIterator<Item = Attendee>) -> Self {
        self.attendees = attendees.into_iter().collect();
        self
    }

    /// Sets the repeat count and interval (PHP `Alarm::withRepeat`).
    pub fn with_repeat(mut self, count: u32, interval: Duration) -> Self {
        self.repeat = Some((count, interval));
        self
    }

    /// Clears the repeat settings (PHP `Alarm::withoutRepeat`).
    pub fn without_repeat(mut self) -> Self {
        self.repeat = None;
        self
    }
}

/// An iCalendar event (PHP `Event`).
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub(crate) uid: UniqueIdentifier,
    pub(crate) stamp: Timestamp,
    pub(crate) last_modified: Option<Timestamp>,
    pub(crate) summary: Option<String>,
    pub(crate) description: Option<String>,
    pub(crate) html_description: Option<String>,
    pub(crate) url: Option<Uri>,
    pub(crate) location: Option<Location>,
    pub(crate) organizer: Option<Organizer>,
    pub(crate) status: Option<EventStatus>,
    pub(crate) ms_busy_status: Option<MsBusyStatus>,
    pub(crate) occurrence: Option<Occurrence>,
    pub(crate) transparency: Option<Transparency>,
    pub(crate) recurrence: Option<RecurrenceRule>,
    pub(crate) attendees: Vec<Attendee>,
    pub(crate) categories: Vec<Category>,
    pub(crate) attachments: Vec<Attachment>,
    pub(crate) alarms: Vec<Alarm>,
    pub(crate) custom: Vec<Property>,
}

impl Event {
    /// Generates an identifier and stamps the event with the current time (PHP `Event::__construct`).
    pub fn new() -> Result<Self, IcalError> {
        Ok(Self::with_identity(UniqueIdentifier::random()?, Timestamp::now()))
    }

    /// Creates an event with an explicit identifier and stamp (PHP `Event::__construct` and `Event::touch`).
    pub fn with_identity(uid: UniqueIdentifier, stamp: Timestamp) -> Self {
        Self {
            uid,
            stamp,
            last_modified: None,
            summary: None,
            description: None,
            html_description: None,
            url: None,
            location: None,
            organizer: None,
            status: None,
            ms_busy_status: None,
            occurrence: None,
            transparency: None,
            recurrence: None,
            attendees: Vec::new(),
            categories: Vec::new(),
            attachments: Vec::new(),
            alarms: Vec::new(),
            custom: Vec::new(),
        }
    }

    /// Replaces the identifier (PHP `Event::__construct`).
    pub fn with_unique_identifier(mut self, uid: UniqueIdentifier) -> Self {
        self.uid = uid;
        self
    }

    /// Replaces the event stamp (PHP `Event::touch`).
    pub fn touch(mut self, stamp: Timestamp) -> Self {
        self.stamp = stamp;
        self
    }

    /// Sets the last modified (PHP `Event::setLastModified`).
    pub fn with_last_modified(mut self, value: Timestamp) -> Self {
        self.last_modified = Some(value);
        self
    }

    /// Clears the value (PHP `Event::setLastModified(null)`), for example `builder.unset_last_modified()`.
    pub fn unset_last_modified(mut self) -> Self {
        self.last_modified = None;
        self
    }

    /// Sets the summary (PHP `Event::setSummary`).
    pub fn with_summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    /// Clears the summary (PHP `Event::unsetSummary`).
    pub fn unset_summary(mut self) -> Self {
        self.summary = None;
        self
    }

    /// Sets the description (PHP `Event::setDescription`).
    pub fn with_description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Clears the description (PHP `Event::unsetDescription`).
    pub fn unset_description(mut self) -> Self {
        self.description = None;
        self
    }

    /// Sets the html description (PHP `Event::setHtmlDescription`).
    pub fn with_html_description(mut self, value: impl Into<String>) -> Self {
        self.html_description = Some(value.into());
        self
    }

    /// Clears the html description (PHP `Event::unsetHtmlDescription`).
    pub fn unset_html_description(mut self) -> Self {
        self.html_description = None;
        self
    }

    /// Sets the url (PHP `Event::setUrl`).
    pub fn with_url(mut self, value: Uri) -> Self {
        self.url = Some(value);
        self
    }

    /// Clears the url (PHP `Event::unsetUrl`).
    pub fn unset_url(mut self) -> Self {
        self.url = None;
        self
    }

    /// Sets the location (PHP `Event::setLocation`).
    pub fn with_location(mut self, value: Location) -> Self {
        self.location = Some(value);
        self
    }

    /// Clears the location (PHP `Event::setLocation`).
    pub fn unset_location(mut self) -> Self {
        self.location = None;
        self
    }

    /// Sets the organizer (PHP `Event::setOrganizer`).
    pub fn with_organizer(mut self, value: Organizer) -> Self {
        self.organizer = Some(value);
        self
    }

    /// Clears the organizer (PHP `Event::setOrganizer`).
    pub fn unset_organizer(mut self) -> Self {
        self.organizer = None;
        self
    }

    /// Sets the status (PHP `Event::setStatus`).
    pub fn with_status(mut self, value: EventStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Clears the status (PHP `Event::unsetStatus`).
    pub fn unset_status(mut self) -> Self {
        self.status = None;
        self
    }

    /// Sets the ms busy status (PHP `Event::setMsBusyStatus`).
    pub fn with_ms_busy_status(mut self, value: MsBusyStatus) -> Self {
        self.ms_busy_status = Some(value);
        self
    }

    /// Clears the ms busy status (PHP `Event::unsetMsBusyStatus`).
    pub fn unset_ms_busy_status(mut self) -> Self {
        self.ms_busy_status = None;
        self
    }

    /// Sets an occurrence (PHP `Event::setOccurrence`).
    pub fn with_occurrence(mut self, occurrence: impl Into<Occurrence>) -> Self {
        self.occurrence = Some(occurrence.into());
        self
    }

    /// Appends a value to attendees (PHP `Event::addAttendee`).
    pub fn add_attendee(mut self, value: Attendee) -> Self {
        self.attendees.push(value);
        self
    }

    /// Appends a value to categories (PHP `Event::addCategory`).
    pub fn add_category(mut self, value: Category) -> Self {
        self.categories.push(value);
        self
    }

    /// Appends a value to attachments (PHP `Event::addAttachment`).
    pub fn add_attachment(mut self, value: Attachment) -> Self {
        self.attachments.push(value);
        self
    }

    /// Appends a value to alarms (PHP `Event::addAlarm`).
    pub fn add_alarm(mut self, value: Alarm) -> Self {
        self.alarms.push(value);
        self
    }

    /// Replaces the attendees (PHP `Event::setAttendees`).
    pub fn with_attendees(mut self, values: impl IntoIterator<Item = Attendee>) -> Self {
        self.attendees = values.into_iter().collect();
        self
    }

    /// Replaces the categories (PHP `Event::setCategories`).
    pub fn with_categories(mut self, values: impl IntoIterator<Item = Category>) -> Self {
        self.categories = values.into_iter().collect();
        self
    }

    /// Sets the RFC 5545 `TRANSP` property.
    pub fn with_transparency(mut self, transparency: Transparency) -> Self {
        self.transparency = Some(transparency);
        self
    }

    /// Sets the RFC 5545 `RRULE` property.
    pub fn with_recurrence_rule(mut self, rule: RecurrenceRule) -> Self {
        self.recurrence = Some(rule);
        self
    }

    /// Appends a property after the standard event properties.
    pub fn add_custom_property(mut self, property: Property) -> Self {
        self.custom.push(property);
        self
    }
}

/// An iCalendar collection (PHP `Calendar`).
#[derive(Debug, Clone, PartialEq)]
pub struct Calendar {
    pub(crate) events: Vec<Event>,
    pub(crate) prodid: String,
    pub(crate) cal_name: Option<String>,
    pub(crate) cal_description: Option<String>,
    pub(crate) published_ttl: Option<Duration>,
    pub(crate) time_zones: Vec<TimeZone>,
    pub(crate) custom: Vec<Property>,
}

impl Calendar {
    /// Creates an empty calendar with the PHP `Calendar::__construct` defaults.
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            prodid: "-//eluceo/ical//2.0/EN".into(),
            cal_name: None,
            cal_description: None,
            published_ttl: None,
            time_zones: Vec::new(),
            custom: Vec::new(),
        }
    }

    /// Creates a calendar from an event iterator (PHP `Calendar::__construct`).
    pub fn with_events(events: impl IntoIterator<Item = Event>) -> Self {
        Self {
            events: events.into_iter().collect(),
            ..Self::new()
        }
    }

    /// Appends a value to events (PHP `Calendar::addEvent`).
    pub fn add_event(mut self, value: Event) -> Self {
        self.events.push(value);
        self
    }

    /// Replaces the product identifier (PHP `Calendar::setProductIdentifier`).
    pub fn with_product_identifier(mut self, value: impl Into<String>) -> Self {
        self.prodid = value.into();
        self
    }

    /// Sets the cal name (PHP `Calendar::setCalName`).
    pub fn with_cal_name(mut self, value: impl Into<String>) -> Self {
        self.cal_name = Some(value.into());
        self
    }

    /// Sets the cal description (PHP `Calendar::setCalDescription`).
    pub fn with_cal_description(mut self, value: impl Into<String>) -> Self {
        self.cal_description = Some(value.into());
        self
    }

    /// Sets the published ttl (PHP `Calendar::setPublishedTTL`).
    pub fn with_published_ttl(mut self, value: Duration) -> Self {
        self.published_ttl = Some(value);
        self
    }

    /// Clears the value (PHP `Calendar::setPublishedTTL(null)`), for example `builder.unset_published_ttl()`.
    pub fn unset_published_ttl(mut self) -> Self {
        self.published_ttl = None;
        self
    }

    /// Appends a value to time zones (PHP `Calendar::addTimeZone`).
    pub fn add_time_zone(mut self, value: TimeZone) -> Self {
        self.time_zones.push(value);
        self
    }

    /// Appends a property after the standard calendar properties.
    pub fn add_custom_property(mut self, property: Property) -> Self {
        self.custom.push(property);
        self
    }

    /// Renders the calendar (PHP `CalendarFactory::createCalendar` followed by its string conversion).
    pub fn render(&self) -> Result<String, IcalError> {
        CalendarFactory::create_calendar(self)?.render()
    }
}

impl Default for Calendar {
    fn default() -> Self {
        Self::new()
    }
}
