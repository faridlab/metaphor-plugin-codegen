//! What a consumer answers the outbox relay, shared by every consumer of the crate.
//!
//! A consumer runs in the relay's publish closure, so its answer reaches the outbox row: `Retry`
//! keeps the row pending for the next pass, `Rejected` marks it dead (listed, and handed back by a
//! re-emit once the cause is fixed). Neither is ever answered as delivered.
//!
//! A row that stays pending, or is re-emitted, is handed to every consumer again, not only to the
//! one that failed. Each consumer is therefore safe to run twice for the same event; its own
//! module says what makes it so.

use std::error::Error;
use std::fmt;

/// Why a delivery was not handled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeliveryError {
    /// The database could not answer; a later delivery may get past it.
    Retry(String),
    /// The event can never be handled as it stands (a write the database refused, a payload that
    /// makes no sense, an org with no scope).
    Rejected(String),
}

impl fmt::Display for DeliveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Retry(detail) => write!(f, "will be retried: {detail}"),
            Self::Rejected(detail) => write!(f, "rejected: {detail}"),
        }
    }
}

impl Error for DeliveryError {}

/// One answer for the outbox row from every consumer's answer, each named by its consumer. Any
/// retry keeps the row pending, so the consumer that could not answer gets the event again once
/// the database is back; a rejection marks the row dead only when no consumer asked for a retry;
/// the row is published only when every consumer handled it.
///
/// # Errors
///
/// [`DeliveryError::Retry`] when any consumer asked for a retry, else
/// [`DeliveryError::Rejected`] when any rejected the event; the detail names every consumer that
/// failed that way.
pub fn settle<'a>(
    answers: impl IntoIterator<Item = (&'a str, Result<(), DeliveryError>)>,
) -> Result<(), DeliveryError> {
    let mut retries = Vec::new();
    let mut rejections = Vec::new();
    for (consumer, answer) in answers {
        match answer {
            Ok(()) => {}
            Err(DeliveryError::Retry(detail)) => retries.push(format!("{consumer}: {detail}")),
            Err(DeliveryError::Rejected(detail)) => {
                rejections.push(format!("{consumer}: {detail}"));
            }
        }
    }
    if !retries.is_empty() {
        retries.extend(rejections.into_iter().map(|r| format!("{r} (rejected)")));
        return Err(DeliveryError::Retry(retries.join("; ")));
    }
    if !rejections.is_empty() {
        return Err(DeliveryError::Rejected(rejections.join("; ")));
    }
    Ok(())
}

#[cfg(test)]
#[path = "delivery_error_tests.rs"]
mod tests;
