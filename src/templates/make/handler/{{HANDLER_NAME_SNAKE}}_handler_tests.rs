use super::*;
use axum::{body::Body, http::Request};
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A port that answers what the test tells it to.
struct FakePort(Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error>);

#[async_trait]
impl {{HANDLER_NAME}}Port for FakePort {
    async fn get(&self, _id: Uuid) -> Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error> {
        self.0.clone()
    }
}

async fn answer(port: FakePort) -> Result<(StatusCode, serde_json::Value), Box<dyn std::error::Error>> {
    let state = {{HANDLER_NAME}}State {
        port: Arc::new(port),
    };
    let response = read(Extension(state), Path(Uuid::from_u128(1))).await;
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

fn code_of(body: &serde_json::Value) -> Option<&str> {
    body.pointer("/error/code").and_then(serde_json::Value::as_str)
}

#[tokio::test]
async fn a_found_entity_is_answered_with_its_body() -> TestResult {
    let found = {{HANDLER_NAME}}Response {
        id: Uuid::from_u128(1),
        name: "example".to_string(),
    };
    let (status, body) = answer(FakePort(Ok(found))).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.get("name").and_then(serde_json::Value::as_str), Some("example"));
    Ok(())
}

#[tokio::test]
async fn bad_input_is_a_400_with_the_rule_code_and_the_field() -> TestResult {
    let refusal = {{HANDLER_NAME}}Error::BadInput {
        code: "a_rule",
        message: "the field is wrong",
        field: "name",
    };
    let (status, body) = answer(FakePort(Err(refusal))).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(code_of(&body), Some("a_rule"));
    assert_eq!(body.pointer("/error/field").and_then(serde_json::Value::as_str), Some("name"));
    Ok(())
}

#[tokio::test]
async fn something_outside_the_callers_scope_is_a_404() -> TestResult {
    let (status, body) = answer(FakePort(Err({{HANDLER_NAME}}Error::NotFound))).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(code_of(&body), Some("not_found"));
    Ok(())
}

#[tokio::test]
async fn a_state_that_refuses_is_a_409_not_a_400() -> TestResult {
    let refusal = {{HANDLER_NAME}}Error::Conflict {
        code: "a_state_rule",
        message: "the state refuses",
    };
    let (status, body) = answer(FakePort(Err(refusal))).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code_of(&body), Some("a_state_rule"));
    Ok(())
}

#[tokio::test]
async fn an_unavailable_database_is_a_503_and_an_internal_failure_hides_its_detail() -> TestResult {
    let (status, body) = answer(FakePort(Err({{HANDLER_NAME}}Error::Unavailable))).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(code_of(&body), Some("database_unavailable"));

    let secret = {{HANDLER_NAME}}Error::Internal("password=hunter2".to_string());
    let (status, body) = answer(FakePort(Err(secret))).await?;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!body.to_string().contains("hunter2"));
    Ok(())
}

/// Every route of `app` answers 401 to a request that carries no session: nothing is reachable
/// until the permission is granted. (A caller with a session but without the permission is
/// refused 403 by the same guard.)
async fn every_route_is_closed(app: Router, calls: &[(&str, &str)]) -> TestResult {
    for (method, uri) in calls {
        let request = Request::builder()
            .method(*method)
            .uri(*uri)
            .body(Body::empty())?;
        let response = app.clone().oneshot(request).await?;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{method} {uri} must be guarded"
        );
    }
    Ok(())
}

#[tokio::test]
async fn the_route_is_guarded_and_closed_without_a_session() -> TestResult {
    let app = routes(Arc::new(FakePort(Err({{HANDLER_NAME}}Error::NotFound))));
    every_route_is_closed(app, &[("GET", "/{{COLLECTION}}/00000000-0000-0000-0000-000000000001")]).await
}
