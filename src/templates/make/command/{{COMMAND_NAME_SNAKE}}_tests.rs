use super::*;

/// A store that answers what the test tells it to.
struct FakeStore(Result<bool, {{COMMAND_NAME}}Error>);

#[async_trait]
impl {{COMMAND_NAME}}Store for FakeStore {
    async fn apply(&self, _command: &{{COMMAND_NAME}}Command) -> Result<bool, {{COMMAND_NAME}}Error> {
        self.0.clone()
    }
}

fn handler(answer: Result<bool, {{COMMAND_NAME}}Error>) -> {{COMMAND_NAME}}Handler {
    {{COMMAND_NAME}}Handler::new(Arc::new(FakeStore(answer)))
}

#[tokio::test]
async fn an_existing_entity_is_changed() {
    let id = Uuid::from_u128(1);
    let outcome = handler(Ok(true)).handle({{COMMAND_NAME}}Command { id }).await;
    assert_eq!(outcome, Ok({{COMMAND_NAME}}Outcome { id }));
}

#[tokio::test]
async fn a_missing_entity_is_not_found() {
    let id = Uuid::from_u128(1);
    let outcome = handler(Ok(false)).handle({{COMMAND_NAME}}Command { id }).await;
    assert_eq!(outcome, Err({{COMMAND_NAME}}Error::NotFound));
}

#[tokio::test]
async fn a_refusal_and_a_failure_reach_the_caller_unchanged() {
    let id = Uuid::from_u128(1);
    let refused = {{COMMAND_NAME}}Error::Refused { code: "a_rule" };
    assert_eq!(
        handler(Err(refused.clone())).handle({{COMMAND_NAME}}Command { id }).await,
        Err(refused)
    );
    let failed = {{COMMAND_NAME}}Error::Internal("the store is down".to_string());
    assert_eq!(
        handler(Err(failed.clone())).handle({{COMMAND_NAME}}Command { id }).await,
        Err(failed)
    );
}
