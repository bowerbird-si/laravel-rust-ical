//! iCalendar values, content lines and factories from PHP's `eluceo/ical` presentation layer.

mod factories;
mod values;

pub use factories::*;
pub use values::*;

use crate::IcalError;

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// A property parameter (PHP `Parameter`).
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    name: String,
    value: Value,
}

impl Parameter {
    /// Validates and uppercases the name (PHP `Parameter::__construct`).
    pub fn new(name: impl AsRef<str>, value: Value) -> Result<Self, IcalError> {
        let name = name.as_ref();
        if !valid_name(name) {
            return Err(IcalError::InvalidParameterName);
        }
        value.validate()?;
        Ok(Self::known(name.to_ascii_uppercase(), value))
    }

    pub(crate) fn known(name: impl Into<String>, value: Value) -> Self {
        Self {
            name: name.into(),
            value,
        }
    }

    /// Renders the parameter as `NAME=value` (PHP `Parameter::__toString`).
    pub fn render(&self) -> Result<String, IcalError> {
        Ok(format!("{}={}", self.name, self.value.render_parameter()?))
    }
}

/// A named property with an ordered list of parameters (PHP `Property`).
#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    name: String,
    value: Value,
    parameters: Vec<Parameter>,
}

impl Property {
    /// Validates and uppercases the name (PHP `Property::__construct`).
    pub fn new(name: impl AsRef<str>, value: Value, parameters: Vec<Parameter>) -> Result<Self, IcalError> {
        let name = name.as_ref();
        if !valid_name(name) {
            return Err(IcalError::InvalidPropertyName);
        }
        value.validate()?;
        Ok(Self::known(name.to_ascii_uppercase(), value, parameters))
    }

    pub(crate) fn known(name: impl Into<String>, value: Value, parameters: Vec<Parameter>) -> Self {
        Self {
            name: name.into(),
            value,
            parameters,
        }
    }

    /// Renders the unfolded property (PHP `Property::__toString`).
    pub fn render(&self) -> Result<String, IcalError> {
        let mut line = self.name.clone();
        for parameter in &self.parameters {
            line.push(';');
            line.push_str(&parameter.render()?);
        }
        line.push(':');
        line.push_str(&self.value.render()?);
        Ok(line)
    }
}

/// A logical content line, rendered with CRLF folding (PHP `ContentLine`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentLine(String);

impl ContentLine {
    /// Accepts one unfolded line without line breaks (PHP `ContentLine::__construct`).
    pub fn new(line: impl Into<String>) -> Result<Self, IcalError> {
        let line = line.into();
        if line.chars().any(|ch| ch.is_ascii_control() && ch != '\t') {
            return Err(IcalError::InvalidContentLine);
        }
        Ok(Self(line))
    }

    /// Borrows the unfolded content without its terminator (PHP `ContentLine`).
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Folds at 75 physical octets and terminates with CRLF (PHP `ContentLine::__toString`).
    pub fn render(&self) -> String {
        let mut output = String::new();
        self.append_to(&mut output);
        output
    }

    fn append_to(&self, output: &mut String) {
        let mut rest = self.as_str();
        let mut limit = 75;
        while rest.len() > limit {
            let at = rest.floor_char_boundary(limit);
            output.push_str(&rest[..at]);
            output.push_str("\r\n ");
            rest = &rest[at..];
            limit = 74;
        }
        output.push_str(rest);
        output.push_str("\r\n");
    }
}

/// An iCalendar component with ordered properties and nested components (PHP `Component`).
#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    name: String,
    properties: Vec<Property>,
    components: Vec<Component>,
}

impl Component {
    /// Validates the component name (PHP `Component::__construct`).
    pub fn new(
        name: impl AsRef<str>,
        properties: Vec<Property>,
        components: Vec<Component>,
    ) -> Result<Self, IcalError> {
        let name = name.as_ref();
        if !valid_name(name) {
            return Err(IcalError::InvalidComponentName);
        }
        Ok(Self::known(name.to_ascii_uppercase(), properties, components))
    }

    pub(crate) fn known(
        name: impl Into<String>,
        properties: Vec<Property>,
        components: Vec<Component>,
    ) -> Self {
        Self {
            name: name.into(),
            properties,
            components,
        }
    }

    /// Clones the component and appends a property (PHP `Component::withProperty`).
    pub fn with_property(&self, property: Property) -> Self {
        let mut component = self.clone();
        component.properties.push(property);
        component
    }

    /// Collects the unfolded lines in rendering order (PHP `Component::getContentLines`).
    pub fn content_lines(&self) -> Result<Vec<ContentLine>, IcalError> {
        let mut lines = Vec::new();
        self.visit_lines(&mut |line| lines.push(line))?;
        Ok(lines)
    }

    /// Renders the component as folded iCalendar text (PHP `Component::__toString`).
    pub fn render(&self) -> Result<String, IcalError> {
        let mut output = String::new();
        self.append_to(&mut output)?;
        Ok(output)
    }

    fn append_to(&self, output: &mut String) -> Result<(), IcalError> {
        self.visit_lines(&mut |line| line.append_to(output))
    }

    fn visit_lines(&self, visit: &mut impl FnMut(ContentLine)) -> Result<(), IcalError> {
        visit(ContentLine::new(format!("BEGIN:{}", self.name))?);
        for property in &self.properties {
            visit(ContentLine::new(property.render()?)?);
        }
        for component in &self.components {
            component.visit_lines(visit)?;
        }
        visit(ContentLine::new(format!("END:{}", self.name))?);
        Ok(())
    }
}
