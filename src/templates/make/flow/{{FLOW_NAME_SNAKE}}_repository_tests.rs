use crate::domain::{{REPOSITORIES_MOD}}::RepositoryError;

use super::*;

#[test]
fn an_outage_stays_recognisable_through_the_repository_error() {
    let error = RepositoryError::new({{FLOW_NAME}}StoreUnavailable);
    assert!(error.downcast_ref::<{{FLOW_NAME}}StoreUnavailable>().is_some());
    assert_eq!(error.to_string(), "the store cannot answer right now");
}

#[test]
fn another_failure_is_not_taken_for_an_outage() {
    let error = RepositoryError::msg("a column is missing");
    assert!(error.downcast_ref::<{{FLOW_NAME}}StoreUnavailable>().is_none());
}
