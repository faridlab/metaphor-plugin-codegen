use super::*;

#[derive(Debug)]
struct DriverFault;

impl fmt::Display for DriverFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the driver gave up")
    }
}

impl StdError for DriverFault {}

#[test]
fn a_message_failure_shows_its_message() {
    assert_eq!(RepositoryError::msg("no row").to_string(), "no row");
}

#[test]
fn a_wrapped_failure_shows_the_original_message_and_stays_downcastable() {
    let error = RepositoryError::new(DriverFault);
    assert_eq!(error.to_string(), "the driver gave up");
    assert!(error.downcast_ref::<DriverFault>().is_some());
    assert!(error.downcast_ref::<fmt::Error>().is_none());
}

#[test]
fn the_source_chain_is_searched() {
    let outer = RepositoryError::new(RepositoryError::new(DriverFault));
    assert!(outer.downcast_ref::<DriverFault>().is_some());
}
