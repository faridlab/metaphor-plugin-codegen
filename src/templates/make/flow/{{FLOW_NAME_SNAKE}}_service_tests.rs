use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::json;

use crate::domain::{{REPOSITORIES_MOD}}::RepoResult;

use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A repository that answers what the test tells it to, and remembers the values it was given.
struct FakeRepository {
    row: Option<{{FLOW_NAME}}Row>,
    outcome: {{VERB_PASCAL}}Outcome,
    failure: Option<fn() -> RepositoryError>,
    written: Mutex<Vec<u32>>,
}

impl FakeRepository {
    fn holding(available: bool) -> Self {
        Self {
            row: Some({{FLOW_NAME}}Row {
                id: Uuid::from_u128(1),
                name: "example".to_string(),
                value: 3,
                available,
            }),
            outcome: {{VERB_PASCAL}}Outcome::Applied,
            failure: None,
            written: Mutex::default(),
        }
    }

    fn written(&self) -> Vec<u32> {
        self.written
            .lock()
            .map_or_else(|_| Vec::new(), |written| written.clone())
    }
}

#[async_trait]
impl {{FLOW_NAME}}Repository for FakeRepository {
    async fn find(&self, _id: Uuid) -> RepoResult<Option<{{FLOW_NAME}}Row>> {
        match self.failure {
            Some(fail) => Err(fail()),
            None => Ok(self.row.clone()),
        }
    }

    async fn {{VERB}}(&self, _id: Uuid, value: u32) -> RepoResult<{{VERB_PASCAL}}Outcome> {
        if let Ok(mut written) = self.written.lock() {
            written.push(value);
        }
        Ok(self.outcome)
    }
}

fn value(n: u32) -> Result<{{FLOW_NAME}}Value, {{FLOW_NAME}}Refusal> {
    {{FLOW_NAME}}Value::from_json(Some(&json!(n)))
}

fn build(repository: FakeRepository) -> ({{FLOW_NAME}}Service, Arc<FakeRepository>) {
    let repository = Arc::new(repository);
    ({{FLOW_NAME}}Service::new(repository.clone()), repository)
}

#[tokio::test]
async fn an_entity_in_scope_is_read() -> TestResult {
    let (service, _) = build(FakeRepository::holding(true));
    let row = service.get(Uuid::from_u128(1)).await?;
    assert_eq!(row.value, 3);
    Ok(())
}

#[tokio::test]
async fn an_entity_outside_the_scope_is_not_found_and_nothing_is_written() -> TestResult {
    let mut repository = FakeRepository::holding(true);
    repository.row = None;
    let (service, repository) = build(repository);
    let read = service.get(Uuid::from_u128(1)).await;
    assert!(matches!(read, Err({{FLOW_NAME}}Error::NotFound)));
    let write = service.{{VERB}}(Uuid::from_u128(1), value(5)?).await;
    assert!(matches!(write, Err({{FLOW_NAME}}Error::NotFound)));
    assert_eq!(repository.written(), Vec::<u32>::new());
    Ok(())
}

#[tokio::test]
async fn an_unavailable_entity_refuses_and_nothing_is_written() -> TestResult {
    let (service, repository) = build(FakeRepository::holding(false));
    let answer = service.{{VERB}}(Uuid::from_u128(1), value(5)?).await;
    assert!(matches!(
        answer,
        Err({{FLOW_NAME}}Error::Refused({{FLOW_NAME}}Refusal::StateRefuses))
    ));
    assert_eq!(repository.written(), Vec::<u32>::new());
    Ok(())
}

#[tokio::test]
async fn an_available_entity_takes_the_value() -> TestResult {
    let (service, repository) = build(FakeRepository::holding(true));
    service.{{VERB}}(Uuid::from_u128(1), value(5)?).await?;
    assert_eq!(repository.written(), vec![5]);
    Ok(())
}

#[tokio::test]
async fn a_row_that_vanished_between_the_read_and_the_write_is_not_found() -> TestResult {
    let mut repository = FakeRepository::holding(true);
    repository.outcome = {{VERB_PASCAL}}Outcome::NotFound;
    let (service, _) = build(repository);
    let answer = service.{{VERB}}(Uuid::from_u128(1), value(5)?).await;
    assert!(matches!(answer, Err({{FLOW_NAME}}Error::NotFound)));
    Ok(())
}

#[tokio::test]
async fn an_outage_is_told_from_another_failure() {
    let mut outage = FakeRepository::holding(true);
    outage.failure = Some(|| RepositoryError::new({{FLOW_NAME}}StoreUnavailable));
    let (service, _) = build(outage);
    let read = service.get(Uuid::from_u128(1)).await;
    assert!(matches!(read, Err({{FLOW_NAME}}Error::Unavailable)));

    let mut broken = FakeRepository::holding(true);
    broken.failure = Some(|| RepositoryError::msg("a column is missing"));
    let (service, _) = build(broken);
    let read = service.get(Uuid::from_u128(1)).await;
    assert!(
        matches!(&read, Err({{FLOW_NAME}}Error::Internal(detail)) if detail.contains("a column is missing")),
        "{read:?}"
    );
}
