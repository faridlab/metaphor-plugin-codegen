//! The relay's side of `DeliveryError`: the answer its publish closure gives the outbox.
//!
//! Return a consumer's error through `?` in the closure. `Retry` keeps the row pending for the
//! next pass and `Rejected` marks it dead; answering `Ok` for a dropped effect would stamp the
//! event delivered.

use backbone_outbox::OutboxError;

{{DELIVERY_ERROR_USE}}

/// What the relay's `publish` closure answers for a delivery.
impl From<DeliveryError> for OutboxError {
    fn from(error: DeliveryError) -> Self {
        match error {
            DeliveryError::Retry(_) => OutboxError::Publish(error.to_string()),
            DeliveryError::Rejected(_) => OutboxError::Exhausted(error.to_string()),
        }
    }
}
