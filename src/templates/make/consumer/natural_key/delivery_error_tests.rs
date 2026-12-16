use super::*;

fn retry(detail: &str) -> Result<(), DeliveryError> {
    Err(DeliveryError::Retry(detail.to_string()))
}

fn rejected(detail: &str) -> Result<(), DeliveryError> {
    Err(DeliveryError::Rejected(detail.to_string()))
}

#[test]
fn the_two_answers_read_differently() {
    assert_eq!(
        DeliveryError::Retry("down".to_string()).to_string(),
        "will be retried: down"
    );
    assert_eq!(
        DeliveryError::Rejected("bad".to_string()).to_string(),
        "rejected: bad"
    );
}

#[test]
fn a_row_is_published_only_when_every_consumer_handled_it() {
    assert_eq!(settle([("a", Ok(())), ("b", Ok(()))]), Ok(()));
    assert_eq!(settle([]), Ok(()));
}

#[test]
fn a_retry_keeps_the_row_pending_even_when_another_consumer_rejected() {
    let answer = settle([("a", rejected("bad")), ("b", retry("down")), ("c", Ok(()))]);
    assert_eq!(
        answer,
        Err(DeliveryError::Retry(
            "b: down; a: bad (rejected)".to_string()
        ))
    );
}

#[test]
fn a_rejection_with_no_retry_marks_the_row_dead_and_names_every_consumer() {
    let answer = settle([("a", rejected("bad")), ("b", rejected("worse"))]);
    assert_eq!(
        answer,
        Err(DeliveryError::Rejected("a: bad; b: worse".to_string()))
    );
}
