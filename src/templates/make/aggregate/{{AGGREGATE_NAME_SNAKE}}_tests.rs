use super::*;

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::<Utc>::UNIX_EPOCH + chrono::Duration::seconds(seconds)
}

fn id() -> Uuid {
    Uuid::from_u128(7)
}

#[test]
fn a_new_aggregate_is_stamped_with_the_time_it_was_given() {
    let root = {{AGGREGATE_NAME}}::create(id(), at(10));
    assert_eq!(root.id(), id());
    assert_eq!(root.created_at(), at(10));
    assert_eq!(root.updated_at(), at(10));
    assert!(!root.is_deleted());
}

#[test]
fn creating_records_one_event() {
    let mut root = {{AGGREGATE_NAME}}::create(id(), at(10));
    assert_eq!(
        root.take_events(),
        vec![{{AGGREGATE_NAME}}Event::Created { id: id(), at: at(10) }]
    );
    assert!(root.take_events().is_empty(), "events are handed out once");
}

#[test]
fn deleting_marks_it_and_records_the_time() -> Result<(), {{AGGREGATE_NAME}}Error> {
    let mut root = {{AGGREGATE_NAME}}::create(id(), at(10));
    root.take_events();
    root.delete(at(20))?;
    assert!(root.is_deleted());
    assert_eq!(root.updated_at(), at(20));
    assert_eq!(
        root.take_events(),
        vec![{{AGGREGATE_NAME}}Event::Deleted { id: id(), at: at(20) }]
    );
    Ok(())
}

#[test]
fn a_deleted_aggregate_cannot_be_deleted_again() -> Result<(), {{AGGREGATE_NAME}}Error> {
    let mut root = {{AGGREGATE_NAME}}::create(id(), at(10));
    root.delete(at(20))?;
    assert_eq!(root.delete(at(30)), Err({{AGGREGATE_NAME}}Error::Deleted));
    assert_eq!(root.updated_at(), at(20), "a refused change leaves it as it was");
    Ok(())
}

#[test]
fn restoring_undoes_a_delete() -> Result<(), {{AGGREGATE_NAME}}Error> {
    let mut root = {{AGGREGATE_NAME}}::create(id(), at(10));
    root.delete(at(20))?;
    root.restore(at(30))?;
    assert!(!root.is_deleted());
    assert_eq!(root.updated_at(), at(30));
    Ok(())
}

#[test]
fn only_a_deleted_aggregate_can_be_restored() {
    let mut root = {{AGGREGATE_NAME}}::create(id(), at(10));
    assert_eq!(root.restore(at(20)), Err({{AGGREGATE_NAME}}Error::NotDeleted));
}
