use super::*;

fn sample() -> {{EVENT_NAME}} {
    {{EVENT_NAME}}::new(
        Uuid::from_u128(1),
        DateTime::<Utc>::UNIX_EPOCH,
        Uuid::from_u128(2),
    )
}

#[test]
fn the_event_carries_what_the_caller_passed_in() {
    let event = sample();
    assert_eq!(event.event_id, Uuid::from_u128(1));
    assert_eq!(event.occurred_at, DateTime::<Utc>::UNIX_EPOCH);
    assert_eq!(event.{{ENTITY_NAME_SNAKE}}_id, Uuid::from_u128(2));
}

#[test]
fn the_event_survives_a_round_trip_through_json() -> Result<(), serde_json::Error> {
    let event = sample();
    let back: {{EVENT_NAME}} = serde_json::from_str(&serde_json::to_string(&event)?)?;
    assert_eq!(back, event);
    Ok(())
}

#[test]
fn the_event_type_is_stable() {
    assert_eq!({{EVENT_NAME}}::EVENT_TYPE, "{{EVENT_NAME_SNAKE}}");
}
