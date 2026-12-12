use super::*;

#[test]
fn a_valid_text_is_kept() -> Result<(), {{VALUE_OBJECT_NAME}}Error> {
    let value = {{VALUE_OBJECT_NAME}}::parse("valid value")?;
    assert_eq!(value.as_str(), "valid value");
    Ok(())
}

#[test]
fn surrounding_whitespace_is_dropped() -> Result<(), {{VALUE_OBJECT_NAME}}Error> {
    let value = {{VALUE_OBJECT_NAME}}::parse("  trimmed  ")?;
    assert_eq!(value.as_str(), "trimmed");
    Ok(())
}

#[test]
fn a_blank_text_is_refused() {
    for blank in ["", "   ", "\t\n"] {
        assert_eq!(
            {{VALUE_OBJECT_NAME}}::parse(blank),
            Err({{VALUE_OBJECT_NAME}}Error::Empty)
        );
    }
}

#[test]
fn the_longest_text_is_accepted_and_one_more_is_refused() -> Result<(), {{VALUE_OBJECT_NAME}}Error> {
    let longest = "a".repeat({{VALUE_OBJECT_NAME}}::MAX_LEN);
    assert_eq!({{VALUE_OBJECT_NAME}}::parse(&longest)?.as_str(), longest);
    let too_long = "a".repeat({{VALUE_OBJECT_NAME}}::MAX_LEN + 1);
    assert_eq!(
        {{VALUE_OBJECT_NAME}}::parse(&too_long),
        Err({{VALUE_OBJECT_NAME}}Error::TooLong)
    );
    Ok(())
}

#[test]
fn equal_texts_make_equal_values() -> Result<(), {{VALUE_OBJECT_NAME}}Error> {
    assert_eq!({{VALUE_OBJECT_NAME}}::parse("same")?, " same ".parse()?);
    Ok(())
}

#[test]
fn every_refusal_has_its_own_code() {
    assert_ne!(
        {{VALUE_OBJECT_NAME}}Error::Empty.code(),
        {{VALUE_OBJECT_NAME}}Error::TooLong.code()
    );
}
