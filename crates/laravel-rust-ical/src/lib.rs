//! Rust port of eluceo/ical: fluent RFC 5545 iCalendar generation for Laravel for Rust.
//!
//! Upstream: <https://github.com/markuspoerschke/iCal>
//!
//! ```
//! assert_eq!(laravel_rust_ical::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_ical::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
