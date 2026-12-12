use super::*;

#[test]
fn every_refusal_has_its_own_code() {
    let mut codes: Vec<&str> = {{REFUSAL_NAME}}Refusal::ALL
        .iter()
        .map(|r| r.code())
        .collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), {{REFUSAL_NAME}}Refusal::ALL.len());
}

#[test]
fn codes_are_lowercase_words_joined_by_underscores() {
    for refusal in {{REFUSAL_NAME}}Refusal::ALL {
        assert!(
            refusal
                .code()
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "{}",
            refusal.code()
        );
    }
}

#[test]
fn only_a_wrong_input_is_a_bad_request() {
    assert!({{REFUSAL_NAME}}Refusal::InputInvalid.is_bad_input());
    assert!(!{{REFUSAL_NAME}}Refusal::StateRefuses.is_bad_input());
}

#[test]
fn every_refusal_says_what_it_means() {
    for refusal in {{REFUSAL_NAME}}Refusal::ALL {
        assert!(!refusal.message().is_empty());
        assert_eq!(refusal.to_string(), refusal.message());
    }
}
