use super::*;

#[test]
fn an_input_with_content_passes() {
    assert_eq!({{SERVICE_NAME}}::new().check("something"), Ok(()));
}

#[test]
fn an_empty_input_is_refused() {
    for blank in ["", "  ", "\n"] {
        assert_eq!(
            {{SERVICE_NAME}}::new().check(blank),
            Err({{SERVICE_NAME}}Error::EmptyInput)
        );
    }
}

#[test]
fn the_refusal_has_a_stable_code() {
    assert_eq!(
        {{SERVICE_NAME}}Error::EmptyInput.code(),
        "{{SERVICE_NAME_SNAKE}}_empty_input"
    );
}
