//! The `{{AGGREGATE_NAME}}` aggregate root: the one entity that guards its own rules and the
//! changes made to it.
//!
//! The root reads no clock and no random source. Every method that stamps a time takes `now`, and
//! `create` takes the id, so the edge decides both and a test can pin them. Changes are recorded
//! as events the caller takes after saving, to hand on once the save has succeeded.

use std::error::Error;
use std::fmt;

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Why a change to the `{{AGGREGATE_NAME}}` is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum {{AGGREGATE_NAME}}Error {
    /// The `{{AGGREGATE_NAME}}` is deleted, and a deleted one accepts no change but a restore.
    Deleted,
    /// The `{{AGGREGATE_NAME}}` is not deleted, so there is nothing to restore.
    NotDeleted,
}

impl {{AGGREGATE_NAME}}Error {
    /// The stable code for this refusal, for logs and for the wire.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Deleted => "{{AGGREGATE_NAME_SNAKE}}_deleted",
            Self::NotDeleted => "{{AGGREGATE_NAME_SNAKE}}_not_deleted",
        }
    }
}

impl fmt::Display for {{AGGREGATE_NAME}}Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Deleted => write!(f, "the {{AGGREGATE_NAME_WORDS}} is deleted"),
            Self::NotDeleted => write!(f, "the {{AGGREGATE_NAME_WORDS}} is not deleted"),
        }
    }
}

impl Error for {{AGGREGATE_NAME}}Error {}

/// What happened to a `{{AGGREGATE_NAME}}`. Add a variant for each change other parts of the
/// system must hear about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum {{AGGREGATE_NAME}}Event {
    /// The `{{AGGREGATE_NAME}}` was created.
    Created {
        /// The `{{AGGREGATE_NAME}}`'s id.
        id: Uuid,
        /// When it was created.
        at: DateTime<Utc>,
    },
    /// The `{{AGGREGATE_NAME}}` was deleted.
    Deleted {
        /// The `{{AGGREGATE_NAME}}`'s id.
        id: Uuid,
        /// When it was deleted.
        at: DateTime<Utc>,
    },
    /// The `{{AGGREGATE_NAME}}` was restored after a delete.
    Restored {
        /// The `{{AGGREGATE_NAME}}`'s id.
        id: Uuid,
        /// When it was restored.
        at: DateTime<Utc>,
    },
}

/// The `{{AGGREGATE_NAME}}` aggregate root. Add the fields of the domain as private fields with
/// getters, so every change goes through a method that keeps the rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct {{AGGREGATE_NAME}} {
    id: Uuid,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
    pending_events: Vec<{{AGGREGATE_NAME}}Event>,
}

impl {{AGGREGATE_NAME}} {
    /// A new `{{AGGREGATE_NAME}}` with the given id, created at `now`.
    #[must_use]
    pub fn create(id: Uuid, now: DateTime<Utc>) -> Self {
        Self {
            id,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            pending_events: vec![{{AGGREGATE_NAME}}Event::Created { id, at: now }],
        }
    }

    /// The `{{AGGREGATE_NAME}}`'s id.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// When it was created.
    #[must_use]
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    /// When it last changed.
    #[must_use]
    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    /// Whether it is deleted.
    #[must_use]
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Delete the `{{AGGREGATE_NAME}}` at `now`; the row stays, marked deleted.
    ///
    /// # Errors
    ///
    /// [`{{AGGREGATE_NAME}}Error::Deleted`] when it is already deleted.
    pub fn delete(&mut self, now: DateTime<Utc>) -> Result<(), {{AGGREGATE_NAME}}Error> {
        if self.is_deleted() {
            return Err({{AGGREGATE_NAME}}Error::Deleted);
        }
        self.deleted_at = Some(now);
        self.updated_at = now;
        self.pending_events
            .push({{AGGREGATE_NAME}}Event::Deleted { id: self.id, at: now });
        Ok(())
    }

    /// Restore a deleted `{{AGGREGATE_NAME}}` at `now`.
    ///
    /// # Errors
    ///
    /// [`{{AGGREGATE_NAME}}Error::NotDeleted`] when it is not deleted.
    pub fn restore(&mut self, now: DateTime<Utc>) -> Result<(), {{AGGREGATE_NAME}}Error> {
        if !self.is_deleted() {
            return Err({{AGGREGATE_NAME}}Error::NotDeleted);
        }
        self.deleted_at = None;
        self.updated_at = now;
        self.pending_events
            .push({{AGGREGATE_NAME}}Event::Restored { id: self.id, at: now });
        Ok(())
    }

    /// The events recorded since the last call, in order. Call it after the save has succeeded,
    /// then hand the events on.
    pub fn take_events(&mut self) -> Vec<{{AGGREGATE_NAME}}Event> {
        std::mem::take(&mut self.pending_events)
    }
}

#[cfg(test)]
#[path = "{{AGGREGATE_NAME_SNAKE}}_tests.rs"]
mod tests;
