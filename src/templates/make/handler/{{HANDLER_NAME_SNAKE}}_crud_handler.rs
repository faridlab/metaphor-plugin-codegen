//! The `{{HANDLER_NAME}}` over HTTP, with the five standard operations: a thin mapping between the
//! wire and the application. No business rules and no SQL belong here.
//!
//! - `GET /{{COLLECTION}}?page=1&per_page=20`: one page of `{{HANDLER_NAME}}` data.
//! - `POST /{{COLLECTION}}` `{ "name": "..." }`: create one (201).
//! - `GET /{{COLLECTION}}/{id}`: read one.
//! - `PUT /{{COLLECTION}}/{id}` `{ "name": "..." }`: replace its name.
//! - `DELETE /{{COLLECTION}}/{id}`: delete it (204).
//!
//! Every refusal uses one error shape, `{ "error": { "code", "message", "field"? } }`, with a
//! stable `code` a client can branch on: `400` for a request that is itself wrong, `404 not_found`
//! for something that does not exist or is outside the caller's scope, `409` when the state of
//! things refuses, `503` when the database cannot answer, and `500` for anything else (logged,
//! never shown).
//!
//! Every route is guarded and fails closed: `guarded(route, "<resource>:<action>")` refuses a
//! request with no session (`401`) or without the permission (`403`) before the handler runs, so
//! nothing here is reachable until the permission is granted to a role. The permissions are named
//! beside each `.route(` call. Opening a route is a deliberate act of its own, written by hand as
//! `// unguarded: <why>`; layer the session middleware on [`routes`] where it is mounted.

use std::error::Error;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    body::Bytes,
    extract::{Path, Query},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
    Extension, Json, Router,
};
use backbone_core::http::guarded;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The most items one page may hold.
const MAX_PER_PAGE: u32 = 100;

/// The body of a `{{HANDLER_NAME}}` answer. Add the fields clients need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct {{HANDLER_NAME}}Response {
    /// The `{{HANDLER_NAME}}`'s id.
    pub id: Uuid,
    /// The `{{HANDLER_NAME}}`'s name.
    pub name: String,
}

/// One page of `{{HANDLER_NAME}}` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct {{HANDLER_NAME}}List {
    /// The items of the page.
    pub data: Vec<{{HANDLER_NAME}}Response>,
    /// Where the page sits among all items.
    pub meta: {{HANDLER_NAME}}ListMeta,
}

/// Paging details of a list answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct {{HANDLER_NAME}}ListMeta {
    /// The page number, from 1.
    pub page: u32,
    /// How many items a page holds at most.
    pub per_page: u32,
    /// How many items exist in all.
    pub total: u64,
}

/// Why the application refused or failed. Move it, with [`{{HANDLER_NAME}}Port`], to the
/// application layer when the service that implements the port exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum {{HANDLER_NAME}}Error {
    /// The request itself is wrong (400): which field, and the stable code of the rule.
    BadInput {
        /// The stable error code.
        code: &'static str,
        /// What is wrong, for the person reading the error.
        message: &'static str,
        /// The request field at fault.
        field: &'static str,
    },
    /// Nothing visible to the caller has this id (404).
    NotFound,
    /// The state of things refuses the call (409).
    Conflict {
        /// The stable error code.
        code: &'static str,
        /// Why the state refuses, for the person reading the error.
        message: &'static str,
    },
    /// The database cannot answer; the caller may retry (503).
    Unavailable,
    /// Anything else (500). The text is for the log, never for the caller.
    Internal(String),
}

impl fmt::Display for {{HANDLER_NAME}}Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadInput { code, .. } | Self::Conflict { code, .. } => write!(f, "{code}"),
            Self::NotFound => write!(f, "not found"),
            Self::Unavailable => write!(f, "the database is unavailable"),
            Self::Internal(detail) => write!(f, "internal failure: {detail}"),
        }
    }
}

