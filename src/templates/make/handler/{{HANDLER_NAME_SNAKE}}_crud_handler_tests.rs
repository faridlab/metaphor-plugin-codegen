use super::*;
use axum::{body::Body, http::Request};
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// A port that answers what the test tells it to, and remembers what it was asked.
struct FakePort {
    error: Option<{{HANDLER_NAME}}Error>,
    asked: std::sync::Mutex<Vec<String>>,
}

impl FakePort {
    fn answering() -> Self {
        Self {
            error: None,
            asked: std::sync::Mutex::default(),
        }
    }

    fn failing(error: {{HANDLER_NAME}}Error) -> Self {
        Self {
            error: Some(error),
            asked: std::sync::Mutex::default(),
        }
    }

    fn note(&self, call: &str) {
        if let Ok(mut asked) = self.asked.lock() {
            asked.push(call.to_string());
        }
    }

    fn reply<T>(&self, value: T) -> Result<T, {{HANDLER_NAME}}Error> {
        self.error.clone().map_or(Ok(value), Err)
    }
}

fn entity(name: &str) -> {{HANDLER_NAME}}Response {
    {{HANDLER_NAME}}Response {
        id: Uuid::from_u128(1),
        name: name.to_string(),
    }
}

#[async_trait]
impl {{HANDLER_NAME}}Port for FakePort {
    async fn list(&self, page: u32, per_page: u32) -> Result<{{HANDLER_NAME}}List, {{HANDLER_NAME}}Error> {
        self.note(&format!("list {page} {per_page}"));
        self.reply({{HANDLER_NAME}}List {
            data: vec![entity("listed")],
            meta: {{HANDLER_NAME}}ListMeta {
                page,
                per_page,
                total: 1,
            },
        })
    }

    async fn create(&self, name: String) -> Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error> {
        self.note(&format!("create {name}"));
        self.reply(entity(&name))
    }

    async fn get(&self, _id: Uuid) -> Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error> {
        self.note("get");
        self.reply(entity("found"))
    }

    async fn update(
        &self,
        _id: Uuid,
        name: String,
    ) -> Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error> {
        self.note(&format!("update {name}"));
        self.reply(entity(&name))
    }

    async fn delete(&self, _id: Uuid) -> Result<(), {{HANDLER_NAME}}Error> {
        self.note("delete");
        self.reply(())
    }
}

fn state(port: &Arc<FakePort>) -> {{HANDLER_NAME}}State {
    {{HANDLER_NAME}}State {
        port: port.clone(),
    }
}

async fn read_body(response: Response) -> Result<(StatusCode, serde_json::Value), Box<dyn std::error::Error>> {
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await?;
    let body = if bytes.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, body))
}

fn code_of(body: &serde_json::Value) -> Option<&str> {
    body.pointer("/error/code").and_then(serde_json::Value::as_str)
}

#[tokio::test]
async fn a_valid_create_is_a_201_with_the_trimmed_name() -> TestResult {
    let port = Arc::new(FakePort::answering());
    let response = create(Extension(state(&port)), Bytes::from_static(br#"{"name": "  example  "}"#)).await;
    let (status, body) = read_body(response).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body.get("name").and_then(serde_json::Value::as_str), Some("example"));
    Ok(())
}

#[tokio::test]
async fn a_bad_body_is_a_400_and_never_reaches_the_application() -> TestResult {
    for bad in [&b"not json"[..], br#"{"name": "   "}"#, br#"{"other": 1}"#] {
        let port = Arc::new(FakePort::answering());
        let response = create(Extension(state(&port)), Bytes::copy_from_slice(bad)).await;
        let (status, body) = read_body(response).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(code_of(&body).is_some_and(|code| code.starts_with("{{HANDLER_NAME_SNAKE}}_")));
        assert!(port.asked.lock().is_ok_and(|asked| asked.is_empty()));
    }
    Ok(())
}

#[tokio::test]
async fn paging_is_checked_before_the_application_is_asked() -> TestResult {
    let port = Arc::new(FakePort::answering());
    for (page, per_page) in [(Some(0), None), (None, Some(0)), (None, Some(MAX_PER_PAGE + 1))] {
        let params = Query(ListParams { page, per_page });
        let (status, _) = read_body(list(Extension(state(&port)), params).await).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    let params = Query(ListParams { page: None, per_page: None });
    let (status, body) = read_body(list(Extension(state(&port)), params).await).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.pointer("/meta/per_page").and_then(serde_json::Value::as_u64), Some(20));
    Ok(())
}

#[tokio::test]
async fn delete_answers_204_with_no_body() -> TestResult {
    let port = Arc::new(FakePort::answering());
    let (status, body) = read_body(remove(Extension(state(&port)), Path(Uuid::from_u128(1))).await).await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, serde_json::Value::Null);
    Ok(())
}

#[tokio::test]
async fn each_kind_of_failure_has_its_own_status_and_stable_code() -> TestResult {
    let cases = [
        ({{HANDLER_NAME}}Error::NotFound, StatusCode::NOT_FOUND, "not_found"),
        (
            {{HANDLER_NAME}}Error::Conflict { code: "a_state_rule", message: "the state refuses" },
            StatusCode::CONFLICT,
            "a_state_rule",
        ),
        (
            {{HANDLER_NAME}}Error::BadInput { code: "a_rule", message: "wrong", field: "name" },
            StatusCode::BAD_REQUEST,
            "a_rule",
        ),
        ({{HANDLER_NAME}}Error::Unavailable, StatusCode::SERVICE_UNAVAILABLE, "database_unavailable"),
    ];
    for (error, expected_status, expected_code) in cases {
        let port = Arc::new(FakePort::failing(error));
        let (status, body) = read_body(read(Extension(state(&port)), Path(Uuid::from_u128(1))).await).await?;
        assert_eq!(status, expected_status);
        assert_eq!(code_of(&body), Some(expected_code));
    }
    Ok(())
}

#[tokio::test]
async fn an_internal_failure_hides_its_detail() -> TestResult {
    let port = Arc::new(FakePort::failing({{HANDLER_NAME}}Error::Internal("password=hunter2".to_string())));
    let (status, body) = read_body(read(Extension(state(&port)), Path(Uuid::from_u128(1))).await).await?;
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
async fn every_route_is_guarded_and_closed_without_a_session() -> TestResult {
    let app = routes(Arc::new(FakePort::answering()));
    let id = "00000000-0000-0000-0000-000000000001";
    every_route_is_closed(
        app,
        &[
            ("GET", "/{{COLLECTION}}"),
            ("POST", "/{{COLLECTION}}"),
            ("GET", &format!("/{{COLLECTION}}/{id}")),
            ("PUT", &format!("/{{COLLECTION}}/{id}")),
            ("DELETE", &format!("/{{COLLECTION}}/{id}")),
        ],
    )
    .await
}
