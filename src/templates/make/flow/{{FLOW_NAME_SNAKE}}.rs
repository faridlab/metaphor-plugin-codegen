//! The pure rules of the `{{FLOW_NAME_WORDS}}` flow: which value a call may carry, and when a
//! `{{ENTITY_NAME_WORDS}}` may take it. No database, no clock, no wire: the service reads the facts and
//! asks these, and the handler maps a refusal to a status.

use super::{{FLOW_NAME_SNAKE}}_refusal::{{FLOW_NAME}}Refusal;

/// The largest value one call may carry. A bigger number is a typing slip, not a request.
pub const MAX_VALUE: u32 = 999;

/// The value of a `{{FLOW_NAME_WORDS}}` call, parsed once at the edge: a whole number from 0 to
/// [`MAX_VALUE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct {{FLOW_NAME}}Value(u32);

impl {{FLOW_NAME}}Value {
    /// The value in a request body: a JSON integer from 0 to [`MAX_VALUE`]. A fraction, a string, a
    /// negative or a missing value is refused, never rounded.
    ///
    /// # Errors
    ///
    /// [`{{FLOW_NAME}}Refusal::InputInvalid`].
    pub fn from_json(value: Option<&serde_json::Value>) -> Result<Self, {{FLOW_NAME}}Refusal> {
        value
            .and_then(serde_json::Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n <= MAX_VALUE)
            .map(Self)
            .ok_or({{FLOW_NAME}}Refusal::InputInvalid)
    }

    /// The number.
    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }
}

/// A `{{ENTITY_NAME_WORDS}}` takes a `{{VERB_WORDS}}` only while it is available.
///
/// # Errors
///
/// [`{{FLOW_NAME}}Refusal::StateRefuses`].
pub fn check_available(available: bool) -> Result<(), {{FLOW_NAME}}Refusal> {
    if available {
        Ok(())
    } else {
        Err({{FLOW_NAME}}Refusal::StateRefuses)
    }
}

#[cfg(test)]
#[path = "{{FLOW_NAME_SNAKE}}_tests.rs"]
mod tests;
