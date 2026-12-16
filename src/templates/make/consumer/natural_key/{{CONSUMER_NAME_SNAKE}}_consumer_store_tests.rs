use super::*;

#[test]
fn a_database_that_cannot_answer_asks_for_a_retry() {
    for error in [
        sqlx::Error::PoolTimedOut,
        sqlx::Error::PoolClosed,
        sqlx::Error::WorkerCrashed,
    ] {
        assert!(matches!(fault(&error), DeliveryError::Retry(_)), "{error}");
    }
}

#[test]
fn a_failure_a_later_delivery_would_meet_again_is_rejected() {
    assert!(matches!(
        fault(&sqlx::Error::RowNotFound),
        DeliveryError::Rejected(_)
    ));
}
