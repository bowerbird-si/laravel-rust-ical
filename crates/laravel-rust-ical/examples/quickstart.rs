//! Builds a meeting calendar for a download and an email attachment.

use laravel_rust_ical::{
    AdapterError, Calendar, CalendarLaravelExt, DateTime, EmailAddress, Event, Location, Organizer, TimeSpan,
};

fn main() -> Result<(), AdapterError> {
    let organizer =
        Organizer::new(EmailAddress::new("organizer@example.com")?).with_display_name("Jane Van Placeholder");
    let meeting = Event::new()?
        .with_summary("Project planning")
        .with_location(Location::new("Conference Room 3B"))
        .with_organizer(organizer)
        .with_occurrence(TimeSpan::new(
            DateTime::utc(2027, 1, 26, 9, 0, 0)?,
            DateTime::utc(2027, 1, 26, 10, 0, 0)?,
        ));
    let calendar = Calendar::with_events([meeting]);

    let ics = calendar.render()?;
    let _response = calendar.to_download_response("project-planning.ics")?;
    let _attachment = calendar.to_mail_attachment("project-planning.ics")?;
    print!("{ics}");

    Ok(())
}
