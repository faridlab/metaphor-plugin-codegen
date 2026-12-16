//! The Postgres adapter of the `{{CONSUMER_NAME}}` consumer: the effect as one statement under a
//! unique key, so a redelivery writes nothing.
//!
//! There is no inbox claim. The tenancy scope is bound on the database session, not inside one
//! transaction, so a claim and the effect could not commit together; what makes the effect
//! once-only is the key `{{ONCE_BY}}` and the statement that writes all of it or none of it.

use async_trait::async_trait;
use sqlx::PgPool;

use crate::application::services::{{CONSUMER_NAME_SNAKE}}_consumer::{
    {{CONSUMER_NAME}}Consumer, {{CONSUMER_NAME}}Effect, Handled,
};
use crate::domain::{{EVENTS_MOD}}::{{EVENT_NAME_SNAKE}}::{{EVENT_NAME}};

{{DELIVERY_ERROR_USE}}

/// What makes this consumer's effect once-only: the unique key the statement writes under. Never
/// loosen it: a key that lets a repeat through writes the effect twice.
pub const ONCE_BY: &str = "{{ONCE_BY}}";

/// The effect over a Postgres pool.
pub struct Pg{{CONSUMER_NAME}}Effect {
    pool: PgPool,
}

impl Pg{{CONSUMER_NAME}}Effect {
    /// An effect over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A database failure as the relay's answer: `Retry` for a database that could not answer (no
/// connection, the pool closed or timed out, a connection, resource or operator error, a
/// deadlock or serialization failure), `Rejected` for every other failure, which a later delivery
/// would meet again.
fn fault(error: &sqlx::Error) -> DeliveryError {
    let unavailable = match error {
        sqlx::Error::Io(_)
        | sqlx::Error::Tls(_)
        | sqlx::Error::PoolTimedOut
        | sqlx::Error::PoolClosed
        | sqlx::Error::WorkerCrashed => true,
        sqlx::Error::Database(failure) => failure.code().is_some_and(|code| {
            ["08", "40", "53", "57"]
                .iter()
                .any(|class| code.starts_with(class))
        }),
        _ => false,
    };
    if unavailable {
        DeliveryError::Retry(error.to_string())
    } else {
        DeliveryError::Rejected(error.to_string())
    }
}

/// The effect of the event as ONE statement that writes all of it or none of it, under the key
/// `ONCE_BY` and doing nothing when the key is there. Replace the body with it, making this
/// function async: `INSERT ... ON CONFLICT (...) DO NOTHING` run with
/// `sqlx::query("...").execute(pool).await.map_err(|e| fault(&e))?.rows_affected()`, then
/// `Handled::Duplicate` for 0 rows and `Handled::Applied` otherwise; or call a security-definer
/// function that does the same and holds the fence itself. A table behind a row-level fence needs
/// the org scope bound on the session the statement runs on (`backbone_orm::org_scope`), around
/// the one statement. Until then the delivery is rejected, so an event is never dropped as if it
/// were written.
fn write(_pool: &PgPool, _event: &{{EVENT_NAME}}) -> Result<Handled, DeliveryError> {
    Err(DeliveryError::Rejected(format!(
        "the effect of the {{CONSUMER_NAME_SNAKE}} consumer is not written yet (once by {ONCE_BY})"
    )))
}

#[async_trait]
impl {{CONSUMER_NAME}}Effect for Pg{{CONSUMER_NAME}}Effect {
    async fn apply(&self, event: &{{EVENT_NAME}}) -> Result<Handled, DeliveryError> {
        write(&self.pool, event)
    }
}

/// The consumer a relay's `publish` closure calls, over a pool.
#[must_use]
pub fn {{CONSUMER_NAME_SNAKE}}_consumer(pool: PgPool) -> {{CONSUMER_NAME}}Consumer {
    {{CONSUMER_NAME}}Consumer::new(std::sync::Arc::new(Pg{{CONSUMER_NAME}}Effect::new(pool)))
}

#[cfg(test)]
#[path = "{{CONSUMER_NAME_SNAKE}}_consumer_store_tests.rs"]
mod tests;
