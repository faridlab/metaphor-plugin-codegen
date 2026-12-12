use serde_json::json;

use super::*;

#[test]
fn a_whole_number_up_to_the_limit_is_a_value() {
    for n in [0_u32, 1, 500, MAX_VALUE] {
        let value = {{FLOW_NAME}}Value::from_json(Some(&json!(n)));
        assert_eq!(value.map({{FLOW_NAME}}Value::get), Ok(n));
    }
}

#[test]
fn anything_else_is_refused_and_never_rounded() {
    let refused = [
        json!(MAX_VALUE + 1),
        json!(-1),
        json!(1.5),
        json!("3"),
        json!(null),
        json!([1]),
        json!(u64::MAX),
    ];
    for body in &refused {
        assert_eq!(
            {{FLOW_NAME}}Value::from_json(Some(body)),
            Err({{FLOW_NAME}}Refusal::InputInvalid),
            "{body}"
        );
    }
    assert_eq!(
        {{FLOW_NAME}}Value::from_json(None),
        Err({{FLOW_NAME}}Refusal::InputInvalid),
        "a missing value"
    );
}

#[test]
fn only_an_available_entity_takes_the_call() {
    assert_eq!(check_available(true), Ok(()));
    assert_eq!(check_available(false), Err({{FLOW_NAME}}Refusal::StateRefuses));
}
