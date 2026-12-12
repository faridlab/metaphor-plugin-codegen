//! The `{{VALUE_OBJECT_NAME}}` value object: a trimmed, non-empty text of bounded length, parsed
//! once at the edge so the rest of the code never handles an invalid one.
//!
//! Change the rules in [`{{VALUE_OBJECT_NAME}}::parse`] to the ones the domain holds, and add a
//! variant to [`{{VALUE_OBJECT_NAME}}Error`] for each rule, with its own stable code.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

/// Why a text is not a valid `{{VALUE_OBJECT_NAME}}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum {{VALUE_OBJECT_NAME}}Error {
    /// The text is empty, or only whitespace.
    Empty,
    /// The text is longer than [`{{VALUE_OBJECT_NAME}}::MAX_LEN`] characters.
    TooLong,
}

impl {{VALUE_OBJECT_NAME}}Error {
    /// The stable code for this refusal, for logs and for the wire.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Empty => "{{VALUE_OBJECT_NAME_SNAKE}}_empty",
            Self::TooLong => "{{VALUE_OBJECT_NAME_SNAKE}}_too_long",
        }
    }
}

impl fmt::Display for {{VALUE_OBJECT_NAME}}Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "a {{VALUE_OBJECT_NAME_SNAKE}} cannot be empty"),
            Self::TooLong => write!(
                f,
                "a {{VALUE_OBJECT_NAME_SNAKE}} holds at most {} characters",
                {{VALUE_OBJECT_NAME}}::MAX_LEN
            ),
        }
    }
}

impl Error for {{VALUE_OBJECT_NAME}}Error {}

/// A valid `{{VALUE_OBJECT_NAME}}`. Two values are equal when their text is equal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct {{VALUE_OBJECT_NAME}}(String);

impl {{VALUE_OBJECT_NAME}} {
    /// The most characters a `{{VALUE_OBJECT_NAME}}` may hold.
    pub const MAX_LEN: usize = 255;

    /// Parse a `{{VALUE_OBJECT_NAME}}` from text; surrounding whitespace is dropped.
    ///
    /// # Errors
    ///
    /// [`{{VALUE_OBJECT_NAME}}Error::Empty`] for a blank text and
    /// [`{{VALUE_OBJECT_NAME}}Error::TooLong`] past [`Self::MAX_LEN`] characters.
    pub fn parse(text: &str) -> Result<Self, {{VALUE_OBJECT_NAME}}Error> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err({{VALUE_OBJECT_NAME}}Error::Empty);
        }
        if trimmed.chars().count() > Self::MAX_LEN {
            return Err({{VALUE_OBJECT_NAME}}Error::TooLong);
        }
        Ok(Self(trimmed.to_string()))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The text, consuming the value.
    #[must_use]
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl FromStr for {{VALUE_OBJECT_NAME}} {
    type Err = {{VALUE_OBJECT_NAME}}Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

impl fmt::Display for {{VALUE_OBJECT_NAME}} {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
#[path = "{{VALUE_OBJECT_NAME_SNAKE}}_tests.rs"]
mod tests;
