//! Framework-free iCalendar generation following PHP's `eluceo/ical`.
//!
//! ```
//! use laravel_rust_ical_core::{Calendar, Date, Event, SingleDay};
//!
//! let event = Event::new()?
//!     .with_summary("Planning meeting")
//!     .with_occurrence(SingleDay::new(Date::new(2026, 12, 15)?));
//! let ics = Calendar::with_events([event]).render()?;
//! assert!(ics.contains("DTSTART;VALUE=DATE:20261215\r\n"));
//! # Ok::<(), laravel_rust_ical_core::IcalError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod domain;
pub mod presentation;

pub use domain::*;