impl Error for {{HANDLER_NAME}}Error {}

/// What the handler needs from the application; the application layer implements it. The handler
/// hands it input that is already checked for shape: ids parsed, the name trimmed and not empty,
/// the page inside its bounds.
#[async_trait]
pub trait {{HANDLER_NAME}}Port: Send + Sync {
    /// One page of `{{HANDLER_NAME}}` data.
    ///
    /// # Errors
    ///
    /// The failure the application reports.
    async fn list(&self, page: u32, per_page: u32) -> Result<{{HANDLER_NAME}}List, {{HANDLER_NAME}}Error>;

    /// Create a `{{HANDLER_NAME}}`.
    ///
    /// # Errors
    ///
    /// [`{{HANDLER_NAME}}Error::Conflict`] when a rule of the state refuses, otherwise the
    /// failure the application reports.
    async fn create(&self, name: String) -> Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error>;

    /// The `{{HANDLER_NAME}}` with this id.
    ///
    /// # Errors
    ///
    /// [`{{HANDLER_NAME}}Error::NotFound`] when none is visible to the caller, otherwise the
    /// failure the application reports.
    async fn get(&self, id: Uuid) -> Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error>;

    /// Replace the name of the `{{HANDLER_NAME}}` with this id.
    ///
    /// # Errors
    ///
    /// [`{{HANDLER_NAME}}Error::NotFound`] when none is visible to the caller, otherwise the
    /// failure the application reports.
    async fn update(
        &self,
        id: Uuid,
        name: String,
    ) -> Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error>;

    /// Delete the `{{HANDLER_NAME}}` with this id.
    ///
    /// # Errors
    ///
    /// [`{{HANDLER_NAME}}Error::NotFound`] when none is visible to the caller, otherwise the
    /// failure the application reports.
    async fn delete(&self, id: Uuid) -> Result<(), {{HANDLER_NAME}}Error>;
}

/// The handler's shared state.
#[derive(Clone)]
struct {{HANDLER_NAME}}State {
    port: Arc<dyn {{HANDLER_NAME}}Port>,
}

/// The `{{HANDLER_NAME}}` routes, ready to merge under `/v1`.
pub fn routes(port: Arc<dyn {{HANDLER_NAME}}Port>) -> Router {
    Router::new()
        .route("/{{COLLECTION}}", guarded(get(list), "{{HANDLER_NAME_SNAKE}}:read"))
        .route(
            "/{{COLLECTION}}",
            guarded(post(create), "{{HANDLER_NAME_SNAKE}}:create"),
        )
        .route(
            "/{{COLLECTION}}/:id",
            guarded(get(read), "{{HANDLER_NAME_SNAKE}}:read"),
        )
        .route(
            "/{{COLLECTION}}/:id",
            guarded(put(update), "{{HANDLER_NAME_SNAKE}}:update"),
        )
        .route(
            "/{{COLLECTION}}/:id",
            guarded(delete(remove), "{{HANDLER_NAME_SNAKE}}:delete"),
        )
        .layer(Extension({{HANDLER_NAME}}State { port }))
}

fn error_body(status: StatusCode, code: &str, message: &str, field: Option<&str>) -> Response {
    let mut error = serde_json::json!({ "code": code, "message": message });
    if let (Some(object), Some(field)) = (error.as_object_mut(), field) {
        object.insert("field".to_string(), serde_json::Value::from(field));
    }
    (status, Json(serde_json::json!({ "error": error }))).into_response()
}

