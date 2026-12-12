//! The `{{SERVICE_NAME}}` domain service: `{{SERVICE_DESCRIPTION}}` logic that does not belong to one
//! entity or value object.
//!
//! A domain service is pure: it takes the facts it needs as arguments and returns a decision. It
//! reads no database, clock or environment; the application layer loads the facts and passes them in.

use std::error::Error;
use std::fmt;

/// Why the `{{SERVICE_NAME}}` refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum {{SERVICE_NAME}}Error {
    /// The input is empty or only whitespace.
    EmptyInput,
}

impl {{SERVICE_NAME}}Error {
    /// The stable code for this refusal, for logs and for the wire.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::EmptyInput => "{{SERVICE_NAME_SNAKE}}_empty_input",
        }
    }
}

impl fmt::Display for {{SERVICE_NAME}}Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "there is nothing to check"),
        }
    }
}

impl Error for {{SERVICE_NAME}}Error {}

/// `{{SERVICE_DESCRIPTION}}`, as a pure decision over the facts passed in.
#[derive(Debug, Clone, Copy, Default)]
pub struct {{SERVICE_NAME}};

impl {{SERVICE_NAME}} {
    /// A new service; it holds no state.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Check the input against the rules of the service. Replace the body with the domain's rule
    /// and the argument with the facts it needs, already parsed into value objects.
    ///
    /// # Errors
    ///
    /// [`{{SERVICE_NAME}}Error::EmptyInput`] when the input holds nothing to check.
    pub fn check(&self, input: &str) -> Result<(), {{SERVICE_NAME}}Error> {
        if input.trim().is_empty() {
            return Err({{SERVICE_NAME}}Error::EmptyInput);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "{{SERVICE_NAME_SNAKE}}_tests.rs"]
mod tests;
