//! The `{{CONSUMER_NAME}}` consumer: reacts to a `{{EVENT_NAME}}` event once, by the effect's own
//! natural key instead of an inbox claim.
//!
//! Delivery is at least once: the relay hands an event over again after a crash, and a duplicate
//! is normal. The house consumer claims the event in the inbox and applies the effect in one
//! transaction. That only works when the tenancy scope is bound per transaction. Here it is bound
//! per database session, so a claim and the effect cannot commit together, and a claim kept
//! without its effect would lose the event for good.
//!
//! So once-only comes from the effect itself, keyed by `{{ONCE_BY}}`: one statement that writes
//! all of the effect or none of it, under a unique key, doing nothing when the key is there (an
//! insert with `ON CONFLICT DO NOTHING`, or a security-definer function that does the same). A
//! redelivery then writes nothing twice, and a half-written effect cannot exist. A failure keeps
//! nothing, so the next delivery tries again.
//!
//! The effect is a port (a trait), so this file names no database and its tests run on a fake
//! that holds the same key. The Postgres adapter is in infrastructure. An effect that cannot be
//! one all-or-none statement under a unique key must not use this shape.

use std::sync::Arc;

use async_trait::async_trait;

use crate::domain::{{EVENTS_MOD}}::{{EVENT_NAME_SNAKE}}::{{EVENT_NAME}};

{{DELIVERY_ERROR_USE}}

/// What a delivery came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handled {
    /// The effect was written by this delivery.
    Applied,
    /// The effect's key was already there: an earlier delivery wrote it, and nothing was done.
    Duplicate,
}

/// The effect of a `{{EVENT_NAME}}`, written once by its natural key `{{ONCE_BY}}`.
#[async_trait]
pub trait {{CONSUMER_NAME}}Effect: Send + Sync {
    /// Write the event's effect as one statement that inserts all or none of it under the unique
    /// key, and does nothing when the key exists. Answer [`Handled::Duplicate`] when it did
    /// nothing for that reason.
    ///
    /// # Errors
    ///
    /// [`DeliveryError::Retry`] when the database could not answer and a later delivery may get
    /// past it, [`DeliveryError::Rejected`] for an event that can never be written (a write the
    /// database refused, an org with no scope).
    async fn apply(&self, event: &{{EVENT_NAME}}) -> Result<Handled, DeliveryError>;
}

/// Handles `{{EVENT_NAME}}` deliveries.
pub struct {{CONSUMER_NAME}}Consumer {
    effect: Arc<dyn {{CONSUMER_NAME}}Effect>,
}

impl {{CONSUMER_NAME}}Consumer {
    /// A consumer over `effect`.
    #[must_use]
    pub fn new(effect: Arc<dyn {{CONSUMER_NAME}}Effect>) -> Self {
        Self { effect }
    }

    /// Handle one delivery. Pass the error on to the relay as it is: `Retry` keeps the event
    /// pending and `Rejected` marks it dead. Answering `Ok` for an event whose effect was dropped
    /// would read as delivered.
    ///
    /// # Errors
    ///
    /// Whatever the effect reports; nothing is kept when it fails.
    pub async fn handle(&self, event: &{{EVENT_NAME}}) -> Result<Handled, DeliveryError> {
        self.effect.apply(event).await
    }
}

#[cfg(test)]
#[path = "{{CONSUMER_NAME_SNAKE}}_consumer_tests.rs"]
mod tests;
