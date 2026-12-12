//! The `{{EVENT_NAME}}` domain event: a fact that has already happened.
//!
//! An event is plain data. Its id and its time are passed in by the caller, so building one reads
//! no clock and no random source, and a test can pin both.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// `{{EVENT_NAME}}`: add the fields a consumer needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct {{EVENT_NAME}} {
    /// Identifies this occurrence, so a consumer can tell a repeat delivery from a new event.
    pub event_id: Uuid,
    /// When the event happened, as the caller read the clock.
    pub occurred_at: DateTime<Utc>,
    /// The `{{ENTITY_NAME_SNAKE}}` the event is about.
    pub {{ENTITY_NAME_SNAKE}}_id: Uuid,
}

impl {{EVENT_NAME}} {
    /// The event's type name, as it is stored and routed.
    pub const EVENT_TYPE: &'static str = "{{EVENT_NAME_SNAKE}}";

    /// A new event; `event_id` and `occurred_at` come from the edge (a fresh id and the clock).
    #[must_use]
    pub fn new(event_id: Uuid, occurred_at: DateTime<Utc>, {{ENTITY_NAME_SNAKE}}_id: Uuid) -> Self {
        Self {
            event_id,
            occurred_at,
            {{ENTITY_NAME_SNAKE}}_id,
        }
    }
}

#[cfg(test)]
#[path = "{{EVENT_NAME_SNAKE}}_tests.rs"]
mod tests;
