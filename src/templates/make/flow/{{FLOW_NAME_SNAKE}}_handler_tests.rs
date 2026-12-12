use std::sync::Mutex;

use async_trait::async_trait;

use crate::domain::{{REPOSITORIES_MOD}}::{RepoResult, RepositoryError};
use crate::domain::{{REPOSITORIES_MOD}}::{{FLOW_NAME_SNAKE}}_repository::{
    {{FLOW_NAME}}Repository, {{FLOW_NAME}}StoreUnavailable, {{VERB_PASCAL}}Outcome,
};

use super::*;
use axum::{body::Body, http::Request};
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// What the fake store answers, and what it was asked to write.
struct FakeRepository {
    row: Option<{{FLOW_NAME}}Row>,
    failure: Option<fn() -> RepositoryError>,
    written: Mutex<Vec<u32>>,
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
        Ok({{VERB_PASCAL}}Outcome::Applied)
    }
}

fn row(available: bool) -> {{FLOW_NAME}}Row {
    {{FLOW_NAME}}Row {
        id: Uuid::from_u128(1),
        name: "example".to_string(),
        value: 3,
        available,
    }
}

fn state(row: Option<{{FLOW_NAME}}Row>, failure: Option<fn() -> RepositoryError>) -> {{FLOW_NAME}}State {
    let repository = FakeRepository {
        row,
        failure,
        written: Mutex::default(),
    };
    {{FLOW_NAME}}State {
        service: Arc::new({{FLOW_NAME}}Service::new(Arc::new(repository))),
    }
}

async fn read_body(response: Response) -> Result<(StatusCode, serde_json::Value), Box<dyn std::error::Error>> {
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

fn code_of(body: &serde_json::Value) -> Option<&str> {
    body.pointer("/error/code").and_then(serde_json::Value::as_str)
}

async fn put(state: {{FLOW_NAME}}State, body: &'static [u8]) -> Result<(StatusCode, serde_json::Value), Box<dyn std::error::Error>> {
    let response = apply(Extension(state), Path(Uuid::from_u128(1)), Bytes::from_static(body)).await;
    read_body(response).await
}

async fn get_one(state: {{FLOW_NAME}}State) -> Result<(StatusCode, serde_json::Value), Box<dyn std::error::Error>> {
    read_body(read(Extension(state), Path(Uuid::from_u128(1))).await).await
}

#[tokio::test]
async fn a_visible_entity_is_answered_with_its_fields() -> TestResult {
    let (status, body) = get_one(state(Some(row(true)), None)).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.get("value").and_then(serde_json::Value::as_i64), Some(3));
    Ok(())
}

#[tokio::test]
async fn an_entity_outside_the_scope_is_a_404() -> TestResult {
    let (status, body) = get_one(state(None, None)).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(code_of(&body), Some("not_found"));
    Ok(())
}

#[tokio::test]
async fn a_valid_put_is_answered_with_the_entity() -> TestResult {
    let (status, _) = put(state(Some(row(true)), None), br#"{"value": 5}"#).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn a_bad_body_is_a_400_with_the_refusal_code_and_the_field() -> TestResult {
    for bad in [&b"not json"[..], br#"{"value": -1}"#, br#"{"value": 1.5}"#, br#"{"other": 1}"#] {
        let state = state(Some(row(true)), None);
        let response = apply(Extension(state), Path(Uuid::from_u128(1)), Bytes::copy_from_slice(bad)).await;
        let (status, body) = read_body(response).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(code_of(&body), Some({{FLOW_NAME}}Refusal::InputInvalid.code()));
        assert_eq!(body.pointer("/error/field").and_then(serde_json::Value::as_str), Some("value"));
    }
    Ok(())
}

#[tokio::test]
async fn a_state_that_refuses_is_a_409_not_a_400() -> TestResult {
    let (status, body) = put(state(Some(row(false)), None), br#"{"value": 5}"#).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(code_of(&body), Some({{FLOW_NAME}}Refusal::StateRefuses.code()));
    Ok(())
}

#[tokio::test]
async fn an_outage_is_a_503_and_an_internal_failure_hides_its_detail() -> TestResult {
    let outage: fn() -> RepositoryError = || RepositoryError::new({{FLOW_NAME}}StoreUnavailable);
    let (status, body) = get_one(state(None, Some(outage))).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(code_of(&body), Some("database_unavailable"));

    let broken: fn() -> RepositoryError = || RepositoryError::msg("password=hunter2");
    let (status, body) = get_one(state(None, Some(broken))).await?;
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
async fn both_routes_are_guarded_and_closed_without_a_session() -> TestResult {
    let app = routes(state(Some(row(true)), None).service);
    let uri = "/{{COLLECTION}}/00000000-0000-0000-0000-000000000001";
    every_route_is_closed(app, &[("GET", uri), ("PUT", uri)]).await
}
