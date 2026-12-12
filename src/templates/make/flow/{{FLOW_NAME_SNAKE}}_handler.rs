//! The `{{FLOW_NAME_WORDS}}` flow over HTTP: a thin mapping between the wire and the service. No
//! business rules and no SQL belong here.
//!
//! - `GET /{{COLLECTION}}/{id}`: the `{{ENTITY_NAME_WORDS}}` with that id.
//! - `PUT /{{COLLECTION}}/{id}` `{ "value": n }`: `{{VERB_WORDS}}` it with a whole number from 0
//!   to 999.
//!
//! Every refusal uses one error shape, `{ "error": { "code", "message", "field"? } }`, with a
//! stable `code` a client can branch on: `400` for a request that is itself wrong (the field is
//! named), `404 not_found` for a `{{ENTITY_NAME_WORDS}}` outside the caller's scope, `409` when the state
//! of things refuses, `503` when the database cannot answer, and `500` for anything else (logged,
//! never shown).
//!
//! Every route is guarded and fails closed: `guarded(route, "<resource>:<action>")` refuses a
//! request with no session (`401`) or without the permission (`403`) before the handler runs, so
//! nothing here is reachable until the permission is granted to a role. The permissions are named
//! beside each `.route(` call. Opening a route is a deliberate act of its own, written by hand as
//! `// unguarded: <why>`; layer the session middleware on [`routes`] where it is mounted.

use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, put},
    Extension, Json, Router,
};
use backbone_core::http::guarded;
use uuid::Uuid;

use crate::application::services::{{FLOW_NAME_SNAKE}}_service::{{{FLOW_NAME}}Error, {{FLOW_NAME}}Service};
use crate::domain::entities::{{FLOW_NAME_SNAKE}}::{{FLOW_NAME}}Value;
use crate::domain::entities::{{FLOW_NAME_SNAKE}}_refusal::{{FLOW_NAME}}Refusal;
use crate::domain::{{REPOSITORIES_MOD}}::{{FLOW_NAME_SNAKE}}_repository::{{FLOW_NAME}}Row;

/// The handlers' shared state.
#[derive(Clone)]
struct {{FLOW_NAME}}State {
    service: Arc<{{FLOW_NAME}}Service>,
}

/// The `{{FLOW_NAME_WORDS}}` routes, ready to merge under `/v1`.
pub fn routes(service: Arc<{{FLOW_NAME}}Service>) -> Router {
    Router::new()
        .route(
            "/{{COLLECTION}}/:id",
            guarded(get(read), "{{ENTITY_NAME_SNAKE}}:read"),
        )
        .route(
            "/{{COLLECTION}}/:id",
            guarded(put(apply), "{{ENTITY_NAME_SNAKE}}:{{VERB}}"),
        )
        .layer(Extension({{FLOW_NAME}}State { service }))
}

fn error_body(status: StatusCode, code: &str, message: &str, field: Option<&str>) -> Response {
    let mut error = serde_json::json!({ "code": code, "message": message });
    if let (Some(object), Some(field)) = (error.as_object_mut(), field) {
        object.insert("field".to_string(), serde_json::Value::from(field));
    }
    (status, Json(serde_json::json!({ "error": error }))).into_response()
}

fn refusal(refusal: {{FLOW_NAME}}Refusal) -> Response {
    if refusal.is_bad_input() {
        return error_body(
            StatusCode::BAD_REQUEST,
            refusal.code(),
            refusal.message(),
            Some("value"),
        );
    }
    error_body(StatusCode::CONFLICT, refusal.code(), refusal.message(), None)
}

fn failure(error: {{FLOW_NAME}}Error) -> Response {
    match error {
        {{FLOW_NAME}}Error::Refused(reason) => refusal(reason),
        {{FLOW_NAME}}Error::NotFound => error_body(
            StatusCode::NOT_FOUND,
            "not_found",
            "no such {{ENTITY_NAME_WORDS}} for this caller",
            None,
        ),
        {{FLOW_NAME}}Error::Unavailable => error_body(
            StatusCode::SERVICE_UNAVAILABLE,
            "database_unavailable",
            "the service cannot reach its database right now; try again shortly",
            None,
        ),
        {{FLOW_NAME}}Error::Internal(detail) => {
            tracing::error!(%detail, "{{FLOW_NAME_WORDS}} failed");
            error_body(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "something went wrong on our side",
                None,
            )
        }
    }
}

fn answer(result: Result<{{FLOW_NAME}}Row, {{FLOW_NAME}}Error>) -> Response {
    match result {
        Ok(row) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "id": row.id,
                "name": row.name,
                "value": row.value,
                "available": row.available,
            })),
        )
            .into_response(),
        Err(error) => failure(error),
    }
}

/// The value of a `PUT` body `{ "value": n }`.
fn parse_value(body: &[u8]) -> Result<{{FLOW_NAME}}Value, {{FLOW_NAME}}Refusal> {
    let parsed: serde_json::Value =
        serde_json::from_slice(body).map_err(|_| {{FLOW_NAME}}Refusal::InputInvalid)?;
    {{FLOW_NAME}}Value::from_json(parsed.get("value"))
}

async fn read(
    Extension(state): Extension<{{FLOW_NAME}}State>,
    Path(id): Path<Uuid>,
) -> Response {
    answer(state.service.get(id).await)
}

async fn apply(
    Extension(state): Extension<{{FLOW_NAME}}State>,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> Response {
    match parse_value(&body) {
        Ok(value) => answer(state.service.{{VERB}}(id, value).await),
        Err(reason) => refusal(reason),
    }
}

#[cfg(test)]
#[path = "{{FLOW_NAME_SNAKE}}_handler_tests.rs"]
mod tests;
