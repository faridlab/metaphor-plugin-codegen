use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn crate_with_helper() -> Result<tempfile::TempDir, std::io::Error> {
    let dir = tempfile::tempdir()?;
    std::fs::create_dir_all(dir.path().join("src/shared"))?;
    std::fs::write(dir.path().join("src/shared/error_response.rs"), "")?;
    Ok(dir)
}

#[test]
fn the_manifest_names_the_helper_with_or_without_quotes_and_a_comment() {
    assert_eq!(
        configured_key("error_helper: crate::shared::error_response\n", HELPER.key).as_deref(),
        Some("crate::shared::error_response")
    );
    assert_eq!(
        configured_key(
            "a: 1\nerror_helper: \"crate::shared::e\"  # one body\n",
            HELPER.key
        )
        .as_deref(),
        Some("crate::shared::e")
    );
}

#[test]
fn an_absent_or_empty_key_names_no_helper() {
    assert_eq!(
        configured_key("user_owned:\n  - src/x.rs\n", HELPER.key),
        None
    );
    assert_eq!(configured_key("error_helper:\n", HELPER.key), None);
    assert_eq!(
        configured_key("  error_helper: crate::a::b\n", HELPER.key),
        None
    );
}

#[test]
fn a_crate_with_no_setting_and_no_flag_keeps_the_private_body() -> TestResult {
    let dir = tempfile::tempdir()?;
    assert_eq!(resolve(dir.path(), None)?, None);
    Ok(())
}

#[test]
fn the_flag_names_a_helper_that_exists() -> TestResult {
    let dir = crate_with_helper()?;
    assert_eq!(
        resolve(dir.path(), Some("crate::shared::error_response"))?.as_deref(),
        Some("crate::shared::error_response")
    );
    Ok(())
}

#[test]
fn the_manifest_supplies_the_helper_and_the_flag_wins_over_it() -> TestResult {
    let dir = crate_with_helper()?;
    std::fs::write(
        dir.path().join("metaphor.codegen.yaml"),
        "error_helper: crate::shared::error_response\n",
    )?;
    assert_eq!(
        resolve(dir.path(), None)?.as_deref(),
        Some("crate::shared::error_response")
    );
    std::fs::write(dir.path().join("src/shared/other.rs"), "")?;
    assert_eq!(
        resolve(dir.path(), Some("crate::shared::other"))?.as_deref(),
        Some("crate::shared::other")
    );
    Ok(())
}

#[test]
fn a_value_that_is_not_a_module_path_is_refused() -> TestResult {
    let dir = crate_with_helper()?;
    for bad in [
        "error_response",
        "crate::shared::",
        "crate::a b::c",
        "crate::shared::e; drop()",
        "1crate::x",
    ] {
        assert!(resolve(dir.path(), Some(bad)).is_err(), "{bad}");
    }
    Ok(())
}

#[test]
fn a_crate_path_to_a_module_the_crate_lacks_is_refused() -> TestResult {
    let dir = tempfile::tempdir()?;
    let error = resolve(dir.path(), Some("crate::shared::error_response"))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(error.contains("is not a module of this crate"), "{error}");
    Ok(())
}

#[test]
fn a_helper_in_a_folder_module_is_found() -> TestResult {
    let dir = tempfile::tempdir()?;
    std::fs::create_dir_all(dir.path().join("src/shared/errors"))?;
    std::fs::write(dir.path().join("src/shared/errors/mod.rs"), "")?;
    assert!(resolve(dir.path(), Some("crate::shared::errors"))?.is_some());
    Ok(())
}

#[test]
fn a_path_into_another_crate_is_taken_as_written() -> TestResult {
    let dir = tempfile::tempdir()?;
    assert_eq!(
        resolve(dir.path(), Some("my_service::shared::error_response"))?.as_deref(),
        Some("my_service::shared::error_response")
    );
    Ok(())
}

#[test]
fn the_values_import_the_helper_only_when_one_is_named() {
    let with = values(Some("crate::shared::error_response"));
    let text = |set: &[(&str, String)], key: &str| {
        set.iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    assert!(text(&with, "ERROR_IMPORT")
        .contains("use crate::shared::error_response::{error_response, error_response_with};"));
    assert_eq!(text(&with, "ERROR_BODY_FN"), "");
    let without = values(None);
    assert_eq!(text(&without, "ERROR_IMPORT"), "");
    assert!(text(&without, "ERROR_BODY_FN").starts_with("fn error_body("));
}
