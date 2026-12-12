use super::*;

#[test]
fn a_valid_page_is_kept() -> Result<(), {{QUERY_NAME}}Error> {
    let query = {{QUERY_NAME}}Query::new(3, 20)?;
    assert_eq!((query.page(), query.per_page()), (3, 20));
    Ok(())
}

#[test]
fn page_zero_is_refused() {
    assert_eq!({{QUERY_NAME}}Query::new(0, 20), Err({{QUERY_NAME}}Error::BadPage));
}

#[test]
fn a_page_size_of_zero_or_over_the_limit_is_refused() {
    for size in [0, {{QUERY_NAME}}Query::MAX_PER_PAGE + 1] {
        assert_eq!({{QUERY_NAME}}Query::new(1, size), Err({{QUERY_NAME}}Error::BadPageSize));
    }
}

#[test]
fn the_offset_skips_the_pages_before() -> Result<(), {{QUERY_NAME}}Error> {
    assert_eq!({{QUERY_NAME}}Query::new(1, 20)?.offset(), 0);
    assert_eq!({{QUERY_NAME}}Query::new(3, 20)?.offset(), 40);
    assert_eq!({{QUERY_NAME}}Query::new(u32::MAX, {{QUERY_NAME}}Query::MAX_PER_PAGE)?.offset(), 429_496_729_400);
    Ok(())
}

#[test]
fn only_a_caller_mistake_has_a_wire_code() {
    assert_eq!({{QUERY_NAME}}Error::BadPage.code(), Some("page_invalid"));
    assert_eq!({{QUERY_NAME}}Error::BadPageSize.code(), Some("per_page_invalid"));
    assert_eq!({{QUERY_NAME}}Error::Internal("down".to_string()).code(), None);
}
