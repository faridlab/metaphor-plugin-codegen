//! The Postgres adapter of the `{{CONSUMER_NAME}}` consumer: one transaction per delivery that
//! claims the event with `backbone_outbox::inbox::once`, applies the effect on that same
//! transaction, and commits after.
//!
//! The claim and the effect commit together or not at all, which is what turns the relay's
//! at-least-once delivery into an exactly-once effect.

use async_trait::async_trait;
use backbone_outbox::{inbox, OutboxError};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::application::services::{{CONSUMER_NAME_SNAKE}}_consumer::{
    {{CONSUMER_NAME}}Consumer, {{CONSUMER_NAME}}Delivery, {{CONSUMER_NAME}}Error, {{CONSUMER_NAME}}Store,
};
use crate::domain::{{EVENTS_MOD}}::{{EVENT_NAME_SNAKE}}::{{EVENT_NAME}};

/// The schema that holds `inbox_consumed`, the table `backbone_outbox::outbox::migrate` makes.
const INBOX_SCHEMA: &str = "public";

/// This consumer's name in the inbox. Claims are kept per consumer, so each consumer of the same
/// event applies it once. Never rename it: a new name would apply every event again.
const CONSUMER: &str = "{{CONSUMER_NAME_SNAKE}}";

/// What the relay's `publish` closure answers for a delivery: `Retry` keeps the row pending for
/// the next pass, `Rejected` marks it dead. Pass the consumer's error through `?`; answering `Ok`
/// for a dropped effect would stamp the event delivered.
impl From<{{CONSUMER_NAME}}Error> for OutboxError {
    fn from(error: {{CONSUMER_NAME}}Error) -> Self {
        match error {
            {{CONSUMER_NAME}}Error::Retry(detail) => OutboxError::Publish(detail),
            {{CONSUMER_NAME}}Error::Rejected(detail) => OutboxError::Exhausted(detail),
        }
    }
}

/// The consumer over a Postgres pool.
pub struct Pg{{CONSUMER_NAME}}Store {
    pool: PgPool,
}

impl Pg{{CONSUMER_NAME}}Store {
    /// A store over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

struct PgDelivery {
    tx: Transaction<'static, Postgres>,
}

fn retry(error: impl std::fmt::Display) -> {{CONSUMER_NAME}}Error {
    {{CONSUMER_NAME}}Error::Retry(error.to_string())
}

/// The effect of the event, run on the delivery's own transaction so it commits with the claim.
/// Replace the body with the statements the consumer exists for, as
/// `sqlx::query("...").execute(&mut *tx).await`, making this function async; a table behind a
/// row-level fence needs the delivery's org scope bound on `tx` first, with
/// `backbone_orm::org_scope::bind_org_scope_on`. Until then the delivery is rejected, so an
/// event is never claimed and dropped.
fn effect(_tx: &mut PgConnection, _event: &{{EVENT_NAME}}) -> Result<(), {{CONSUMER_NAME}}Error> {
    Err({{CONSUMER_NAME}}Error::Rejected(
        "the effect of the {{CONSUMER_NAME_SNAKE}} consumer is not written yet".to_string(),
    ))
}

#[async_trait]
impl {{CONSUMER_NAME}}Store for Pg{{CONSUMER_NAME}}Store {
    async fn begin(&self) -> Result<Box<dyn {{CONSUMER_NAME}}Delivery>, {{CONSUMER_NAME}}Error> {
        let tx = self.pool.begin().await.map_err(retry)?;
        Ok(Box::new(PgDelivery { tx }))
    }
}

#[async_trait]
impl {{CONSUMER_NAME}}Delivery for PgDelivery {
    async fn claim(&mut self, event_id: Uuid) -> Result<bool, {{CONSUMER_NAME}}Error> {
        inbox::once(&mut *self.tx, INBOX_SCHEMA, CONSUMER, event_id)
            .await
            .map_err(retry)
    }

    async fn apply(&mut self, event: &{{EVENT_NAME}}) -> Result<(), {{CONSUMER_NAME}}Error> {
        effect(&mut self.tx, event)
    }

    async fn commit(self: Box<Self>) -> Result<(), {{CONSUMER_NAME}}Error> {
        self.tx.commit().await.map_err(retry)
    }
}

/// The consumer a relay's `publish` closure calls, over a pool.
#[must_use]
pub fn {{CONSUMER_NAME_SNAKE}}_consumer(pool: PgPool) -> {{CONSUMER_NAME}}Consumer {
    {{CONSUMER_NAME}}Consumer::new(std::sync::Arc::new(Pg{{CONSUMER_NAME}}Store::new(pool)))
}
