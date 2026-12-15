use std::fmt;

use super::IcalError;

/// An event identifier (PHP `UniqueIdentifier`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UniqueIdentifier(String);

impl UniqueIdentifier {
    /// Wraps an explicit identifier, such as `"meeting-42"` (PHP `UniqueIdentifier::__construct`).
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Generates 32 lowercase hexadecimal digits (PHP `UniqueIdentifier::createRandom`).
    pub fn random() -> Result<Self, IcalError> {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|_| IcalError::RandomGeneration)?;
        Ok(Self(expand_hex(bytes)))
    }

    /// Borrows the identifier (PHP `UniqueIdentifier::__toString`).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn expand_hex(bytes: [u8; 16]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(32);
    for byte in bytes {
        result.push(char::from(HEX[usize::from(byte >> 4)]));
        result.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    result
}

impl fmt::Display for UniqueIdentifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// A validated unquoted email address (PHP `EmailAddress`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EmailAddress(String);

impl EmailAddress {
    /// Validates a dot-atom local part and a DNS domain (PHP `EmailAddress::__construct`).
    pub fn new(value: impl Into<String>) -> Result<Self, IcalError> {
        let value = value.into();
        let (local, domain) = value.split_once('@').ok_or(IcalError::InvalidEmail)?;
        let local_valid = local.len() <= 64
            && local.split('.').all(|atom| {
                !atom.is_empty()
                    && atom
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_`{|}~".contains(&byte))
            });
        let domain_valid = domain
            .rsplit_once('.')
            .is_some_and(|(_, tld)| tld.as_bytes().first().is_some_and(u8::is_ascii_alphabetic))
            && domain.split('.').all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            });
        if value.len() > 254 || !local_valid || !domain_valid {
            return Err(IcalError::InvalidEmail);
        }
        Ok(Self(value))
    }

    /// Borrows the original address (PHP `EmailAddress::getEmailAddress`).
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Converts the address into a `mailto:` URI (PHP `EmailAddress::toUri`).
    /// Percent-encodes address characters as required by RFC 6068 section 2.
    pub fn to_uri(&self) -> Uri {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        let mut uri = String::from("mailto:");
        for byte in self.as_str().bytes() {
            if byte.is_ascii_alphanumeric() || b"-._~!$'*+@".contains(&byte) {
                uri.push(char::from(byte));
            } else {
                uri.push('%');
                uri.push(char::from(HEX[usize::from(byte >> 4)]));
                uri.push(char::from(HEX[usize::from(byte & 0x0f)]));
            }
        }
        Uri(uri)
    }
}

/// An absolute URI (PHP `Uri`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Uri(String);

impl Uri {
    /// Checks basic absolute URI syntax (PHP `Uri::__construct`).
    ///
    /// Requires an ASCII scheme starting with a letter, a nonempty remainder, and a
    /// nonempty host if the remainder begins with `//`. Each `%` must be followed by two
    /// ASCII hexadecimal digits. Whitespace, control characters, `"`, `<`, and `>` are rejected.
    pub fn new(value: impl Into<String>) -> Result<Self, IcalError> {
        let value = value.into();
        let (scheme, rest) = value.split_once(':').ok_or(IcalError::InvalidUri)?;
        if !scheme.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
            || !scheme
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"+.-".contains(&byte))
            || rest.is_empty()
            || rest
                .strip_prefix("//")
                .is_some_and(|authority| !has_host(authority))
            || rest.bytes().enumerate().any(|(index, byte)| {
                byte == b'%'
                    && !rest
                        .as_bytes()
                        .get(index + 1..index + 3)
                        .is_some_and(|digits| digits.iter().all(u8::is_ascii_hexdigit))
            })
            || rest
                .chars()
                .any(|ch| ch.is_control() || ch.is_whitespace() || matches!(ch, '"' | '<' | '>'))
        {
            return Err(IcalError::InvalidUri);
        }
        Ok(Self(value))
    }

    /// Borrows the URI (PHP `Uri::getUri`).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn has_host(remainder: &str) -> bool {
    let authority = remainder.split(['/', '?', '#']).next().unwrap_or_default();
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    if let Some(literal) = host_port.strip_prefix('[') {
        return literal.split_once(']').is_some_and(|(host, _)| !host.is_empty());
    }
    !host_port.split(':').next().unwrap_or_default().is_empty()
}

/// Latitude and longitude in degrees (PHP `GeographicPosition`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeographicPosition {
    latitude: f64,
    longitude: f64,
}

impl GeographicPosition {
    /// Checks latitude and longitude against their inclusive bounds (PHP `GeographicPosition::__construct`).
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, IcalError> {
        if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
            return Err(IcalError::InvalidGeographicPosition);
        }
        Ok(Self { latitude, longitude })
    }

    /// Returns latitude (PHP `GeographicPosition::getLatitude`).
    pub fn latitude(self) -> f64 {
        self.latitude
    }

    /// Returns longitude (PHP `GeographicPosition::getLongitude`).
    pub fn longitude(self) -> f64 {
        self.longitude
    }
}

/// Attachment bytes (PHP `BinaryContent`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryContent(Vec<u8>);

impl BinaryContent {
    /// Wraps raw bytes, such as `vec![1, 2, 3]` (PHP `BinaryContent::__construct`).
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self(bytes.into())
    }

    /// Borrows the raw bytes (PHP `BinaryContent::getContent`).
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// An event category (PHP `Category`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category(String);

impl Category {
    /// Creates a category, such as `"Planning"` (PHP `Category::__construct`).
    pub fn new(category: impl Into<String>) -> Self {
        Self(category.into())
    }

    /// Borrows the category text (PHP `Category::__toString`).
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An attendee's group membership reference (PHP `Member`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member(EmailAddress);

impl Member {
    /// Creates a group membership reference (PHP `Member::__construct`).
    pub fn new(email: EmailAddress) -> Self {
        Self(email)
    }

    /// Borrows its address (PHP `Member::getEmailAddress`).
    pub fn email_address(&self) -> &EmailAddress {
        &self.0
    }
}
