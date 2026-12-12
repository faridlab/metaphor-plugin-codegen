//! The `{{COMMAND_NAME}}` command: the intent to `{{COMMAND_DESCRIPTION}}` a `{{ENTITY_NAME}}`, and the
//! handler that carries it out.
//!
//! A command holds data already parsed into value objects and ids at the edge. The handler decides
//! and persists through a port (a trait), never through a database type, so it runs in a test
//! without a database.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

/// The intent to `{{COMMAND_DESCRIPTION}}` a `{{ENTITY_NAME}}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct {{COMMAND_NAME}}Command {
    /// The `{{ENTITY_NAME}}` the command is about. Add the other fields the command needs here,
    /// typed as value objects, not raw text.
    pub id: Uuid,
}

/// What the command changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct {{COMMAND_NAME}}Outcome {
    /// The `{{ENTITY_NAME}}` that was changed.
    pub id: Uuid,
}

/// Why the command did not go through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum {{COMMAND_NAME}}Error {
    /// The `{{ENTITY_NAME}}` does not exist, or is outside the caller's scope.
    NotFound,
    /// A business rule refused the command; the code is the rule's stable error code.
    Refused {
        /// The stable error code of the rule.
        code: &'static str,
    },
    /// The store failed; the caller may retry. The text is for logs, never for the caller.
    Internal(String),
}

impl fmt::Display for {{COMMAND_NAME}}Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "no such {{ENTITY_NAME_WORDS}} for this caller"),
            Self::Refused { code } => write!(f, "refused: {code}"),
            Self::Internal(detail) => write!(f, "the store failed: {detail}"),
        }
    }
}

impl Error for {{COMMAND_NAME}}Error {}

/// What the handler needs from persistence; the infrastructure layer implements it.
#[async_trait]
pub trait {{COMMAND_NAME}}Store: Send + Sync {
    /// Apply the change in one step; whether the `{{ENTITY_NAME}}` existed.
    ///
    /// # Errors
    ///
    /// [`{{COMMAND_NAME}}Error::Refused`] when a rule refuses, [`{{COMMAND_NAME}}Error::Internal`]
    /// when the store fails.
    async fn apply(&self, command: &{{COMMAND_NAME}}Command) -> Result<bool, {{COMMAND_NAME}}Error>;
}

/// Carries out the `{{COMMAND_NAME}}` command.
pub struct {{COMMAND_NAME}}Handler {
    store: Arc<dyn {{COMMAND_NAME}}Store>,
}

impl {{COMMAND_NAME}}Handler {
    /// A handler over `store`.
    #[must_use]
    pub fn new(store: Arc<dyn {{COMMAND_NAME}}Store>) -> Self {
        Self { store }
    }

    /// Carry out the command.
    ///
    /// # Errors
    ///
    /// [`{{COMMAND_NAME}}Error::NotFound`] when the `{{ENTITY_NAME}}` does not exist, otherwise
    /// whatever the store answers.
    pub async fn handle(
        &self,
        command: {{COMMAND_NAME}}Command,
    ) -> Result<{{COMMAND_NAME}}Outcome, {{COMMAND_NAME}}Error> {
        if self.store.apply(&command).await? {
            Ok({{COMMAND_NAME}}Outcome { id: command.id })
        } else {
            Err({{COMMAND_NAME}}Error::NotFound)
        }
    }
}

#[cfg(test)]
#[path = "{{COMMAND_NAME_SNAKE}}_tests.rs"]
mod tests;
