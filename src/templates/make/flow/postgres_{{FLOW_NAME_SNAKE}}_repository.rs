//! The `{{FLOW_NAME_WORDS}}` flow's repository over Postgres. Every query rides the request
//! connection through the org-fenced helpers of `backbone_orm::org_scope`, so the table's
//! row-level security applies; add the caller's own predicate (an owner column) to a query when
//! the fence alone admits more rows than the caller may see. The queries read the table
//! `{{COLLECTION}}`: qualify it with its schema and adjust the columns to the real table.

use async_trait::async_trait;
use backbone_orm::org_scope::{execute_scoped, fetch_optional_row_scoped};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::domain::{{REPOSITORIES_MOD}}::{{FLOW_NAME_SNAKE}}_repository::{
    {{FLOW_NAME}}Repository, {{FLOW_NAME}}Row, {{FLOW_NAME}}StoreUnavailable, {{VERB_PASCAL}}Outcome,
};
use crate::domain::{{REPOSITORIES_MOD}}::{RepoResult, RepositoryError};

const FIND: &str = "SELECT id, name, value, available FROM {{COLLECTION}} \
     WHERE id = $1 AND deleted_at IS NULL";
const APPLY: &str = "UPDATE {{COLLECTION}} SET value = $2, updated_at = now() \
     WHERE id = $1 AND deleted_at IS NULL";

/// The `{{FLOW_NAME_WORDS}}` flow's repository over a Postgres pool.
pub struct {{FLOW_NAME}}RepositoryImpl {
    pool: PgPool,
}

impl {{FLOW_NAME}}RepositoryImpl {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A database failure as the repository error: an outage is marked, so the service can answer a
/// retryable failure; anything else keeps its own error.
fn store_error(error: sqlx::Error) -> RepositoryError {
    match error {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) => {
            RepositoryError::new({{FLOW_NAME}}StoreUnavailable)
        }
        other => RepositoryError::new(other),
    }
}

#[async_trait]
impl {{FLOW_NAME}}Repository for {{FLOW_NAME}}RepositoryImpl {
    async fn find(&self, id: Uuid) -> RepoResult<Option<{{FLOW_NAME}}Row>> {
        let row = fetch_optional_row_scoped(&self.pool, sqlx::query(FIND).bind(id))
            .await
            .map_err(store_error)?;
        let Some(row) = row else { return Ok(None) };
        let value: i32 = row.try_get("value").map_err(store_error)?;
        Ok(Some({{FLOW_NAME}}Row {
            id: row.try_get("id").map_err(store_error)?,
            name: row.try_get("name").map_err(store_error)?,
            value: i64::from(value),
            available: row.try_get("available").map_err(store_error)?,
        }))
    }

    async fn {{VERB}}(&self, id: Uuid, value: u32) -> RepoResult<{{VERB_PASCAL}}Outcome> {
        let done = execute_scoped(
            &self.pool,
            sqlx::query(APPLY).bind(id).bind(i32::try_from(value)?),
        )
        .await
        .map_err(store_error)?;
        Ok(if done.rows_affected() > 0 {
            {{VERB_PASCAL}}Outcome::Applied
        } else {
            {{VERB_PASCAL}}Outcome::NotFound
        })
    }
}