fn failure(error: {{HANDLER_NAME}}Error) -> Response {
    match error {
        {{HANDLER_NAME}}Error::BadInput {
            code,
            message,
            field,
        } => error_body(StatusCode::BAD_REQUEST, code, message, Some(field)),
        {{HANDLER_NAME}}Error::NotFound => error_body(
            StatusCode::NOT_FOUND,
            "not_found",
            "no such {{HANDLER_NAME_WORDS}} for this caller",
            None,
        ),
        {{HANDLER_NAME}}Error::Conflict { code, message } => {
            error_body(StatusCode::CONFLICT, code, message, None)
        }
        {{HANDLER_NAME}}Error::Unavailable => error_body(
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unavailable",
            "the service cannot reach its database right now; try again shortly",
            None,
        ),
        {{HANDLER_NAME}}Error::Internal(detail) => {
            tracing::error!(%detail, "{{HANDLER_NAME_WORDS}} failed");
            error_body(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "something went wrong on our side",
                None,
            )
        }
    }
}

fn answer<T: Serialize>(status: StatusCode, result: Result<T, {{HANDLER_NAME}}Error>) -> Response {
    match result {
        Ok(body) => (status, Json(body)).into_response(),
        Err(error) => failure(error),
    }
}

/// The name of a `POST` or `PUT` body `{ "name": "..." }`, trimmed and not empty. Parse it into
/// a value object here once the domain has rules for it (see `make value-object`).
fn parse_name(body: &[u8]) -> Result<String, {{HANDLER_NAME}}Error> {
    #[derive(Deserialize)]
    struct Body {
        name: String,
    }
    let body: Body = serde_json::from_slice(body).map_err(|_| {{HANDLER_NAME}}Error::BadInput {
        code: "{{HANDLER_NAME_SNAKE}}_body_invalid",
        message: "the body must be a JSON object with a name",
        field: "body",
    })?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err({{HANDLER_NAME}}Error::BadInput {
            code: "{{HANDLER_NAME_SNAKE}}_name_invalid",
            message: "the name cannot be empty",
            field: "name",
        });
    }
    Ok(name.to_string())
}

/// The paging of a list request.
#[derive(Debug, Deserialize)]
struct ListParams {
    page: Option<u32>,
    per_page: Option<u32>,
}

fn parse_paging(params: &ListParams) -> Result<(u32, u32), {{HANDLER_NAME}}Error> {
    let page = params.page.unwrap_or(1);
    let per_page = params.per_page.unwrap_or(20);
    if page == 0 {
        return Err({{HANDLER_NAME}}Error::BadInput {
            code: "page_invalid",
            message: "the page must be 1 or more",
            field: "page",
        });
    }
    if per_page == 0 || per_page > MAX_PER_PAGE {
        return Err({{HANDLER_NAME}}Error::BadInput {
            code: "per_page_invalid",
            message: "the page size must be from 1 to 100",
            field: "per_page",
        });
    }
    Ok((page, per_page))
}

async fn list(
    Extension(state): Extension<{{HANDLER_NAME}}State>,
    Query(params): Query<ListParams>,
) -> Response {
    match parse_paging(&params) {
        Ok((page, per_page)) => answer(StatusCode::OK, state.port.list(page, per_page).await),
        Err(error) => failure(error),
    }
}

async fn create(Extension(state): Extension<{{HANDLER_NAME}}State>, body: Bytes) -> Response {
    match parse_name(&body) {
        Ok(name) => answer(StatusCode::CREATED, state.port.create(name).await),
        Err(error) => failure(error),
    }
}

async fn read(Extension(state): Extension<{{HANDLER_NAME}}State>, Path(id): Path<Uuid>) -> Response {
    answer(StatusCode::OK, state.port.get(id).await)
}

async fn update(
    Extension(state): Extension<{{HANDLER_NAME}}State>,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Response {
    match parse_name(&body) {
        Ok(name) => answer(StatusCode::OK, state.port.update(id, name).await),
        Err(error) => failure(error),
    }
}

async fn remove(
    Extension(state): Extension<{{HANDLER_NAME}}State>,
    Path(id): Path<Uuid>,
) -> Response {
    match state.port.delete(id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => failure(error),
    }
}

#[cfg(test)]
#[path = "{{HANDLER_NAME_SNAKE}}_handler_tests.rs"]
mod tests;
