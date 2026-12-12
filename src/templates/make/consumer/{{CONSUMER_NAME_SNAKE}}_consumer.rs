//! The `{{CONSUMER_NAME}}` consumer: reacts to a `{{EVENT_NAME}}` event exactly once.
//!
//! Delivery is at least once: the relay hands an event over again after a crash, and a duplicate
//! is normal. The consumer therefore claims the event in the inbox and applies its effect in ONE
//! transaction, and commits after. A redelivery finds the claim and skips the effect; a failed
//! effect rolls the claim back with it, so the next delivery tries again.
//!
//! The transaction is a port (a trait), so this file names no database and its tests run on a
//! fake. The Postgres adapter is in infrastructure.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{{EVENTS_MOD}}::{{EVENT_NAME_SNAKE}}::{{EVENT_NAME}};

/// Why a delivery was not handled. The relay needs to tell the two apart: an event that can be
/// retried stays pending, one that can never be handled must be marked dead, and neither may be
/// answered as a success.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum {{CONSUMER_NAME}}Error {
    /// The delivery could not be handled now (the store is down, the transaction failed). The
    /// event stays pending and is delivered again.
    Retry(String),
    /// The event can never be handled, however often it is delivered (a payload that makes no
    /// sense). It is marked dead, visible and re-emittable once the cause is fixed.
    Rejected(String),
}

impl fmt::Display for {{CONSUMER_NAME}}Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retry(detail) => write!(f, "the delivery will be retried: {detail}"),
            Self::Rejected(detail) => write!(f, "the delivery is rejected: {detail}"),
        }
    }
}

impl Error for {{CONSUMER_NAME}}Error {}

/// One delivery's transaction: the inbox claim and the effect, committed together. Dropping it
/// without `commit` rolls everything back.
#[async_trait]
pub trait {{CONSUMER_NAME}}Delivery: Send {
    /// Claim the event in the inbox. `true` the first time this consumer sees `event_id`, `false`
    /// on any redelivery.
    ///
    /// # Errors
    ///
    /// [`{{CONSUMER_NAME}}Error::Retry`] when the claim could not be made.
    async fn claim(&mut self, event_id: Uuid) -> Result<bool, {{CONSUMER_NAME}}Error>;

    /// Apply the event's effect in this transaction.
    ///
    /// # Errors
    ///
    /// [`{{CONSUMER_NAME}}Error::Retry`] for a failure a later delivery may get past,
    /// [`{{CONSUMER_NAME}}Error::Rejected`] for an event that can never be applied.
    async fn apply(&mut self, event: &{{EVENT_NAME}}) -> Result<(), {{CONSUMER_NAME}}Error>;

    /// Commit the claim and the effect together.
    ///
    /// # Errors
    ///
    /// [`{{CONSUMER_NAME}}Error::Retry`] when the commit failed; nothing was kept.
    async fn commit(self: Box<Self>) -> Result<(), {{CONSUMER_NAME}}Error>;
}

/// Where deliveries begin; the infrastructure layer implements it.
#[async_trait]
pub trait {{CONSUMER_NAME}}Store: Send + Sync {
    /// Begin the transaction of one delivery.
    ///
    /// # Errors
    ///
    /// [`{{CONSUMER_NAME}}Error::Retry`] when no transaction could be started.
    async fn begin(&self) -> Result<Box<dyn {{CONSUMER_NAME}}Delivery>, {{CONSUMER_NAME}}Error>;
}

/// What a delivery came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handled {
    /// The first delivery: the effect was applied and committed.
    Applied,
    /// A redelivery: the effect had already happened, and nothing was done.
    Duplicate,
}

/// Handles `{{EVENT_NAME}}` deliveries.
pub struct {{CONSUMER_NAME}}Consumer {
    store: Arc<dyn {{CONSUMER_NAME}}Store>,
}

impl {{CONSUMER_NAME}}Consumer {
    /// A consumer over `store`.
    #[must_use]
    pub fn new(store: Arc<dyn {{CONSUMER_NAME}}Store>) -> Self {
        Self { store }
    }

    /// Handle one delivery: claim the event, apply the effect, commit. Pass the error on to the
    /// relay as it is: `Retry` keeps the event pending and `Rejected` marks it dead. Answering
    /// `Ok` for an event whose effect was dropped would read as delivered.
    ///
    /// # Errors
    ///
    /// Whatever the transaction reports; nothing is kept when it fails.
    pub async fn handle(
        &self,
        event: &{{EVENT_NAME}},
    ) -> Result<Handled, {{CONSUMER_NAME}}Error> {
        let mut delivery = self.store.begin().await?;
        if !delivery.claim(event.event_id).await? {
            // The claim already exists. Dropping the transaction rolls back and changes nothing.
            return Ok(Handled::Duplicate);
        }
        delivery.apply(event).await?;
        delivery.commit().await?;
        Ok(Handled::Applied)
    }
}

#[cfg(test)]
#[path = "{{CONSUMER_NAME_SNAKE}}_consumer_tests.rs"]
mod tests;
