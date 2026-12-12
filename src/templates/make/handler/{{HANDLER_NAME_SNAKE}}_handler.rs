//! The `{{HANDLER_NAME}}` over HTTP: a thin mapping between the wire and the application. No
//! business rules and no SQL belong here.
//!
//! - `GET /{{COLLECTION}}/{id}`: the `{{HANDLER_NAME}}` with that id.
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
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Extension, Json, Router,
};
use backbone_core::http::guarded;
use serde::Serialize;
use uuid::Uuid;

/// The body of a `{{HANDLER_NAME}}` answer. Add the fields clients need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct {{HANDLER_NAME}}Response {
    /// The `{{HANDLER_NAME}}`'s id.
    pub id: Uuid,
    /// The `{{HANDLER_NAME}}`'s name.
    pub name: String,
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

/// What the handler needs from the application; the application layer implements it.
#[async_trait]
pub trait {{HANDLER_NAME}}Port: Send + Sync {
    /// The `{{HANDLER_NAME}}` with this id.
    ///
    /// # Errors
    ///
    /// [`{{HANDLER_NAME}}Error::NotFound`] when none is visible to the caller, otherwise the
    /// failure the application reports.
    async fn get(&self, id: Uuid) -> Result<{{HANDLER_NAME}}Response, {{HANDLER_NAME}}Error>;
}

/// The handler's shared state.
#[derive(Clone)]
struct {{HANDLER_NAME}}State {
    port: Arc<dyn {{HANDLER_NAME}}Port>,
}

/// The `{{HANDLER_NAME}}` routes, ready to merge under `/v1`.
pub fn routes(port: Arc<dyn {{HANDLER_NAME}}Port>) -> Router {
    Router::new()
        .route(
            "/{{COLLECTION}}/:id",
            guarded(get(read), "{{HANDLER_NAME_SNAKE}}:read"),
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

async fn read(Extension(state): Extension<{{HANDLER_NAME}}State>, Path(id): Path<Uuid>) -> Response {
    match state.port.get(id).await {
        Ok(body) => (StatusCode::OK, Json(body)).into_response(),
        Err(error) => failure(error),
    }
}

#[cfg(test)]
#[path = "{{HANDLER_NAME_SNAKE}}_handler_tests.rs"]
mod tests;
