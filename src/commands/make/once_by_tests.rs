use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn a_stated_key_is_taken_trimmed() -> TestResult {
    assert_eq!(
        key("  uq_commissions_order_payee ")?,
        "uq_commissions_order_payee"
    );
    assert_eq!(key("order id and payee id")?, "order id and payee id");
    assert_eq!(key("(order_id, payee_id)")?, "(order_id, payee_id)");
    Ok(())
}

#[test]
fn a_key_that_names_the_idea_but_states_none_is_refused() {
    for placeholder in [
        "",
        "   ",
        "natural-key",
        "natural_key",
        "Natural Key",
        "key",
        "TODO",
        "tbd",
        "none",
        "inbox",
        "--",
    ] {
        assert!(key(placeholder).is_err(), "{placeholder:?}");
    }
}

#[test]
fn a_key_that_would_break_the_file_it_is_written_into_is_refused() {
    for bad in [
        "two\nlines",
        "a \"quoted\" key",
        "back\\slash",
        "`tick`",
        "{{EVENT_NAME}}",
        &"k".repeat(MAX_KEY + 1),
    ] {
        assert!(key(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn the_refusal_says_what_to_state() {
    let message = key("natural-key")
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(message.contains("uq_commissions_order_payee"), "{message}");
}

#[test]
fn with_no_module_named_the_outcome_is_written_for_the_crate() -> TestResult {
    let dir = tempfile::tempdir()?;
    assert_eq!(outcome(dir.path(), None)?, Outcome::Generated);
    Ok(())
}

#[test]
fn the_flag_or_the_manifest_names_the_module_that_holds_the_outcome() -> TestResult {
    let dir = tempfile::tempdir()?;
    std::fs::create_dir_all(dir.path().join("src/presentation/messaging"))?;
    std::fs::write(dir.path().join("src/presentation/messaging/mod.rs"), "")?;
    assert_eq!(
        outcome(dir.path(), Some("crate::presentation::messaging"))?,
        Outcome::Module("crate::presentation::messaging".to_string())
    );
    std::fs::write(
        dir.path().join("metaphor.codegen.yaml"),
        "delivery_error: crate::presentation::messaging\n",
    )?;
    assert_eq!(
        outcome(dir.path(), None)?,
        Outcome::Module("crate::presentation::messaging".to_string())
    );
    Ok(())
}

#[test]
fn a_module_the_crate_lacks_or_a_value_that_is_no_path_is_refused() -> TestResult {
    let dir = tempfile::tempdir()?;
    let missing = outcome(dir.path(), Some("crate::presentation::messaging"))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(missing.contains("--delivery-error"), "{missing}");
    assert!(
        missing.contains("is not a module of this crate"),
        "{missing}"
    );
    assert!(outcome(dir.path(), Some("DeliveryError")).is_err());
    Ok(())
}

#[test]
fn the_export_is_written_as_a_use_line_of_the_right_module() {
    let layout = Layout::new("/nowhere");
    assert_eq!(
        delivery_error_use(&Outcome::Generated, &layout),
        "use crate::application::services::delivery_error::DeliveryError;"
    );
    assert_eq!(
        delivery_error_use(
            &Outcome::Module("crate::presentation::messaging".to_string()),
            &layout
        ),
        "use crate::presentation::messaging::DeliveryError;"
    );
}
