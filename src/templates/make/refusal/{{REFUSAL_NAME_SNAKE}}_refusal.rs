//! Why a {{REFUSAL_NAME_WORDS}} call is turned down, each reason with the stable code a client
//! branches on.
//!
//! A refusal is plain data. It says whether the caller's own input is wrong (a 400) or the state
//! of things refuses (a 409); the handler maps that to the wire, so no status code lives here.
//! Add a variant per rule, with its code and message, and a test that names it.

use std::error::Error;
use std::fmt;

/// Why a {{REFUSAL_NAME_WORDS}} call is refused. Each variant carries the stable error code its
/// rule declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum {{REFUSAL_NAME}}Refusal {
    /// The request's own input is wrong: a value that is missing, malformed or out of range.
    InputInvalid,
    /// The input is fine but the state of things refuses the call.
    StateRefuses,
}

impl {{REFUSAL_NAME}}Refusal {
    /// Every refusal, for tests that must cover all of them.
    pub const ALL: [Self; 2] = [Self::InputInvalid, Self::StateRefuses];

    /// The stable error code on the wire.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::InputInvalid => "{{REFUSAL_NAME_SNAKE}}_input_invalid",
            Self::StateRefuses => "{{REFUSAL_NAME_SNAKE}}_state_refuses",
        }
    }

    /// What the refusal means, for the person reading the error.
    #[must_use]
    pub fn message(self) -> &'static str {
        match self {
            Self::InputInvalid => "the request's input is not valid",
            Self::StateRefuses => "the current state does not allow this",
        }
    }

    /// Whether the refusal is about the request's own input (a 400) rather than the state of
    /// things (a 409).
    #[must_use]
    pub fn is_bad_input(self) -> bool {
        matches!(self, Self::InputInvalid)
    }
}

impl fmt::Display for {{REFUSAL_NAME}}Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl Error for {{REFUSAL_NAME}}Refusal {}

#[cfg(test)]
#[path = "{{REFUSAL_NAME_SNAKE}}_refusal_tests.rs"]
mod tests;
